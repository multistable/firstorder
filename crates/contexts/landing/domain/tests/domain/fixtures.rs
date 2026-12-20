// SPDX-License-Identifier: Apache-2.0
//! What the tests build their cases from: a pull as read and a repository's entry, each written in landing's words and changed key by key, and the names and accounts that they hold.

use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wire::landing::{Account, OpenPull, PullRead, PullRef, StatusName};
use wire::policy::Repository;

/// The program's own login.
pub(crate) const PROGRAM: &str = "firstorder";

/// Returns `value` read as a `T`, as the forge's reader writes it.
pub(crate) fn read<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap()
}

/// Returns `base` with each key of `changes` set to its value.
fn changed(mut base: Value, changes: &Value) -> Value {
    for (key, value) in changes.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

/// Returns pull 1 of `multistable/firstorder`, open, which the program opened on the main branch, in step with it, with no status, thread or review, changed by `changes`.
pub(crate) fn open(changes: &Value) -> OpenPull {
    read(changed(
        json!({
            "pull": {"repository": "multistable/firstorder", "number": 1},
            "author": {"bot": PROGRAM},
            "draft": false,
            "fork": false,
            "base": "main",
            "main": "main",
            "behind": 0,
            "conflict": false,
            "statuses": [],
            "threads": [],
            "reviews": [],
        }),
        changes,
    ))
}

/// Returns the entry of `multistable/firstorder`, which requires `ci-ok` and merges directly, changed by `changes`.
pub(crate) fn repository(changes: &Value) -> Repository {
    read(changed(
        json!({"name": "multistable/firstorder", "required": ["ci-ok"], "merge": "direct"}),
        changes,
    ))
}

/// Returns the read of pull `number` of `repository` in `state`, an open one as [`open`] changes it.
pub(crate) fn pull(repository: &str, number: u32, state: &str, changes: &Value) -> PullRead {
    let pull = json!({"pull": {"repository": repository, "number": number}, "state": state});
    match state {
        "open" => {
            let whole = serde_json::to_value(open(changes)).unwrap();
            read(changed(whole, &pull))
        }
        _ => read(pull),
    }
}

/// Returns pull `number` of `repository`.
pub(crate) fn number(repository: &str, number: u32) -> PullRef {
    read(json!({"repository": repository, "number": number}))
}

/// Returns the named status `name`.
pub(crate) fn status(name: &str) -> StatusName {
    name.parse().unwrap()
}

/// Returns the person `login`.
pub(crate) fn person(login: &str) -> Account {
    read(json!({"person": login}))
}

/// Returns the bot `login`.
pub(crate) fn bot(login: &str) -> Account {
    read(json!({"bot": login}))
}
