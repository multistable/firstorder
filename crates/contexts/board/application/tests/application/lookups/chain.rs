// SPDX-License-Identifier: Apache-2.0
//! The first line where the chain of a log is broken, found over the whole log a run at a time, and while the log is written to.

use std::num::NonZeroU16;
use std::sync::Mutex;

use board_ports::suite::{ByHand, Stores, Twist, Twisted, board, card, created, created_on};
use firstorder_board_application::{Broken, How, Store, first_broken};
use wire::board::{NoteAdded, Seq};
use wire::log::Event;

use crate::given::kept;

/// Returns a note of `text`.
fn note(text: &str) -> Event {
    Event::NoteAdded(NoteAdded {
        text: text.to_owned(),
        private: false,
    })
}

/// Returns a chain broken at the line `seq` by `how`.
fn broken(seq: u64, how: How) -> Option<Broken> {
    Seq::new(seq).map(|seq| Broken { seq, how })
}

/// A log is held to its chain whole, whatever number of its lines is read at a time: one whose lines and head are as they were written holds, and the first line where another is broken is the same.
///
/// Scenario: the card 1 is created with three notes, the lines 1 to 4, and the log is held to its chain by runs of 1, 2, 3, 4, 5 and 100 lines. So it is again once the text of the line 3 is changed by hand, once the line 2 is taken out by hand, and once the line 4 is taken out of a log of its own.
///
/// Expected behavior:
/// - as it was written, it holds at each size of the run;
/// - changed, it is broken at the line 3 by its digest, at each;
/// - without the line 2, it is broken at the line 3 by its number, at each;
/// - the other, without its last line, is broken at 4 by its head, at each.
#[tokio::test]
async fn a_whole_log_is_held_to_its_chain_whatever_the_run() {
    let empty = kept(&["main"]).await;
    let other = kept(&["main"]).await;
    for database in [&empty, &other] {
        let notes = vec![note("noted"); 3];
        created_on(&database.store(), &board("main"), card(1), 1, &notes).await;
    }

    let mut found = Vec::new();
    let changed = r#"{"text":"It was never said."}"#.to_owned();
    for (database, row) in [
        (&empty, None),
        (&empty, Some(ByHand::Payload(3, changed))),
        (&empty, Some(ByHand::Removed(2))),
        (&other, Some(ByHand::Removed(4))),
    ] {
        if let Some(row) = row {
            database.write_by_hand(row).await;
        }
        let mut of_each = Vec::new();
        for run in [1, 2, 3, 4, 5, 100] {
            let run = NonZeroU16::new(run).unwrap();
            of_each.push(first_broken(&database.store(), run).await.unwrap());
        }
        found.push(of_each);
    }
    empty.remove().await.unwrap();
    other.remove().await.unwrap();

    let expected = [
        None,
        broken(3, How::Digest),
        broken(3, How::Number),
        broken(4, How::Head),
    ];
    assert_eq!(found, expected.map(|one| vec![one; 6]));
}

/// A line that is written while the log is read does not break its chain: it is judged as the others are before the head, which moved with it, is held to the last.
///
/// Scenario: the card 1 is created with a note, the lines 1 and 2. A unit creates the card 2 and holds before it finishes; the log is held to its chain, by a run of 100 lines, through a store that lets that unit finish once the run was read.
///
/// Expected behavior:
/// - the log holds, and its head is then the line 3.
#[tokio::test]
async fn a_line_written_while_the_log_is_read_breaks_nothing() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    created_on(&store, &board("main"), card(1), 1, &[note("noted")]).await;
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock_board(unit, &board("main")).await.unwrap();
    let (unit, _) = store.lock(unit, card(2)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let line = created(card(2), &board("main"), 2);
    let (holding, _) = store.append(unit, &[line]).await.unwrap();
    let written_to = Twisted::new(
        empty.store(),
        Twist::FinishedAfterTheRead(Mutex::new(Some(holding))),
    );

    let found = first_broken(&written_to, NonZeroU16::new(100).unwrap()).await;
    let head = store.follow(None, NonZeroU16::MIN).await.unwrap().head;
    empty.remove().await.unwrap();

    assert_eq!(found, Ok(None));
    assert_eq!(head, Seq::new(3));
}
