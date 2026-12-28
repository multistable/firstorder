// SPDX-License-Identifier: Apache-2.0
//! The clauses of the advance's law that read the card's pulls: what a reading owes the card's log, judged by what the unit folds, and when the card is next due for its read; and the beat's reading, which rests the forge after an asking that it failed. The reading's lines and the card's due time, step by step, are in `steps`.

mod steps;

use std::time::Duration;

use board_ports::{Line, Store as _};
use flow_application::{Failure, Look, Reading, look};
use flow_processes::{Rotation, beat};
use landing_application::testing::{Scripted, found, pull};
use landing_application::{Asking, Landing};
use pg::Timeouts;
use wire::Open;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind, LinkRemoved, Target};
use wire::flow::{PullClosed, PullMerged};
use wire::landing::{Commit, ForgeFailure, PullFound, PullState};
use wire::log::Event;

use super::super::{Both, at, line};
use super::{accepted, engine_line};

/// The commit that a merged pull's merge made.
const MERGE: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

/// Returns landing's stand-in for the forge scripted with `answers`, each of the pull numbered as given.
fn scripted(answers: Vec<(u32, Result<PullFound, ForgeFailure>)>) -> Scripted {
    Scripted::new(answers.into_iter().map(|(n, answer)| (pull(n), answer)))
}

impl Both {
    /// Looks at `card` at `seconds`, and reads the pulls that the look finds due a read from `forge`.
    async fn reading(&self, seconds: u32, card: CardId, forge: &Scripted) -> Asking {
        let looked = look(&self.board(seconds), card).await.unwrap();
        Landing::new(forge.clone()).read(&looked.links).await
    }

    /// Returns the lines (of the log) of `card`, each as its event, in order.
    async fn events(&self, card: CardId) -> Vec<Event> {
        let entries = self.entries(card).await;
        entries.into_iter().map(|entry| entry.event).collect()
    }

    /// Returns the pull lines (of the log) of `card`, each as its link and the state that it holds, in order.
    async fn pull_lines(&self, card: CardId) -> Vec<(LinkId, PullState)> {
        self.events(card)
            .await
            .iter()
            .filter_map(pull_line)
            .collect()
    }
}

/// Returns the link and the state of a pull line (of the log), `event`, or none where it is another line.
fn pull_line(event: &Event) -> Option<(LinkId, PullState)> {
    if let Event::PullOpened(opened) = event {
        return Some((opened.link, PullState::Open));
    }
    if let Event::PullMerged(merged) = event {
        let commit = merged.commit.clone();
        return Some((merged.link, PullState::Merged { commit }));
    }
    if let Event::PullClosed(closed) = event {
        return Some((closed.link, PullState::Closed));
    }
    None
}

/// The number past which the links' ids are numbered, so that a link's id never meets a card's.
const LINKS: u128 = 0xa_0000;

/// Returns the link numbered `n`'s id, past [`LINKS`].
fn link(n: u32) -> LinkId {
    LinkId::numbered(LINKS + u128::from(n))
}

/// Returns a person's link numbered `n` on `card`, of the kind `pull`, to pull `n`.
fn linked(card: CardId, n: u32) -> Line {
    line(
        card,
        Event::LinkAdded(LinkAdded {
            link: link(n),
            kind: LinkKind::pull(),
            target: Open::Known(Target::Address(pull(n).to_string())),
        }),
    )
}

/// Returns a person's removal of the link numbered `n` from `card`.
fn unlinked(card: CardId, n: u32) -> Line {
    line(
        card,
        Event::LinkRemoved(LinkRemoved {
            link: link(n),
            reason: "Another card's.".to_owned(),
        }),
    )
}

/// Returns the commit of a merge.
fn merge() -> Commit {
    MERGE.parse().unwrap()
}

