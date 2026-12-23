// SPDX-License-Identifier: Apache-2.0
//! When a card's pulls are read again: a pull is due a read until it is merged, as its last pull line (of the log) holds it, and a card's next read is as what the beat read of it says.

use firstorder_flow_domain::{Looked, READ_EVERY_MINUTES, due_a_read, next_read};
use wire::board::LinkId;

use crate::fixtures::{Log, at, pull, unlinked};

/// Returns the link numbered `n`'s id, as the fixtures' pull lines write it.
fn link(n: u32) -> LinkId {
    format!("00000000-0000-0000-0000-{n:012}").parse().unwrap()
}

/// A pull is due a read while the run holds it as none, open or closed, and not once it holds it merged, which is final; the link's removal forgets what the run held of it.
///
/// Scenario: the run of a card's log, for link 1: no line of it; found open; found open then closed; found closed then open again; found merged; found merged then its link removed.
///
/// Expected behavior:
/// - each is due a read but the merged pull; once its link is removed, the run holds nothing of it, so a link of that id is due again.
#[test]
fn a_pull_is_due_a_read_until_it_is_merged() {
    let table = [
        (Log::default(), true),
        (Log::default().program(pull("pull.opened", 1)), true),
        (
            Log::default()
                .program(pull("pull.opened", 1))
                .program(pull("pull.closed", 1)),
            true,
        ),
        (
            Log::default()
                .program(pull("pull.closed", 1))
                .program(pull("pull.opened", 1)),
            true,
        ),
        (Log::default().program(pull("pull.merged", 1)), false),
        (
            Log::default()
                .program(pull("pull.merged", 1))
                .person(0, unlinked(1)),
            true,
        ),
    ];

    let due: Vec<bool> = table
        .iter()
        .map(|(log, _)| due_a_read(&log.run(), &link(1)))
        .collect();

    let expected: Vec<bool> = table.iter().map(|(_, due)| *due).collect();
    assert_eq!(due, expected);
}

/// A card's next read is as what the beat read of it says: the floor once a reading reached every link; at once where it fell short; the later of the floor and the forge's named time where the forge failed it; and when it may be read where it was not.
///
/// Scenario: at noon, a reading that reached every link; one that fell short; one that the forge failed naming no time, naming a time before the floor, and naming one after it; a card not read until 70 s past noon; and one not read, with no time.
///
/// Expected behavior:
/// - the floor, 15 minutes after noon; noon; the floor; the floor; the time named; 70 s past noon; noon.
#[test]
fn a_cards_next_read_is_as_its_reading_says() {
    let noon = at(0);
    let floor = at(READ_EVERY_MINUTES * 60);
    let later = at(2_000);
    let table = [
        (Looked::Reached, floor),
        (Looked::Short, noon),
        (Looked::Failed { named: None }, floor),
        (
            Looked::Failed {
                named: Some(at(60)),
            },
            floor,
        ),
        (Looked::Failed { named: Some(later) }, later),
        (
            Looked::Unread {
                until: Some(at(70)),
            },
            at(70),
        ),
        (Looked::Unread { until: None }, noon),
    ];

    for (looked, next) in table {
        assert_eq!(next_read(looked, noon), next, "{looked:?}");
    }
    assert_eq!(READ_EVERY_MINUTES, 15);
}
