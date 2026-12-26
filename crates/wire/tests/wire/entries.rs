// SPDX-License-Identifier: Apache-2.0
//! The log's entries and their events against `contracts/events.json`.

#[cfg(test)]
mod kinds;
#[cfg(test)]
mod older;

use std::num::{NonZeroU16, NonZeroU64};

use firstorder_wire::board::{Bytes, CardMoved, GREATEST_EXACT, Seq, Why};
use firstorder_wire::log::{Entry, Event};
use firstorder_wire::{Sample, Time};
use jiff::Timestamp;
use serde_json::{Value, json};

use crate::contracts::{EVENTS, admits, bare, definition, open_fields, schema};

/// The kinds of event that the brief of this crate declares, in its order.
const KINDS: &[&str] = &[
    "card.created",
    "card.edited",
    "card.moved",
    "card.accepted",
    "card.declined",
    "card.closed",
    "card.reopened",
    "card.split",
    "card.taken",
    "card.handed_back",
    "card.assigned",
    "comment.added",
    "comment.edited",
    "comment.withdrawn",
    "note.added",
    "tag.added",
    "tag.removed",
    "link.added",
    "link.removed",
    "file.attached",
    "ask.put",
    "ask.shown",
    "ask.answered",
    "ask.withdrawn",
    "check.set",
    "check.waived",
    "turn.started",
    "attempt.lost",
    "turn.stopping",
    "turn.ended",
    "card.handed_on",
    "pull.opened",
    "pull.merged",
    "pull.closed",
    "attempt.claimed",
    "attempt.started",
    "grant.given",
    "grant.revoked",
];

/// Returns each sample entry as it is written.
pub(crate) fn written() -> Vec<Value> {
    Entry::samples()
        .iter()
        .map(|entry| serde_json::to_value(entry).unwrap())
        .collect()
}

/// Each sample entry is admitted by the schema, its payload by the definition of its kind, and it reads back as it was.
///
/// Scenario: every sample entry, at least one of each kind, is written as JSON, held to the committed schema and to its kind's definition, and read again.
///
/// Expected behavior:
/// - the schema admits the entry;
/// - the definition named for its kind admits its payload;
/// - read back, it is the sample.
#[test]
fn each_sample_entry_is_admitted_and_reads_back() {
    let root = schema(EVENTS);
    let samples = Entry::samples();
    assert_ne!(samples.len(), 0);

    for (entry, line) in samples.iter().zip(written()) {
        let kind = line["kind"].as_str().unwrap();

        assert!(admits(&root, &line), "{line}");
        assert!(admits(&definition(&root, kind), &line["payload"]), "{line}");
        assert_eq!(
            &serde_json::from_value::<Entry>(line.clone()).unwrap(),
            entry
        );
    }
}