/// A reading writes, as the platform's, the state that each link that it reached is owed, and a card whose read reached every link is next due at the floor.
///
/// Scenario: a card that the program holds is created at 5 s, and linked at 6 s to pulls 1, 2 and 3, each by a link of the kind `pull`; the forge holds pull 1 open and pull 2 merged, and no pull 3. The engine reads the card at 9 s, and advances it at 10 s with that reading, then again at 11 s with the same reading.
///
/// Expected behavior:
/// - the card's log holds `pull.opened` of link 1 and `pull.merged` of link 2, in that order, and nothing of link 3;
/// - the second advance writes nothing more, since each line already holds what its pull is;
/// - the card is next due at the floor, 900 s after the second advance, since pulls 1 and 3 are still due a read.
#[tokio::test]
async fn a_reading_writes_what_each_link_is_owed_and_the_card_is_due_at_the_floor() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1), linked(made, 2), linked(made, 3)])
        .await;
    let forge = scripted(vec![
        (1, Ok(found(1, PullState::Open))),
        (2, Ok(found(2, PullState::Merged { commit: merge() }))),
    ]);
    let read = Reading::Read(both.reading(9, made, &forge).await);

    both.advance(10, lease, made, &read).await.unwrap();
    both.advance(11, lease, made, &read).await.unwrap();
    let lines = both.pull_lines(made).await;

    assert_eq!(
        lines,
        [
            (link(1), PullState::Open),
            (link(2), PullState::Merged { commit: merge() }),
        ]
    );
    assert_eq!(forge.asked(), [vec![pull(1), pull(2), pull(3)]]);
    assert_eq!(both.due(910).await, []);
    assert_eq!(both.due(911).await, [made]);
    both.remove().await;
}

/// A head of the organisation's log that is busy as the advance comes to write a reading's lines is answered as a busy head, as one that is busy at the platform's move is, and the lines are written by a later advance.
///
/// Scenario: a lock is waited for 200 ms. Two cards that the program holds are created at 5 s, and the first is linked at 6 s to pull 1, which the forge holds open; the engine reads it at 7 s. Another unit accepts the second card at 9 s, and stays open while the engine advances the first at 10 s with that reading. The unit ends, and the engine advances the first card again at 11 s.
///
/// Expected behavior:
/// - the first advance fails as the head is busy, and the card's log holds no pull line;
/// - the second writes `pull.opened` of link 1.
#[tokio::test]
async fn a_head_busy_as_a_readings_lines_are_written_is_answered_as_a_busy_head() {
    let mut both = Both::create_with(Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(10),
    })
    .await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made, other] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[linked(made, 1)]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);
    let read = Reading::Read(both.reading(7, made, &forge).await);

    let held = both.writing(9, &[accepted(other)]).await;
    let busy = both.advance(10, lease, made, &read).await;
    both.board(9).finish(held).await.unwrap();
    let before = both.pull_lines(made).await;
    both.advance(11, lease, made, &read).await.unwrap();
    let after = both.pull_lines(made).await;
    both.remove().await;

    assert_eq!(busy, Err(Failure::HeadBusy));
    assert_eq!(before, []);
    assert_eq!(after, [(link(1), PullState::Open)]);
}

/// The unit judges by what it folds: a link removed since the look gets no line, and one that the reading did not reach keeps the card due at once.
///
/// Scenario: a card that the program holds is created at 5 s and linked at 6 s to pulls 1 and 2; the forge holds both open; the engine reads the card at 7 s. At 8 s a person removes link 1 and links the card to pull 3. The engine advances the card at 10 s with that reading.
///
/// Expected behavior:
/// - the card's log holds `pull.opened` of link 2 alone;
/// - the card is due at 10 s, since the reading did not reach link 3.
#[tokio::test]
async fn a_link_removed_since_the_look_gets_no_line_and_one_added_keeps_the_card_due() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1), linked(made, 2)]).await;
    let forge = scripted(vec![
        (1, Ok(found(1, PullState::Open))),
        (2, Ok(found(2, PullState::Open))),
    ]);
    let read = Reading::Read(both.reading(7, made, &forge).await);
    both.written(8, &[unlinked(made, 1), linked(made, 3)]).await;

    both.advance(10, lease, made, &read).await.unwrap();
    let lines = both.pull_lines(made).await;

    assert_eq!(lines, [(link(2), PullState::Open)]);
    assert_eq!(both.due(9).await, []);
    assert_eq!(both.due(10).await, [made]);
    both.remove().await;
}

