// SPDX-License-Identifier: Apache-2.0
//! The one tag that every policy declares, so that a card's turns can be stopped, [`PAUSED`], and what the board refuses in a policy that lacks it or weakens it, as law 18 states it.

use wire::policy::{Hold, PAUSED, Policy, PolicyFile, Setter, Stops, Tag};
use wire::{Location, Problem};

/// What is said of a policy that does not declare the tag.
const UNDECLARED: &str = "`tags.toml` declares no tag `paused`, and every policy declares it, so that a person can stop a card's turns: add `[tag.paused]`, with its `means` and `hold = { what = \"turns\" }`.";

/// What is said of a `set_by` that names a kind of session.
const SET_BY_A_KIND: &str = "A kind of session may set the tag `paused`, and no turn pauses a card or resumes one: take each `kind:` out of `set_by` under `[tag.paused]` in `tags.toml`.";

/// What is said of a hold of writes or of landing, or none.
const NOT_TURNS: &str = "The tag `paused` does not hold turns, and it is what stops a card's turns: write `hold = { what = \"turns\" }` under `[tag.paused]` in `tags.toml`.";

/// Why the tag declares no group and no effect that takes one value: such a key can clash with another tag on a card.
const CLASHES: &str = "it declares no group and no route, type, acceptance or runner, so that a person can put it on every card";

/// Why the tag declares no scope and no requirement: they clash with no tag, and the tag is its hold alone.
const ONLY_ITS_HOLD: &str =
    "it declares no scope and no requirement, since a pause is its hold and nothing else";

/// Returns the problems of the tag [`PAUSED`]: one at the tag where the policy does not declare it; else, in the order of the keys in `tags.toml`, one at each of its `group`, `route`, `type`, `accept`, `runner`, `scope` and `require` that it declares, one at its `set_by` where that names a kind of session, however many, and one at its `hold` where it has none, or one of writes or of landing. Its `means`, and the actors of its `set_by`, are no problem, and neither is any other tag.
pub(super) fn problems(policy: &Policy) -> Vec<Problem> {
    let mut tags = policy.tags.tag.iter();
    let Some((_, tag)) = tags.find(|(id, _)| id.as_str() == PAUSED) else {
        return vec![problem(None, UNDECLARED)];
    };
    let Tag {
        means: _,
        group,
        set_by,
        route,
        card_type,
        accept,
        hold,
        runner,
        scope,
        require,
    } = tag;
    let set_by_a_kind = set_by.iter().any(|setter| match setter {
        Setter::Kind(_) => true,
        Setter::Actor(_) => false,
    });
    let holds_turns = match hold {
        Some(Hold { what: Stops::Turns }) => true,
        Some(Hold {
            what: Stops::Writes | Stops::Landing,
        })
        | None => false,
    };
    [
        group.is_some().then(|| beside("group", CLASHES)),
        set_by_a_kind.then(|| problem(Some("set_by"), SET_BY_A_KIND)),
        route.is_some().then(|| beside("route", CLASHES)),
        card_type.is_some().then(|| beside("type", CLASHES)),
        accept.is_some().then(|| beside("accept", CLASHES)),
        (!holds_turns).then(|| problem(Some("hold"), NOT_TURNS)),
        runner.is_some().then(|| beside("runner", CLASHES)),
        scope.is_some().then(|| beside("scope", ONLY_ITS_HOLD)),
        (!require.is_empty()).then(|| beside("require", ONLY_ITS_HOLD)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Returns the problem of the tag at `key` below it, or at the tag itself where that is none, saying `message`.
fn problem(key: Option<&str>, message: &str) -> Problem {
    let steps: Vec<&str> = ["tag", PAUSED].into_iter().chain(key).collect();
    Problem::new(PolicyFile::Tags.name(), Location::value(&steps), message)
}

/// Returns the problem of a tag that declares the key `key`, its group or an effect but its hold, for the reason `why`.
fn beside(key: &str, why: &str) -> Problem {
    problem(
        Some(key),
        &format!(
            "The tag `{PAUSED}` declares `{key}`, and {why}: take `{key}` out of `[tag.{PAUSED}]` in `tags.toml`."
        ),
    )
}
