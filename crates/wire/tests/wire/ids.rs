// SPDX-License-Identifier: Apache-2.0
//! The ids, the names and the priority, as each is read from text.

use firstorder_wire::Code;
use firstorder_wire::board::{CardId, CommandKey, LinkKind, Priority, TagName};
use serde_json::json;

use crate::contracts::{COMMANDS, admits, definition, schema};

/// An id is read from a UUID, and from nothing else.
///
/// Scenario: a card's id is read from a UUID, and from a card's name in words; then each is read from JSON.
///
/// Expected behavior:
/// - the UUID is read, and written back as it was;
/// - the name is refused with `bad_ref` from text, and refused from JSON.
#[test]
fn an_id_is_read_from_a_uuid_alone() {
    let uuid = "6f9619ff-8b86-4011-b42d-00c04fc964ff";

    assert_eq!(uuid.parse::<CardId>().unwrap().to_string(), uuid);
    assert_eq!(
        "card twelve".parse::<CardId>().unwrap_err().code(),
        Code::BadRef
    );
    assert!(serde_json::from_value::<CardId>(json!(uuid)).is_ok());
    assert!(serde_json::from_value::<CardId>(json!("card twelve")).is_err());
}

/// A name is any text but the empty one.
///
/// Scenario: a tag's name is read from a text with a colon in it, and from the empty text; then each is read from JSON.
///
/// Expected behavior:
/// - the text is read as it is;
/// - the empty text is refused with `bad_ref` from text, and refused from JSON.
#[test]
fn a_name_is_any_text_but_the_empty_one() {
    assert_eq!(
        "channel:slack".parse::<TagName>().unwrap().as_str(),
        "channel:slack"
    );
    assert_eq!("".parse::<TagName>().unwrap_err().code(), Code::BadRef);
    assert!(serde_json::from_value::<TagName>(json!("channel:slack")).is_ok());
    assert!(serde_json::from_value::<TagName>(json!("")).is_err());
}

/// A command's key is a name: its sender makes it, and any text but the empty one serves.
///
/// Scenario: a command's key is read from a text that a sender made, and from the empty text.
///
/// Expected behavior:
/// - the text is read as it is;
/// - the empty text is refused with `bad_ref`.
#[test]
fn a_commands_key_is_any_text_but_the_empty_one() {
    assert_eq!(
        "night-run:3".parse::<CommandKey>().unwrap().as_str(),
        "night-run:3"
    );
    assert_eq!("".parse::<CommandKey>().unwrap_err().code(), Code::BadRef);
}

/// The one kind of link that a rule judges is `duplicate`, and any other kind is read as written.
///
/// Scenario: the kind of a link to the card that a card duplicates is asked for, and a kind that no rule judges is read from JSON.
///
/// Expected behavior:
/// - the kind is written `duplicate`;
/// - the other kind is read as written.
#[test]
fn a_duplicate_is_the_one_judged_kind_of_link() {
    assert_eq!(LinkKind::duplicate().as_str(), "duplicate");
    assert_eq!(
        serde_json::from_value::<LinkKind>(json!("thread"))
            .unwrap()
            .as_str(),
        "thread"
    );
}

/// A priority is a whole number from 0 to 4.
///
/// Scenario: a priority is read from JSON at each bound and past the upper one.
///
/// Expected behavior:
/// - 0 and 4 are read, say their value, and are written back as they were;
/// - 5 is refused.
#[test]
fn a_priority_is_from_0_to_4() {
    for n in [0, 4] {
        let priority: Priority = serde_json::from_value(json!(n)).unwrap();

        assert_eq!(priority.get(), n);
        assert_eq!(serde_json::to_value(priority).unwrap(), json!(n));
    }
    assert!(serde_json::from_value::<Priority>(json!(5)).is_err());
}

/// Each name's and the priority's published definition refuses what the type refuses, and admits what it reads.
///
/// Scenario: each name's definition in the commands' contract is given a text and the empty text; the arguments of `create` are given a priority at its upper bound and past it; the priority's definition is read for its values.
///
/// Expected behavior:
/// - each name's definition admits the text and refuses the empty one;
/// - the arguments admit the priority 4 and refuse 5;
/// - the priority gives 0 to 4 as its `examples`, and its description says what each means, 0 never the most urgent.
#[test]
fn each_name_and_the_priority_are_published_as_they_are_read() {
    let root = schema(COMMANDS);
    let names = [
        "BoardId",
        "CardType",
        "TagName",
        "LinkKind",
        "CheckName",
        "OptionKey",
    ];

    for name in names {
        assert!(admits(&definition(&root, name), &json!("x")), "{name}");
        assert!(!admits(&definition(&root, name), &json!("")), "{name}");
    }
    let create = |priority| json!({"id": "00000000-0000-0000-0000-000000000001", "title": "Export", "tags": [], "priority": priority});
    assert!(admits(&definition(&root, "create"), &create(4)));
    assert!(!admits(&definition(&root, "create"), &create(5)));
    let priority = &root["$defs"]["Priority"];
    let said = priority["description"].as_str().unwrap();
    assert_eq!(priority["examples"], json!([0, 1, 2, 3, 4]));
    for told in [
        "`0` says that no one has said, and is never the most urgent",
        "`1` is the most urgent",
        "`4` is the least",
    ] {
        assert!(said.contains(told), "{told}");
    }
}
