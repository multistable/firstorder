// SPDX-License-Identifier: Apache-2.0
//! The line of an installation that a consent bound, `installation.bound`, against `contracts/events.json`: what it says, and that it says no more.

use std::collections::BTreeSet;

use firstorder_wire::Sample;
use firstorder_wire::access::InstallationBound;
use serde_json::{Value, json};

use crate::contracts::{EVENTS, admits, definition, schema};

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
