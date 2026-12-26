// SPDX-License-Identifier: Apache-2.0
//! Law 18's clause on the tag `quarantined`: a policy declares it beside `paused`, with a hold of turns, no one is named to set it, and it declares no group and no effect but its hold; and each of the two tags is judged as itself.

use firstorder_board_domain::policy::problems;
use wire::access::Kind;
use wire::policy::{Hold, PAUSED, Policy, QUARANTINED, Setter, Stops, Tag};
use wire::{Problem, Sample};

use super::paused::{UNDECLARED as NO_PAUSED, carried, of_paused, problem_of};
use super::tag;

/// Returns the default policy's tag `quarantined`, to be changed.
fn quarantined(policy: &mut Policy) -> &mut Tag {
    policy.tags.tag.get_mut(&tag(QUARANTINED)).unwrap()
}

/// Returns the problem of the tag `quarantined` at `steps` below it, saying `message`.
fn of_quarantined(steps: &[&str], message: &str) -> Problem {
    problem_of("quarantined", steps, message)
}

/// What the board says of a policy that declares no tag `quarantined`.
const UNDECLARED: &str = "`tags.toml` declares no tag `quarantined`, and every policy declares it, so that an engineer can put aside a card whose work looks wrong: add `[tag.quarantined]`, with its `means` and `hold = { what = \"turns\" }`.";

/// What the board says of a tag `quarantined` that names who may set it.
const SET_BY: &str = "The tag `quarantined` names who may set it, and only an engineer adds it or removes it: take `set_by` out of `[tag.quarantined]` in `tags.toml`.";

/// What the board says of a tag `quarantined` whose hold is of writes or of landing, or none.
const NOT_TURNS: &str = "The tag `quarantined` does not hold turns, and it is what stops the turns of a card whose work looks wrong: write `hold = { what = \"turns\" }` under `[tag.quarantined]` in `tags.toml`.";

/// Why the board says that the tag `quarantined` declares no group and no route, type, acceptance or runner.
const CLASHES: &str = "it declares no group and no route, type, acceptance or runner, so that an engineer can put it on every card";

/// Why the board says that the tag `quarantined` declares no scope and no requirement.
const ONLY_ITS_HOLD: &str =
    "it declares no scope and no requirement, since a quarantine is its hold and nothing else";

/// Returns the problem of a tag `quarantined` that declares `key`, its group or an effect other than its hold, for the reason `why`.
fn beside_the_hold(key: &str, why: &str) -> Problem {
    of_quarantined(
        &[key],
        &format!(
            "The tag `quarantined` declares `{key}`, and {why}: take `{key}` out of `[tag.quarantined]` in `tags.toml`."
        ),
    )
}

/// A policy that declares no tag `quarantined` is a problem at that tag, after those of `paused`, whatever other tag holds turns.
///
/// Scenario: the default policy loses `quarantined`, and keeps `paused`; then it loses both.
///
/// Expected behavior:
/// - the first is one problem, at `/tag/quarantined` of `tags.toml`, which names the file and the lines that mend it;
/// - the second is a problem at `/tag/paused`, as that tag's own, and then the one at `/tag/quarantined`.
#[test]
fn a_policy_that_declares_no_quarantined_is_a_problem_at_the_tag() {
    let mut alone = carried();
    alone.tags.tag.remove(&tag(QUARANTINED));
    let mut neither = alone.clone();
    neither.tags.tag.remove(&tag(PAUSED));

    let found = [problems(&alone), problems(&neither)];

    assert_eq!(
        found,
        [
            vec![of_quarantined(&[], UNDECLARED)],
            vec![of_paused(&[], NO_PAUSED), of_quarantined(&[], UNDECLARED)],
        ]
    );
}

/// A tag `quarantined` with a hold of writes or of landing, or none, is a problem at its hold.
///
/// Scenario: the default policy's `quarantined` is given no hold, then a hold of writes, then a hold of landing.
///
/// Expected behavior:
/// - each is one problem, at `/tag/quarantined/hold` of `tags.toml`, which names the file and the line that mends it.
#[test]
fn a_quarantined_with_a_hold_of_writes_or_of_landing_or_none_is_a_problem_at_its_hold() {
    let found = [None, Some(Stops::Writes), Some(Stops::Landing)].map(|what| {
        let mut policy = carried();
        quarantined(&mut policy).hold = what.map(|what| Hold { what });
        problems(&policy)
    });

    let at_hold = || vec![of_quarantined(&["hold"], NOT_TURNS)];
    assert_eq!(found, [at_hold(), at_hold(), at_hold()]);
}

/// A tag `quarantined` that names who may set it, a kind of session or an actor, is one problem at its `set_by`, however many it names.
///
/// Scenario: the default policy's `quarantined` is set by `kind:build`; then by the actor `night`, who may set `paused`; then by both.
///
/// Expected behavior:
/// - each is one problem, at `/tag/quarantined/set_by` of `tags.toml`, which names the file and the line that mends it.
#[test]
fn a_quarantined_that_names_who_sets_it_is_a_problem_at_its_set_by() {
    let build = || Setter::Kind(Kind::Build);
    let night = || Setter::Actor("night".parse().unwrap());

    let found = [vec![build()], vec![night()], vec![build(), night()]].map(|by| {
        let mut policy = carried();
        quarantined(&mut policy).set_by = by;
        problems(&policy)
    });

    let at_set_by = || vec![of_quarantined(&["set_by"], SET_BY)];
    assert_eq!(found, [at_set_by(), at_set_by(), at_set_by()]);
}

/// A tag `quarantined` that declares a group, or an effect but its hold, is a problem at the pointer of each such key, in the order of the keys in `tags.toml`; its meaning is none, and a `paused` that holds is none beside it.
///
/// Scenario: the default policy, given the sample's people, has its `quarantined` become a copy of the sample's `channel:night`, which declares every key, with a hold of writes.
///
/// Expected behavior:
/// - it is a problem at its `group`, its `set_by`, its `route`, `type` and `accept`, its `hold`, and its `runner`, `scope` and `require`, in that order, each naming `quarantined`, the key and why: of a group, a route, a type, an acceptance and a runner, so that an engineer can put the tag on every card; of a scope and a requirement, since a quarantine is its hold and nothing else;
/// - none is at its `means`, and none is of `paused`.
#[test]
fn a_quarantined_that_declares_a_group_or_an_effect_but_its_hold_is_a_problem_at_each_key() {
    let sample = Policy::samples().remove(0);
    let mut policy = carried();
    policy.people = sample.people.clone();
    *quarantined(&mut policy) = sample.tags.tag[&tag("channel:night")].clone();

    let found = problems(&policy);

    assert_eq!(
        found,
        [
            beside_the_hold("group", CLASHES),
            of_quarantined(&["set_by"], SET_BY),
            beside_the_hold("route", CLASHES),
            beside_the_hold("type", CLASHES),
            beside_the_hold("accept", CLASHES),
            of_quarantined(&["hold"], NOT_TURNS),
            beside_the_hold("runner", CLASHES),
            beside_the_hold("scope", ONLY_ITS_HOLD),
            beside_the_hold("require", ONLY_ITS_HOLD),
        ]
    );
}
