// SPDX-License-Identifier: Apache-2.0
//! The policy as `policy check` reads it and answers it: read whole from its files' texts, refused problem by problem, and the answer of a policy that holds, against its contract.

#[cfg(test)]
mod contract;
#[cfg(test)]
mod reading;

use std::collections::BTreeMap;

use firstorder_wire::Refusal;
use firstorder_wire::policy::Policy;
use serde_json::{Value, json};

use crate::policy::{BOARDS, PEOPLE, TAGS};

/// Returns the three files of the sample policy, each text under its file's name, with each of `changed` in place of a file of that name, or beside them, and none of `left_out`.
pub(crate) fn files(changed: &[(&str, &str)], left_out: &[&str]) -> BTreeMap<String, String> {
    let mut files: BTreeMap<String, String> = [
        ("board.toml", BOARDS),
        ("people.toml", PEOPLE),
        ("tags.toml", TAGS),
    ]
    .into_iter()
    .chain(changed.iter().copied())
    .map(|(name, text)| (name.to_owned(), text.to_owned()))
    .collect();
    for name in left_out {
        files.remove(*name);
    }
    files
}

/// Returns the refusal written as JSON.
fn written(refusal: &Refusal) -> Value {
    serde_json::to_value(refusal).unwrap()
}

/// Returns the message of the policy's refusal, after asserting that its code is `bad_policy` and its class `invalid`, and the problems that its details hold.
pub(crate) fn refused(files: &BTreeMap<String, String>) -> (String, Value) {
    let refusal = written(&Policy::read(files).unwrap_err());
    assert_eq!(
        (&refusal["code"], &refusal["class"]),
        (&json!("bad_policy"), &json!("invalid"))
    );
    (
        refusal["message"].as_str().unwrap().to_owned(),
        refusal["details"]["problems"].clone(),
    )
}
