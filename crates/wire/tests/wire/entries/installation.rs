// SPDX-License-Identifier: Apache-2.0
//! The line of an installation that a consent bound, `installation.bound`, against `contracts/events.json`, and the body of the arrival that tells of a consent, against `contracts/consent-arrival.json`: what each says, and that neither says more.

use std::collections::BTreeSet;

use firstorder_wire::Sample;
use firstorder_wire::access::{ConsentArrival, InstallationBound};
use serde_json::{Value, json};

use crate::contracts::{CONSENT_ARRIVAL, EVENTS, admits, definition, schema};

/// Returns the names of the fields that `shape` states, and of those that it requires.
fn fields(shape: &Value) -> [BTreeSet<&str>; 2] {
    let stated = shape["properties"].as_object().unwrap().keys();
    let required = shape["required"].as_array().unwrap().iter();
    [
        stated.map(String::as_str).collect(),
        required.filter_map(Value::as_str).collect(),
    ]
}

/// The line of an installation that was bound says who bound it and the installation's number, and nothing else: neither the account's name nor its number, by which the service knows a person or their organisation, nor anything of the consent.
///
/// Scenario: the sample of `installation.bound` is written as JSON, held to the committed definition named for the kind, and read again; and the fields that the definition states, and those that it requires, are read.
///
/// Expected behavior:
/// - it is written as the member, by their actor's id, and the installation, by its number as a text;
/// - the definition states those two fields and no other, and requires both;
/// - the definition admits what is written, which reads back as the sample.
#[test]
fn an_installations_line_says_the_member_and_its_number_and_nothing_else() {
    let root = schema(EVENTS);
    let said = json!({
        "member": "00000000-0000-0000-0000-000000000004",
        "installation": "42",
    });
    let both = BTreeSet::from(["installation", "member"]);

    let written = serde_json::to_value(InstallationBound::samples()).unwrap();

    assert_eq!(written, json!([said]));
    assert_eq!(
        fields(&root["$defs"]["installation.bound"]),
        [both.clone(), both]
    );
    assert!(admits(&definition(&root, "installation.bound"), &said));
    assert_eq!(
        serde_json::from_value::<Vec<InstallationBound>>(written).unwrap(),
        InstallationBound::samples()
    );
}

/// The arrival that tells of a consent names it, and holds nothing else of it, so that an arrival that is never taken keeps no code: one that names none is no such arrival, and one that a newer program gave another field is.
///
/// Scenario: the sample is written, held to the contract and read again; the fields that the contract states, and those that it requires, are read; then a body that names no consent, one whose consent is no id, and one with a field that no program here knows are held to the contract and read.
///
/// Expected behavior:
/// - the sample is written as the consent's id alone, which is the one field of the contract, and required;
/// - the contract admits it, and it reads back as it was;
/// - the first two bodies are refused by the type, and the first by the contract too; the last is taken by both.
#[test]
fn a_consents_arrival_names_it_and_holds_nothing_else() {
    let root = schema(CONSENT_ARRIVAL);
    let id = "00000000-0000-0000-0000-000000000001";
    let one = BTreeSet::from(["consent"]);
    let read = |body: &Value| serde_json::from_value::<ConsentArrival>(body.clone()).ok();
    let sample = ConsentArrival::samples().remove(0);

    let written = serde_json::to_value(sample).unwrap();

    assert_eq!(written, json!({"consent": id}));
    assert_eq!(fields(&root), [one.clone(), one]);
    assert!(admits(&root, &written));
    assert_eq!(read(&written), Some(sample));
    assert!(!admits(&root, &json!({})));
    for refused in [json!({}), json!({"consent": "made-up-code"})] {
        assert_eq!(read(&refused), None, "{refused}");
    }
    let newer = json!({"consent": id, "later": {"a": 1}});
    assert!(admits(&root, &newer));
    assert_eq!(read(&newer), Some(sample));
}