/// A merged pull is final and never read again; a closed one is read again, since it may be opened again; a card whose every pull is merged is due for no read.
///
/// Scenario: a card that the program holds is created at 5 s, linked at 6 s to pulls 1 and 2, and holds at 7 s the engine's lines of pull 1 merged and pull 2 closed. The engine looks at it at 8 s; at 9 s a person removes link 2, and the engine advances the card at 10 s with a reading that finds nothing.
///
/// Expected behavior:
/// - the look finds link 2 alone due a read;
/// - after the advance, the card is due at no time.
#[tokio::test]
async fn a_merged_pull_is_final_and_a_closed_one_is_read_again() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1), linked(made, 2)]).await;
    let merged = Event::PullMerged(PullMerged {
        link: link(1),
        commit: merge(),
    });
    let closed = Event::PullClosed(PullClosed { link: link(2) });
    both.written(7, &[engine_line(made, merged), engine_line(made, closed)])
        .await;

    let looked = look(&both.board(8), made).await.unwrap();
    both.written(9, &[unlinked(made, 2)]).await;
    let read = Reading::Read(Landing::new(Scripted::default()).read(&[]).await);
    both.advance(10, lease, made, &read).await.unwrap();

    let links: Vec<LinkId> = looked.links.iter().map(|added| added.link).collect();
    assert_eq!(links, [link(2)]);
    assert_eq!(both.due(100_000).await, []);
    both.remove().await;
}

/// A look waits for no other unit: at a card whose lock another unit holds it finds no link due a read, and does not fail.
///
/// Scenario: a card that the program holds is created at 5 s, and linked at 6 s to pull 1. Another unit locks the card and holds it, and the engine looks at the card at 10 s; the other unit ends, and the engine looks again at 11 s.
///
/// Expected behavior:
/// - the first look answers no link, and its time, 10 s;
/// - the second finds link 1 due a read, at 11 s.
#[tokio::test]
async fn a_look_at_a_card_whose_lock_another_unit_holds_finds_no_link_due() {
    let mut both = Both::create().await;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1)]).await;

    let held = both.locked(9, &[made]).await;
    let skipped = look(&both.board(10), made).await;
    both.board(9).finish(held).await.unwrap();
    let found = look(&both.board(11), made).await.unwrap();
    both.remove().await;

    assert_eq!(
        skipped,
        Ok(Look {
            links: vec![],
            at: at(10)
        })
    );
    let links: Vec<LinkId> = found.links.iter().map(|added| added.link).collect();
    assert_eq!((links, found.at), (vec![link(1)], at(11)));
}

/// A look at a card that holds a line of a newer program's finds no link due a read, and does not fail, since this program reads none of the card's lines.
///
/// Scenario: a card that the program holds is created at 5 s, linked at 6 s to pull 1, and given a note at 7 s, whose line is then written by hand as one of the kind `card.weighed`, which this program does not know. The engine looks at the card at 10 s.
///
/// Expected behavior:
/// - the look answers no link, and its time, 10 s.
#[tokio::test]
async fn a_look_at_a_card_that_holds_a_newer_programs_line_finds_no_link_due() {
    let mut both = Both::create().await;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1)]).await;
    both.noted(7, made).await;
    both.empty
        .kept("UPDATE events SET kind = 'card.weighed' WHERE seq = 3")
        .await
        .unwrap();

    let looked = look(&both.board(10), made).await;
    both.remove().await;

    assert_eq!(
        looked,
        Ok(Look {
            links: vec![],
            at: at(10)
        })
    );
}

