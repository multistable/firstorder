// SPDX-License-Identifier: Apache-2.0
//! What an earlier program wrote: before a card named its channel and its owner, a line of the log, a command that a key keeps, and a card view; before a card view said which of its texts hide something, a card view; before an ask's view said who settled it, when and in what words, an ask's view; before a card view said who closed the card, and through which door, a card view; and before a turn's start said what its kind may read, its line; each read and written back as it came.

use firstorder_wire::Sample;
use firstorder_wire::board::{AskView, CardView, Command, Create};
use firstorder_wire::log::{Entry, Event};
use serde_json::{Value, json};

use crate::contracts::{ASK_VIEW, CARD_VIEW, EVENTS, admits, definition, schema};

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

/// The line of a turn's start that says nothing of what its kind may read, as an earlier program wrote each, is read, and written back as it came: nothing is made up of it.
///
/// Scenario: the start of an investigation's turn, as an earlier program wrote it, is held to the committed schemas, read as an entry, and written again.
///
/// Expected behavior:
/// - the schema of an entry admits it, and the definition of `turn.started` its payload;
/// - what is read says nothing of what the turn's kind may read;
/// - it is written as it was read, field for field.
#[test]
fn an_old_start_of_a_turn_says_nothing_of_what_its_kind_may_read() {
    let root = schema(EVENTS);
    let line = json!({
        "seq": 8,
        "at": "2026-12-28T10:00:00Z",
        "actor": "00000000-0000-0000-0000-000000000001",
        "via": "engine",
        "policy": 1,
        "card": "00000000-0000-0000-0000-00000000000b",
        "revision": 2,
        "kind": "turn.started",
        "payload": {"turn": 1, "session": 1, "kind": "investigate", "occasion": "first"}
    });
    let read: Entry = serde_json::from_value(line.clone()).unwrap();

    assert!(admits(&root, &line), "{line}");
    assert!(admits(&definition(&root, "turn.started"), &line["payload"]));
    assert!(
        matches!(&read.event, Event::TurnStarted(started) if started.may_read.is_none()),
        "{read:?}"
    );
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

/// A card view that an earlier program answered, which says neither whom it names, by name and part, nor what its reader may do, is read, and nothing of either is made up.
///
/// Scenario: the sample view that says both is written, both are taken out of it, and it is held to the committed schema, read, and written again.
///
/// Expected behavior:
/// - the schema admits it;
/// - it is written as it was read.
#[test]
fn a_card_view_that_says_nothing_of_its_people_or_its_reader_is_read_as_it_came() {
    let mut view = serde_json::to_value(CardView::samples().remove(0)).unwrap();
    for field in ["people", "may"] {
        let taken = view.as_object_mut().unwrap().remove(field);
        assert!(taken.is_some(), "{field}");
    }
    let read: CardView = serde_json::from_value(view.clone()).unwrap();

    assert!(
        admits(&definition(&schema(CARD_VIEW), "CardView"), &view),
        "{view}"
    );
    assert_eq!(serde_json::to_value(&read).unwrap(), view);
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

/// The fields of a card view that say that a text hides something, each with the place of the object that holds it in the sample view that gives them all.
const HIDES: [(&str, &str); 6] = [
    ("", "title_hides"),
    ("", "body_hides"),
    ("/comments/0", "body_hides"),
    ("/asks/0", "put_hides"),
    ("/asks/0", "settled_hides"),
    ("/asks/2", "settled_hides"),
];

/// A card view that an earlier program answered, which says of no text whether it hides something, is read, and nothing is made up of it.
///
/// Scenario: the sample view whose title, body, first comment, first ask, that ask's answer and the third ask's withdrawal are each said to hide something is written, the six fields are taken out of it, and it is held to the committed schema, read, and written again.
///
/// Expected behavior:
/// - the sample gives each of the six fields;
/// - the schema admits the view without them;
/// - it is written as it was read.
#[test]
fn a_card_view_that_says_nothing_of_hidden_text_is_read_as_it_came() {
    let mut view = serde_json::to_value(CardView::samples().remove(0)).unwrap();
    for (place, field) in HIDES {
        let holder = view.pointer_mut(place).unwrap().as_object_mut().unwrap();
        assert_eq!(holder.remove(field), Some(json!(true)), "{place}/{field}");
    }
    let read: CardView = serde_json::from_value(view.clone()).unwrap();

    assert!(
        admits(&definition(&schema(CARD_VIEW), "CardView"), &view),
        "{view}"
    );
    assert_eq!(serde_json::to_value(&read).unwrap(), view);
}

/// An ask that an earlier program answered as settled, saying neither by whom nor when nor in what words, is read, and nothing is made up of it.
///
/// Scenario: the sample ask that was answered by an option and words, and the one that was withdrawn, are each written; who settled it, when, the words or the reason, and that these hide something, are taken out; and it is held to the committed schema, read, and written again.
///
/// Expected behavior:
/// - each sample gives four such fields: all of them but the reason, and all of them but the words;
/// - the schema admits each without them;
/// - each is written as it was read.
#[test]
fn an_ask_view_that_does_not_say_who_settled_it_is_read_as_it_came() {
    let schema = definition(&schema(ASK_VIEW), "AskView");
    for (at, said) in [(0, "words"), (2, "reason")] {
        let mut view = serde_json::to_value(AskView::samples().remove(at)).unwrap();
        for field in ["settled_by", "settled_at", said, "settled_hides"] {
            let taken = view.as_object_mut().unwrap().remove(field);
            assert!(taken.is_some(), "{field}");
        }
        let read: AskView = serde_json::from_value(view.clone()).unwrap();

        assert!(admits(&schema, &view), "{view}");
        assert_eq!(serde_json::to_value(&read).unwrap(), view);
    }
}

/// A card view that an earlier program answered of a closed card, which said neither who closed it nor through which door, is read, and neither is made up.
///
/// Scenario: the sample view of a closed card is written; who closed it and the door are taken out; and it is held to the committed schema, read, and written again.
///
/// Expected behavior:
/// - the sample gives both;
/// - the schema admits the view without them;
/// - it is written as it was read.
#[test]
fn a_close_that_does_not_say_who_made_it_is_read_as_it_came() {
    let mut view = serde_json::to_value(CardView::samples().remove(0)).unwrap();
    let closed = view["closed"].as_object_mut().unwrap();
    let taken = ["by", "via"].map(|field| closed.remove(field).is_some());

    let read: CardView = serde_json::from_value(view.clone()).unwrap();

    assert_eq!(taken, [true, true]);
    let shape = definition(&schema(CARD_VIEW), "CardView");
    assert!(admits(&shape, &view), "{view}");
    assert_eq!(serde_json::to_value(&read).unwrap(), view);
}

/// That a text hides something is written only where it is true: beside a text that hides nothing no field stands, and never false.
///
/// Scenario: the sample view that says it of six texts is changed to say it of none, and written; and the sample view that says it of none is written.
///
/// Expected behavior:
/// - neither writes any of the fields, on the card, on a comment or on an ask.
#[test]
fn that_a_text_hides_something_is_written_only_where_it_is_true() {
    let mut said = CardView::samples().remove(0);
    said.title_hides = false;
    said.body_hides = false;
    said.comments[0].body_hides = false;
    for ask in &mut said.asks {
        (ask.put_hides, ask.settled_hides) = (false, false);
    }
    let written = serde_json::to_value(&said).unwrap();
    let open = serde_json::to_value(CardView::samples().remove(1)).unwrap();

    for (place, field) in HIDES {
        let holder = written.pointer(place).unwrap().as_object().unwrap();
        assert!(!holder.contains_key(field), "{place}/{field}");
    }
    for field in ["title_hides", "body_hides"] {
        assert!(!open.as_object().unwrap().contains_key(field), "{field}");
    }
}
