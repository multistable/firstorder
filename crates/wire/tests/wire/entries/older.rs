// SPDX-License-Identifier: Apache-2.0
//! What a program wrote before a card named its channel and its owner: a line of the log, a command that a key keeps, and a card view, each read and written back as it came.

use firstorder_wire::Sample;
use firstorder_wire::board::{CardView, Command, Create};
use firstorder_wire::log::Entry;
use serde_json::{Value, json};

use crate::contracts::{CARD_VIEW, EVENTS, admits, definition, schema};

/// Returns the line of a card's creating, as a program wrote it before a card named its channel and its owner.
fn created() -> Value {
    json!({
        "seq": 7,
        "at": "2026-12-19T10:00:00Z",
        "actor": "00000000-0000-0000-0000-000000000003",
        "via": "cli",
        "policy": 1,
        "card": "00000000-0000-0000-0000-00000000000b",
        "revision": 1,
        "kind": "card.created",
        "payload": {
            "id": "00000000-0000-0000-0000-00000000000b",
            "board": "factory",
            "number": 2,
            "title": "Name the export's file",
            "body": "",
            "priority": 0,
            "reporter": "00000000-0000-0000-0000-000000000003",
            "holder": {"who": "program"},
            "role": "intake"
        }
    })
}

/// A line of a card's creating that names no channel and no owner is read, and written back as it came: neither is made up, and neither is null.
///
/// Scenario: a line that an earlier program wrote is held to the committed schemas, read as an entry, and written again.
///
/// Expected behavior:
/// - the schema of an entry admits it, and the definition of `card.created` its payload;
/// - it is written as it was read, field for field.
#[test]
fn a_created_line_with_no_channel_and_no_owner_is_written_back_as_it_came() {
    let root = schema(EVENTS);
    let line = created();
    let read: Entry = serde_json::from_value(line.clone()).unwrap();

    assert!(admits(&root, &line), "{line}");
    assert!(admits(&definition(&root, "card.created"), &line["payload"]));
    assert_eq!(serde_json::to_value(&read).unwrap(), line);
}

/// A create that a key keeps with no channel is the create sent again with none, so that its key still answers it.
///
/// Scenario: a create is read as an earlier program kept it, which knew no channel, and compared with the sample create that says only its title; then it is written again.
///
/// Expected behavior:
/// - the two are the same command;
/// - it is written as it was kept.
#[test]
fn a_create_kept_with_no_channel_is_the_same_command_sent_again() {
    let kept = json!({
        "command": "create",
        "args": {
            "id": "00000000-0000-0000-0000-00000000000b",
            "title": "Name the export's file",
            "tags": []
        }
    });
    let read: Command = serde_json::from_value(kept.clone()).unwrap();

    assert_eq!(read, Command::Create(Create::samples().remove(1)));
    assert_eq!(serde_json::to_value(&read).unwrap(), kept);
}

/// A card view that an earlier program answered, which names no channel and no owner, is read, and neither is made up.
///
/// Scenario: the sample view that gives both is written, both are taken out of it, and it is held to the committed schema, read, and written again.
///
/// Expected behavior:
/// - the schema admits it;
/// - it is written as it was read.
#[test]
fn a_card_view_with_no_channel_and_no_owner_is_read_as_it_came() {
    let mut view = serde_json::to_value(CardView::samples().remove(0)).unwrap();
    for field in ["channel", "owner"] {
        assert!(view.as_object_mut().unwrap().remove(field).is_some());
    }
    let read: CardView = serde_json::from_value(view.clone()).unwrap();

    assert!(
        admits(&definition(&schema(CARD_VIEW), "CardView"), &view),
        "{view}"
    );
    assert_eq!(serde_json::to_value(&read).unwrap(), view);
}
