// SPDX-License-Identifier: Apache-2.0
//! What the engine does of an unread line of the log, one whose text was spoilt in the store: it goes past it once, tells it once, and fails its card alone.

use std::future::ready;
use std::num::NonZeroU16;
use std::time::Duration;

use board_ports::suite::ByHand;
use flow_application::{Advanced, Failing, Failure, Following};
use flow_processes::{
    Beat, Calls, Every, HandedOut, NotAdvanced, Rotation, Told, Worked, beat, run,
};
use landing_application::testing::Scripted;
use wire::board::{CardId, Seq};

use super::left_investigation;
use crate::engine::{Both, at, card, fo};

impl Both {
    /// Spoils the text of the line `seq` in the store, by hand, so that it is no payload of the line's kind.
    pub(in crate::engine) async fn spoilt(&self, seq: u64) {
        let text = r#"{"text": ["swordfish"]}"#.to_owned();
        let row = ByHand::Payload(seq, text);
        let kept = self.empty.write_in(&self.organisation, row).await;
        kept.unwrap();
    }
}

/// Returns the number `number` of a line.
fn seq(number: u64) -> Seq {
    Seq::new(number).unwrap()
}

/// Returns why a card whose line `line`, a note, does not read was not advanced, which has failed since the second `since`.
fn unread(line: u64, since: u32) -> NotAdvanced {
    let unread = board_application::Unread {
        board: Some(fo()),
        sentence: format!("The line {line} of the log does not read as a line of `note.added`."),
    };
    NotAdvanced {
        failure: Failure::Board(board_application::Failure::Unread(unread)),
        kept: Ok(Failing::Since(at(since))),
    }
}

/// Returns what a portion of a beat did that took no arrival and handed out no effect, `followed` and then `advanced`.
fn worked(followed: Following, advanced: Vec<(CardId, Result<Advanced, NotAdvanced>)>) -> Worked {
    Worked {
        taken: vec![],
        set_aside: None,
        followed,
        advanced,
        handed: HandedOut::To(vec![]),
    }
}

/// A line that does not read stops its own card and no other: the engine goes past it, so that every later line wakes its card, and the line's own card fails each advance, and is tried again as any card that fails is. One that names no card stops nothing.
///
/// Scenario: an engine claims a lease at 0 s; the cards 1 and 2 are created at 5 s, and the engine beats at 6 s. The card 1 is noted, and the text of that line, the 3rd, is spoilt by hand; a line about the organisation, the 4th, is written by hand with no text of its kind; the card 2 is noted, the 5th. The engine beats at 10 s, at 19 s and at 20 s.
///
/// Expected behavior:
/// - at 10 s, the engine follows the three lines, and says that the 3rd, on the card 1, and the 4th, on no card, are unread; the advance of the card 1 fails `board_corrupt`, in a sentence that names its line and none of its words, and the card 2 is advanced;
/// - at 19 s, no line is followed again and no card is due, so that no organisation has work;
/// - at 20 s, 10 seconds after it failed, the card 1 alone is tried again, and has failed since 10 s; no line is followed.
#[tokio::test]
async fn a_line_that_does_not_read_stops_its_card_alone() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.created(5, 2).await;
    let (mut mine, mut calls, mut rotation) = (Some(lease), Calls::default(), Rotation::default());
    let mut beats = Vec::new();
    for seconds in [6, 10, 19, 20] {
        if seconds == 10 {
            both.noted(7, card(1)).await;
            both.spoilt(3).await;
            let row = ByHand::Line {
                card: None,
                kind: "note.added".to_owned(),
                v: NonZeroU16::MIN,
            };
            let kept = both.empty.write_in(&both.organisation, row).await;
            kept.unwrap();
            both.noted(8, card(2)).await;
        }
        let engine = both.engine(seconds, &Scripted::default());
        let beaten = beat(&engine, &mut mine, &mut calls, &mut rotation).await;
        // The unit that failed the card 1 was dropped, and a later beat looks at the card again.
        both.until_free().await;
        match beaten.unwrap() {
            Beat::Held {
                lease: _,
                worked,
                unrenewed,
            } => {
                assert_eq!(unrenewed, None);
                beats.push(worked.into_iter().map(|(_, did)| did).collect::<Vec<_>>());
            }
            Beat::StandsBy => panic!("the engine stood by"),
        }
    }
    both.remove().await;

    let passed = Following::Followed {
        lines: 3,
        more: false,
        unread: vec![(seq(3), Some(card(1))), (seq(4), None)],
    };
    let none = Following::Followed {
        lines: 0,
        more: false,
        unread: vec![],
    };
    let failed = (card(1), Err(unread(3, 10)));
    let advanced = (card(2), Ok(left_investigation()));
    assert_eq!(
        beats[1..],
        [
            vec![Ok(worked(passed, vec![failed.clone(), advanced]))],
            vec![],
            vec![Ok(worked(none, vec![failed]))],
        ]
    );
}

/// The engine tells a line that does not read once, by its number, with its organisation and its card, as it goes past it, and never at a later beat.
///
/// Scenario: a card is created and noted at 5 s, and the note's text is spoilt by hand. An engine's loop runs three times at 10 s, each for one beat, after which it gives its lease back.
///
/// Expected behavior:
/// - the three beats tell the line, the 2nd, on the card, and then that the card's advance failed, and nothing else.
#[tokio::test]
async fn a_line_that_does_not_read_is_told_once() {
    let mut both = Both::create().await;
    both.created(5, 1).await;
    both.noted(5, card(1)).await;
    both.spoilt(2).await;
    let engine = both.engine(10, &Scripted::default());

    let mut told = Vec::new();
    for _ in 0..3 {
        let mut ticks = Every::new(Duration::from_secs(1));
        run(&engine, &mut ticks, ready(()), |each| told.push(each)).await;
    }
    let organisation = both.organisation.clone();
    both.remove().await;

    assert_eq!(
        told,
        [
            Told::Unread {
                organisation: organisation.clone(),
                line: seq(2),
                card: Some(card(1)),
            },
            Told::NotAdvanced {
                organisation,
                card: card(1),
                why: unread(2, 10),
            },
        ]
    );
}