/// A card that is due a read and is not read is advanced as it stands, and is due when it may be read: at the end of the forge's rest, or at once.
///
/// Scenario: two cards that the program holds are created at 5 s, each linked at 6 s to a pull of its own. The engine advances the first at 10 s unread until the rest's end at 70 s, and the second at 10 s unread with no time.
///
/// Expected behavior:
/// - neither card's log holds a pull line;
/// - the first is due at 70 s, and the second at 10 s.
#[tokio::test]
async fn a_card_not_read_is_due_when_it_may_be_read() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [resting, spent] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[linked(resting, 1), linked(spent, 2)])
        .await;

    let until = Reading::Unread {
        until: Some(at(70)),
    };
    both.advance(10, lease, resting, &until).await.unwrap();
    let now = Reading::Unread { until: None };
    both.advance(10, lease, spent, &now).await.unwrap();

    assert_eq!(both.pull_lines(resting).await, []);
    assert_eq!(both.pull_lines(spent).await, []);
    assert_eq!(both.due(10).await, [spent]);
    assert_eq!(both.due(70).await, [spent, resting]);
    both.remove().await;
}

/// A card whose own reading the forge failed is due again at the floor, or at the time that the forge named where that is later.
///
/// Scenario: two cards that the program holds are created at 5 s, each linked at 6 s to a pull of its own; the forge answers the first's pull unreachable, and the second's limited until 2000 s. The engine reads each at 9 s and advances each at 10 s with its reading.
///
/// Expected behavior:
/// - the first is due at 910 s, the floor; the second at 2000 s.
#[tokio::test]
async fn a_card_whose_reading_failed_is_due_at_the_floor_or_the_named_time() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [away, limited] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[linked(away, 1), linked(limited, 2)])
        .await;
    let forge = scripted(vec![
        (1, Err(ForgeFailure::Unreachable)),
        (2, Err(ForgeFailure::Limited { until: at(2_000) })),
    ]);

    let first = Reading::Read(both.reading(9, away, &forge).await);
    both.advance(10, lease, away, &first).await.unwrap();
    let second = Reading::Read(both.reading(9, limited, &forge).await);
    both.advance(10, lease, limited, &second).await.unwrap();

    assert_eq!(both.due(909).await, []);
    assert_eq!(both.due(910).await, [away]);
    assert_eq!(both.due(1_999).await, [away]);
    assert_eq!(both.due(2_000).await, [away, limited]);
    both.remove().await;
}

/// A card whose reading the forge failed does not come first after the rest: the card that the rest left unread is read before it is asked again.
///
/// Scenario: two cards that the program holds are created at 5 s, each linked at 6 s to a pull of its own; the forge answers the first's pull unreachable, and holds the second's open. The engine beats at 10 s, and again at 71 s, past the rest's end, keeping its lease and the rest between the two.
///
/// Expected behavior:
/// - the forge was asked for the first card's pull at 10 s, then for the second's at 71 s, and nothing else;
/// - the second card's log holds `pull.opened`; the first is next due at 910 s, the floor after its failed reading, and the second at 971 s, the floor after its reading.
#[tokio::test]
async fn after_a_rest_the_card_left_unread_is_read_before_the_one_that_failed() {
    let mut both = Both::create().await;
    let [away, waiting] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[linked(away, 1), linked(waiting, 2)])
        .await;
    let forge = scripted(vec![
        (1, Err(ForgeFailure::Unreachable)),
        (2, Ok(found(2, PullState::Open))),
    ]);
    let (mut mine, mut rest, mut rotation) = (None, None, Rotation::default());

    for seconds in [10, 71] {
        let engine = both.engine(seconds, &forge);
        let beaten = beat(&engine, &mut mine, &mut rest, &mut rotation).await;
        beaten.unwrap();
    }

    assert_eq!(forge.asked(), [vec![pull(1)], vec![pull(2)]]);
    assert_eq!(both.pull_lines(waiting).await, [(link(2), PullState::Open)]);
    assert_eq!(both.due(909).await, []);
    assert_eq!(both.due(910).await, [away]);
    both.remove().await;
}
