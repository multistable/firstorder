// SPDX-License-Identifier: Apache-2.0
//! When a card's pulls are read again: a pull is due a read until it is merged, as its last pull line (of the log) holds it, and a card's next read is as its last reading says.

use firstorder_flow_domain::{
    DELIVERIES_GATHER_SECONDS, EffectId, EffectKind, KeptEffect, Looked, READ_EVERY_MINUTES,
    due_a_read, next_read,
};
use wire::board::{CardId, LinkId};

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

/// A card's next read is as its reading says: at the floor once the reading reached every link; at once where it fell short; and, where the forge failed it, after as long as it has been failing, never before the forge's rest ends.
///
/// Scenario: at 100 seconds past noon, the try of a reading that has failed since noon reached every link; fell short; was failed by a forge that rests until 160 seconds past noon; and by one that rests until 2000 seconds past it.
///
/// Expected behavior:
/// - it is due 15 minutes on, at 1000 seconds past noon, and fails no more; at once, and fails no more; 100 seconds on, at 200, and fails since noon; at the rest's end, and fails since noon.
#[test]
fn a_cards_next_read_is_as_its_reading_says() {
    let tried = KeptEffect {
        id: EffectId::numbered(1),
        card: CardId::numbered(1),
        kind: EffectKind::ReadPulls,
        tries: 2,
        due: at(0),
        ends: Some(at(200)),
        failing_since: Some(at(0)),
    };
    let table = [
        (Looked::Reached, at(1_000), None),
        (Looked::Short, at(100), None),
        (Looked::Failed { rests: at(160) }, at(200), Some(at(0))),
        (Looked::Failed { rests: at(2_000) }, at(2_000), Some(at(0))),
    ];

    for (looked, due, failing_since) in table {
        let settled = KeptEffect {
            due,
            ends: None,
            failing_since,
            ..tried
        };
        assert_eq!(next_read(tried, looked, at(100)), settled, "{looked:?}");
    }
    assert_eq!((READ_EVERY_MINUTES, DELIVERIES_GATHER_SECONDS), (15, 60));
}