/// The kinds that the schema knows are the brief's, and each has a definition and a sample.
///
/// Scenario: the known kinds of the committed schema are compared with the brief's list, with the definitions, and with the kinds of the samples.
///
/// Expected behavior:
/// - the schema knows the brief's kinds, in its order, and no other;
/// - each has a definition named for it;
/// - the samples hold each kind, and no other.
#[test]
fn the_known_kinds_are_the_briefs_each_with_a_definition_and_a_sample() {
    let root = schema(EVENTS);
    let known: Vec<&str> = root["properties"]["kind"]["x-known-values"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut sampled: Vec<String> = written()
        .iter()
        .map(|line| line["kind"].as_str().unwrap().to_owned())
        .collect();
    sampled.dedup();

    assert_eq!(known, KINDS);
    for &kind in KINDS {
        assert!(root["$defs"].get(kind).is_some(), "{kind}");
    }
    assert_eq!(sampled, KINDS);
}

/// An entry of a kind that the schema does not know is admitted, and a kind's payload is held to its own definition.
///
/// Scenario: the first sample entry is given a kind that no program knows yet; and the payload of the sample of `card.created` is held to the definition of `card.moved`.
///
/// Expected behavior:
/// - the schema admits the entry of the unknown kind;
/// - the definition of `card.moved` refuses the payload of `card.created`.
#[test]
fn a_kind_is_open_and_each_kind_has_its_own_payload() {
    let root = schema(EVENTS);
    let mut newer = written().remove(0);
    let created = newer["payload"].clone();
    newer["kind"] = json!("card.imported");

    assert!(admits(&root, &newer), "{newer}");
    assert!(!admits(&definition(&root, "card.moved"), &created));
}

/// An entry, and each kind's payload, with every field that it may leave out left out, is written with none of them.
///
/// Scenario: each sample entry, and each sample payload, is stripped of every field that its schema does not require, read into its type, and written again.
///
/// Expected behavior:
/// - it is written as it was read, with no field written as null;
/// - its schema admits what is written.
#[test]
fn each_shape_with_its_optional_fields_left_out_writes_none_of_them() {
    let root = schema(EVENTS);

    for line in written() {
        let kind = line["kind"].as_str().unwrap();
        let entry = bare(&line, &root);
        let payload = bare(&line["payload"], &root["$defs"][kind]);
        let event = json!({ "kind": kind, "payload": payload });
        let read: Event = serde_json::from_value(event.clone()).unwrap();
        let entry_read: Entry = serde_json::from_value(entry.clone()).unwrap();

        assert_eq!(serde_json::to_value(&read).unwrap(), event, "{kind}");
        assert_eq!(serde_json::to_value(&entry_read).unwrap(), entry, "{kind}");
        assert!(admits(&definition(&root, kind), &payload), "{kind}");
        assert!(admits(&root, &entry), "{kind}");
    }
}

/// A field that a shape may leave out is never null.
///
/// Scenario: the first sample entry is given a `cause` of null, and so is the sample move that its platform made a `cites`.
///
/// Expected behavior:
/// - the schema refuses the entry;
/// - the definition of `card.moved` refuses the move.
#[test]
fn a_field_that_may_be_left_out_is_never_null() {
    let root = schema(EVENTS);
    let mut entry = written().remove(0);
    entry["cause"] = Value::Null;
    let mut moved = serde_json::to_value(&CardMoved::samples()[0]).unwrap();
    moved["cites"] = Value::Null;

    assert!(!admits(&root, &entry), "{entry}");
    assert!(!admits(&definition(&root, "card.moved"), &moved), "{moved}");
}

/// An entry whose id or time is malformed is refused.
///
/// Scenario: the first sample entry is given an actor that is a name in words, and then a time that is a word.
///
/// Expected behavior:
/// - the schema and the type each refuse each.
#[test]
fn an_entry_with_a_malformed_id_or_time_is_refused() {
    let root = schema(EVENTS);
    let mut named = written().remove(0);
    named["actor"] = json!("card twelve");
    let mut worded = written().remove(0);
    worded["at"] = json!("yesterday");

    assert!(!admits(&root, &named), "{named}");
    assert!(!admits(&root, &worded), "{worded}");
    assert!(serde_json::from_value::<Entry>(named).is_err());
    assert!(serde_json::from_value::<Entry>(worded).is_err());
}

/// A line has a whole spot or none: half a spot, or a malformed one, is refused, and a line with none is about the install.
///
/// Scenario: the first sample entry is given a card without its revision, a revision without its card, the revision 0, and a card that is no UUID; then it is stripped of both.
///
/// Expected behavior:
/// - the schema and the type each refuse each of the four;
/// - stripped of both, the schema admits it, and the type reads a line with no spot, which it writes back as it was.
#[test]
fn a_line_has_a_whole_spot_or_none() {
    let root = schema(EVENTS);
    let line = written().remove(0);
    let without = |field: &str| {
        let mut half = line.clone();
        half.as_object_mut().unwrap().remove(field);
        half
    };
    let with = |field: &str, value: Value| {
        let mut wrong = line.clone();
        wrong[field] = value;
        wrong
    };
    let refused = [
        without("revision"),
        without("card"),
        with("revision", json!(0)),
        with("card", json!("card twelve")),
    ];
    let mut install = without("revision");
    install.as_object_mut().unwrap().remove("card");

    for wrong in refused {
        assert!(!admits(&root, &wrong), "{wrong}");
        assert!(
            serde_json::from_value::<Entry>(wrong.clone()).is_err(),
            "{wrong}"
        );
    }
    let read: Entry = serde_json::from_value(install.clone()).unwrap();
    assert!(admits(&root, &install));
    assert_eq!(read.spot, None);
    assert_eq!(serde_json::to_value(&read).unwrap(), install);
}

/// A move is written with the platform's code, with a citation, or with neither, and one with both is refused when it is read.
///
/// Scenario: the three sample moves are written, one on each ground; then a move with both the platform's code and a citation is read.
///
/// Expected behavior:
/// - the platform's move is written with `why` alone, the cited one with `cites` alone, and the mover's own with neither;
/// - the move with both is not read.
#[test]
fn a_move_is_written_with_its_one_ground() {
    let written: Vec<String> = CardMoved::samples()
        .iter()
        .map(|moved| serde_json::to_string(moved).unwrap())
        .collect();
    let both = json!({
        "from": "working",
        "to": "needs_person",
        "why": "handed_on",
        "cites": "00000000-0000-0000-0000-000000000015",
    });

    assert_eq!(
        written,
        [
            r#"{"from":"waiting_for_yes","to":"waiting_to_start","why":"accepted"}"#,
            r#"{"from":"waiting_for_yes","to":"dropped","cites":"00000000-0000-0000-0000-000000000015"}"#,
            r#"{"from":"working","to":"needs_person"}"#,
        ]
    );
    assert!(serde_json::from_value::<CardMoved>(both).is_err());
}

/// A reader keeps a value of a set that may grow that it does not know, and writes it back as it came.
///
/// Scenario: in each sample entry, each value of a set that may grow, in the entry and in its payload, is in turn replaced by `newer`, which no program knows, and by the number 5; then the entry is read and written again.
///
/// Expected behavior:
/// - the schema, or the definition of its kind for a value in a payload, admits each `newer`, and the type reads each and writes it back as it came;
/// - the schema, or that definition, and the type each refuse each 5, which is no text;
/// - the samples hold 93 such values: the 56 lines' `via`, and 37 in their payloads.
#[test]
fn a_reader_keeps_each_value_that_it_does_not_know() {
    let root = schema(EVENTS);
    let mut planted = 0;

    for line in written() {
        let kind = line["kind"].as_str().unwrap();
        let fields = open_fields(&root, &root)
            .into_iter()
            .map(|field| (false, field))
            .chain(
                open_fields(&root, &root["$defs"][kind])
                    .into_iter()
                    .map(|field| (true, field)),
            );
        for (in_payload, (field, list)) in fields {
            let plant = |value: Value| {
                let mut planted = line.clone();
                let holder = if in_payload {
                    &mut planted["payload"]
                } else {
                    &mut planted
                };
                holder.get(&field)?;
                holder[&field] = if list { json!([value]) } else { value };
                Some(planted)
            };
            let (Some(newer), Some(malformed)) = (plant(json!("newer")), plant(json!(5))) else {
                continue;
            };
            let read: Entry = serde_json::from_value(newer.clone()).unwrap();
            let held = |line: &Value| {
                if in_payload {
                    admits(&definition(&root, kind), &line["payload"])
                } else {
                    admits(&root, line)
                }
            };

            assert!(held(&newer), "{newer}");
            assert_eq!(serde_json::to_value(&read).unwrap(), newer);
            assert!(!held(&malformed), "{malformed}");
            assert!(serde_json::from_value::<Entry>(malformed).is_err());
            planted += 1;
        }
    }
    assert_eq!(planted, 93);
}

/// A link's target is a card, by its id, or a thing outside the board, by its address; a reader keeps a target of another form, and refuses a malformed one.
///
/// Scenario: the two sample links are written; then the first is given a target of a form that no program knows, a card whose `locator` is no id, and a form that is no text, and each is read.
///
/// Expected behavior:
/// - the two targets are written with their forms, and the definition named for each form admits its `locator`;
/// - the target of a newer form is admitted, read, and written back as it came;
/// - the definition `Target.card` and the type each refuse the card that is no id, and the schema and the type each refuse the form that is no text.
#[test]
fn a_link_points_at_a_card_or_an_address_and_a_newer_form_is_kept() {
    let root = schema(EVENTS);
    let links: Vec<Value> = written()
        .into_iter()
        .filter(|line| line["kind"] == "link.added")
        .collect();
    let targeted = |target: Value| {
        let mut line = links[0].clone();
        line["payload"]["target"] = target;
        line
    };
    let newer = targeted(json!({"form": "pull", "locator": {"number": 7}}));
    let not_an_id = targeted(json!({"form": "card", "locator": "card twelve"}));
    let no_text = targeted(json!({"form": 5, "locator": "x"}));

    assert_eq!(
        links
            .iter()
            .map(|line| line["payload"]["target"].clone())
            .collect::<Vec<_>>(),
        [
            json!({"form": "card", "locator": "00000000-0000-0000-0000-00000000000a"}),
            json!({"form": "address", "locator": "https://example.com/threads/1"}),
        ]
    );
    for line in &links {
        let target = &line["payload"]["target"];
        let form = target["form"].as_str().unwrap();
        assert!(admits(
            &definition(&root, &format!("Target.{form}")),
            &target["locator"]
        ));
    }
    let read: Entry = serde_json::from_value(newer.clone()).unwrap();
    assert!(admits(&definition(&root, "link.added"), &newer["payload"]));
    assert_eq!(serde_json::to_value(&read).unwrap(), newer);
    assert!(!admits(
        &definition(&root, "Target.card"),
        &json!("card twelve")
    ));
    assert!(serde_json::from_value::<Entry>(not_an_id).is_err());
    assert!(!admits(
        &definition(&root, "link.added"),
        &no_text["payload"]
    ));
    assert!(serde_json::from_value::<Entry>(no_text).is_err());
}

/// The program lists each kind that it writes as the schema knows them, with the `v` that it stores, and no entry publishes a `v`.
///
/// Scenario: the program's list of kinds is compared with the schema's known kinds; then each sample event is asked its kind and its `v`, and is written; then the schema's fields and each sample entry are looked at for a `v`.
///
/// Expected behavior:
/// - the list names the schema's kinds, in its order, each with `v` 1;
/// - each sample event's kind is the one that it is written with, and its `v` is its kind's in the list;
/// - the schema has no field `v`, and no entry is written with one.
#[test]
fn each_kind_is_listed_with_its_v_which_no_entry_publishes() {
    let root = schema(EVENTS);
    let known: Vec<&str> = root["properties"]["kind"]["x-known-values"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let listed: Vec<&str> = Event::KINDS.iter().map(|(kind, _)| *kind).collect();

    assert_eq!(listed, known);
    assert!(Event::KINDS.iter().all(|(_, v)| *v == NonZeroU16::MIN));
    for event in Event::samples() {
        let written = serde_json::to_value(&event).unwrap();
        let listed = Event::KINDS.iter().find(|(kind, _)| *kind == event.kind());
        assert_eq!(event.kind(), written["kind"], "{written}");
        assert_eq!(listed.map(|(_, v)| *v), Some(event.v()), "{written}");
    }
    assert_eq!(root["properties"].get("v"), None);
    assert!(written().iter().all(|entry| entry.get("v").is_none()));
}

/// A line's number is made from 1 to 2^53 − 1, a size up to 2^53 − 1, and an instant passes to and from jiff's.
///
/// Scenario: a line's number is made from 0, from 3, and at 2^53 − 1 and past it; a size at 2^53 − 1 and past it; an instant is made from jiff's instant and turned back.
///
/// Expected behavior:
/// - 0 makes none, and 3 makes the number 3, which is written `3`;
/// - 2^53 − 1 makes a number and a size, and 2^53 makes neither;
/// - the instant comes back as it went, and is written `2026-12-19T08:00:00Z`.
#[test]
fn a_seq_and_a_size_are_made_within_their_bounds_and_a_time_passes_to_and_from_jiff() {
    let at = Timestamp::constant(1_797_667_200, 0);
    let seq = Seq::new(3).unwrap();
    let time = Time::from(at);

    assert_eq!(Seq::new(0), None);
    assert_eq!(seq.get(), NonZeroU64::new(3).unwrap());
    assert_eq!(serde_json::to_value(seq).unwrap(), json!(3));
    assert_eq!(
        Seq::new(GREATEST_EXACT).map(Seq::get),
        NonZeroU64::new(GREATEST_EXACT)
    );
    assert_eq!(Seq::new(GREATEST_EXACT + 1), None);
    assert_eq!(
        Bytes::new(GREATEST_EXACT).map(Bytes::get),
        Some(GREATEST_EXACT)
    );
    assert_eq!(Bytes::new(GREATEST_EXACT + 1), None);
    assert_eq!(Timestamp::from(time), at);
    assert_eq!(
        serde_json::to_value(time).unwrap(),
        json!("2026-12-19T08:00:00Z")
    );
}

/// A wait is measured between two instants in whole seconds, either way round.
///
/// Scenario: a card is closed at one instant; the wait is measured from it to a day and half a second later, and from that later instant back to it.
///
/// Expected behavior:
/// - forward, the wait is 86 400 seconds, the half second dropped;
/// - backward, it is −86 400.
#[test]
fn a_wait_is_measured_in_whole_seconds_either_way_round() {
    let closed = Time::from(Timestamp::constant(1_797_667_200, 0));
    let later = Time::from(Timestamp::constant(1_797_753_600, 500_000_000));

    assert_eq!(later.seconds_since(closed), 86_400);
    assert_eq!(closed.seconds_since(later), -86_400);
}

/// Each code of the platform's moves is named as an entry writes it.
///
/// Scenario: each code that the contract of events knows is read, asked its name, and written.
///
/// Expected behavior:
/// - each code's name is the text that it was read from, and that it is written as;
/// - the contract knows sixteen codes.
#[test]
fn each_code_of_the_platforms_moves_is_named_as_an_entry_writes_it() {
    let contract = schema(EVENTS);
    let known: Vec<&str> = contract["$defs"]["Why"]["examples"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();

    for written in &known {
        let why: Why = serde_json::from_value(json!(written)).unwrap();

        assert_eq!(why.name(), *written);
        assert_eq!(serde_json::to_value(why).unwrap(), json!(written));
    }
    assert_eq!(known.len(), 16);
}
