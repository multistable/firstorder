// SPDX-License-Identifier: Apache-2.0
//! The committed files against the types that they are written from.

use firstorder_wire::{Generated, generated};

use crate::contracts::{COMMANDS, DESCRIBE, EVENTS};

/// The schema of `dev cases`, as the repository holds it.
const DEV_CASES: &str = include_str!("../../../../contracts/dev-cases.json");

/// Returns the file that the crate generates for `describe`, the first that it lists.
fn describe() -> Option<Generated> {
    generated().into_iter().next()
}

/// The committed schema of `describe` is what its type says now.
///
/// Scenario: the file that the crate generates is compared with the one in the repository.
///
/// Expected behavior:
/// - its path is `contracts/describe.json`;
/// - the committed text is not stale.
#[test]
fn the_committed_schema_is_what_the_type_says() {
    let file = describe().unwrap();

    assert_eq!(file.path, "contracts/describe.json");
    assert!(
        !file.stale(Some(DESCRIBE)),
        "run `cargo run --package firstorder-wire --example schemas`, and commit what it writes"
    );
}

/// A schema that was edited by hand, or left behind by a change of its type, is stale.
///
/// Scenario: the committed schema is planted with one fault at a time: a field's name changed, the last line feed lost, and no file at all.
///
/// Expected behavior:
/// - each is stale.
#[test]
fn a_planted_schema_is_stale() {
    let file = describe().unwrap();
    let renamed = DESCRIBE.replace("\"version\"", "\"release\"");
    assert_ne!(renamed, DESCRIBE);

    assert!(file.stale(Some(&renamed)));
    assert!(file.stale(Some(DESCRIBE.trim_end())));
    assert!(file.stale(None));
}

/// Each committed contract is what its type writes now.
///
/// Scenario: each file that the crate generates is compared with the one that the repository holds at its path.
///
/// Expected behavior:
/// - the crate generates the four contracts, at their paths;
/// - no committed one is stale.
#[test]
fn each_committed_contract_is_what_its_type_writes() {
    let committed = [
        ("contracts/describe.json", DESCRIBE),
        ("contracts/dev-cases.json", DEV_CASES),
        ("contracts/events.json", EVENTS),
        ("contracts/commands.json", COMMANDS),
    ];
    let files = generated();

    assert_eq!(
        files.iter().map(|file| file.path).collect::<Vec<_>>(),
        committed.map(|(path, _)| path)
    );
    for (file, (_, text)) in files.iter().zip(committed) {
        assert!(!file.stale(Some(text)), "{} is stale", file.path);
    }
}
