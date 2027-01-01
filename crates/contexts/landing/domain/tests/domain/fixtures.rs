// SPDX-License-Identifier: Apache-2.0
//! What the tests build their cases from: a pull as read and what a repository's entry says of it, each written in landing's words and changed key by key; the names and accounts that they hold; and the verdict on a change, at a time of its landing.

use std::collections::BTreeMap;

use firstorder_landing_domain::{Change, Pulls, SignOff, Verdict, verdict};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wire::Time;
use wire::landing::{Account, OpenPull, PullRead, PullRef, StatusName};
use wire::object::RepositorySpec;
use wire::policy::Repositories;

/// The program's own login.
pub(crate) const PROGRAM: &str = "firstorder";

/// The latest commit of each open pull that [`open`] makes.
pub(crate) const COMMIT: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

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

/// Returns pull 1 of `multistable/firstorder`, open at [`COMMIT`], which the program opened on the main branch, in step with it, with no status, thread or review, and whose files the forge listed whole, none of them, so that it touches nothing, changed by `changes`.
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
            "latest": COMMIT,
            "statuses": [],
            "threads": [],
            "reviews": [],
            "files": {"listed": [], "whole": true},
        }),
        changes,
    ))
}

/// Returns what the entry of `multistable/firstorder` says of it, which requires `ci-ok` and merges directly, changed by `changes`.
pub(crate) fn repository(changes: &Value) -> RepositorySpec {
    read(changed(
        json!({"name": "multistable/firstorder", "required": ["ci-ok"], "merge": "direct"}),
        changes,
    ))
}

/// Returns the read of pull `number` of `repository` in `state`: an open one as [`open`] changes it; a merged one with no status on its merge's commit, changed by `changes`; and a closed one.
pub(crate) fn pull(repository: &str, number: u32, state: &str, changes: &Value) -> PullRead {
    let pull = json!({"pull": {"repository": repository, "number": number}, "state": state});
    match state {
        "open" => {
            let whole = serde_json::to_value(open(changes)).unwrap();
            read(changed(whole, &pull))
        }
        "merged" => read(changed(changed(pull, &json!({"statuses": []})), changes)),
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

/// Seconds in an hour: how long the verdict's cases have waited, unless they say otherwise.
pub(crate) const HOUR: u32 = 60 * 60;

/// Returns the table of `repositories.toml` whose entries are `entries`, in their order.
pub(crate) fn table(entries: &Value) -> Repositories {
    read(json!({"repository": entries}))
}

/// What a verdict's case gives besides its pulls and its table: the requirements of the tags in effect, as `tags.toml` writes them; the names of the checks that hold up `merge`, as the board gives them; and how many seconds the change has waited since its landing began.
pub(crate) struct Given {
    /// The requirements, as a JSON list.
    pub(crate) require: Value,
    /// The checks' names.
    pub(crate) checks: &'static [&'static str],
    /// How long it has waited, in seconds.
    pub(crate) waited: u32,
}

/// No requirement and no check, an hour into the landing.
pub(crate) const PLAIN: Given = Given {
    require: Value::Array(Vec::new()),
    checks: &[],
    waited: HOUR,
};

/// Returns the verdict on the change whose pulls are `reads`, none unread, under `table`, where the program is [`PROGRAM`], with what `given` gives, its sign-off not given and nothing lifted.
pub(crate) fn judge(reads: &[PullRead], table: &Repositories, given: &Given) -> Verdict {
    let change = Change {
        pulls: Pulls::new(reads.to_vec(), Vec::new()).unwrap(),
        require: read(given.require.clone()),
        checks: given
            .checks
            .iter()
            .map(|name| name.parse().unwrap())
            .collect(),
        sign_off: SignOff::NotGiven,
        lifts: BTreeMap::new(),
    };
    let began: Time = read(json!("2026-12-20T09:00:00Z"));
    verdict(
        &change,
        table,
        &PROGRAM.parse().unwrap(),
        began,
        began.plus_seconds(given.waited),
    )
}
