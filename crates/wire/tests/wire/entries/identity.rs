// SPDX-License-Identifier: Apache-2.0
//! The two lines of a member's binding to an identity, `identity.linked` and `identity.unlinked`, against `contracts/events.json`: what each says, and that the kind alone tells one from the other.

use std::collections::BTreeSet;

use firstorder_wire::Sample;
use firstorder_wire::access::{IdentityLinked, IdentityUnlinked};
use firstorder_wire::log::Event;
use serde_json::{Value, json};

use crate::contracts::{EVENTS, admits, definition, schema};

/// The kinds of the two lines, a member bound and a member unbound.
const KINDS: [&str; 2] = ["identity.linked", "identity.unlinked"];

/// Returns what each of the two lines says of the member numbered 4, whom an invented issuer knows.
fn said() -> Value {
    json!({
        "member": "00000000-0000-0000-0000-000000000004",
        "issuer": "https://issuer.example",
    })
}

/// Each line of a binding (of a member) says the member and the issuer that they were bound at, and nothing else: never the subject, by which that issuer knows the person.
///
/// Scenario: the sample of `identity.linked` and that of `identity.unlinked` are written as JSON, held to the committed definition named for the kind, and read again; and the fields that each definition states, and those that it requires, are read.
///
/// Expected behavior:
/// - each is written as the member, by their actor's id, and the issuer, by its name, and holds no other field;
/// - each definition states those two fields and no other, and requires both;
/// - each definition admits what is written, which reads back as its sample.
#[test]
fn a_bindings_two_lines_say_the_member_and_the_issuer_and_nothing_else() {
    let root = schema(EVENTS);
    let linked = IdentityLinked::samples();
    let unlinked = IdentityUnlinked::samples();
    let written = [
        serde_json::to_value(&linked).unwrap(),
        serde_json::to_value(&unlinked).unwrap(),
    ];

    assert_eq!(written, [json!([said()]), json!([said()])]);
    for kind in KINDS {
        let stated: BTreeSet<&str> = root["$defs"][kind]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        let required: BTreeSet<&str> = root["$defs"][kind]["required"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(stated, BTreeSet::from(["issuer", "member"]), "{kind}");
        assert_eq!(required, stated, "{kind}");
        assert!(admits(&definition(&root, kind), &said()), "{kind}");
    }
    let [bound, unbound] = written;
    assert_eq!(
        serde_json::from_value::<Vec<IdentityLinked>>(bound).unwrap(),
        linked
    );
    assert_eq!(
        serde_json::from_value::<Vec<IdentityUnlinked>>(unbound).unwrap(),
        unlinked
    );
}

/// A line that says a member was bound is never read as one that says they were unbound, nor the other way round, though the two payloads are of one shape: the kind alone tells them apart.
///
/// Scenario: one payload, of the member numbered 4 and an issuer, is read under the kind `identity.linked`, and then under `identity.unlinked`; and what was read is written again.
///
/// Expected behavior:
/// - under the first, it is the event of a member who was bound, and under the second, of one who was unbound, each with that member and that issuer, as the sample of its kind has them;
/// - each is written back under the kind that it was read under, which is the kind that it answers.
#[test]
fn a_binding_and_an_unbinding_are_told_apart_by_the_kind_alone() {
    let lines = KINDS.map(|kind| json!({ "kind": kind, "payload": said() }));

    let read = lines
        .clone()
        .map(|line| serde_json::from_value::<Event>(line).unwrap());

    assert_eq!(
        read,
        [
            Event::IdentityLinked(IdentityLinked::samples().remove(0)),
            Event::IdentityUnlinked(IdentityUnlinked::samples().remove(0)),
        ]
    );
    let again = read
        .each_ref()
        .map(|event| serde_json::to_value(event).unwrap());
    assert_eq!(again, lines);
    assert_eq!(read.each_ref().map(Event::kind), KINDS);
}
