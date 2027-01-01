// SPDX-License-Identifier: Apache-2.0
//! Law 18's clause on the tag `paused`: a policy declares it, with a hold of turns, no kind of session sets it, and it declares no group and no effect but its hold; no other tag is asked any of it; and the default policy that the program carries has no problem of the board's.

use firstorder_board_domain::policy::problems;
use wire::access::Kind;
use wire::policy::{Hold, PAUSED, Policy, Setter, Stops, Tag, default_policy};
use wire::{Location, Problem, Sample};

use super::{BY_ID, BY_PREFIX, tag, twice};

/// Returns the default policy, read from the files that the program carries.
fn carried() -> Policy {
    Policy::read(&default_policy()).unwrap()
}

/// Returns the default policy's tag `paused`, to be changed.
fn paused(policy: &mut Policy) -> &mut Tag {
    policy.tags.tag.get_mut(&tag(PAUSED)).unwrap()
}

/// Returns the problem of the tag `paused` at `steps` below it, saying `message`.
fn of_paused(steps: &[&str], message: &str) -> Problem {
    problem_of("paused", steps, message)
}

/// Returns the problem of the tag `id` at `steps` below it, saying `message`.
pub(super) fn problem_of(id: &str, steps: &[&str], message: &str) -> Problem {
    let pointer = [["tag", id].as_slice(), steps].concat();
    Problem::new("tags.toml", Location::value(&pointer), message)
}

/// What the board says of a policy that declares no tag `paused`.
const UNDECLARED: &str = "`tags.toml` declares no tag `paused`, and every policy declares it, so that a person can stop a card's turns: add `[tag.paused]`, with its `means` and `hold = { what = \"turns\" }`.";

/// What the board says of a tag `paused` that a kind of session sets.
const SET_BY_A_KIND: &str = "A kind of session may set the tag `paused`, and no turn pauses a card or resumes one: take each `kind:` out of `set_by` under `[tag.paused]` in `tags.toml`.";

/// What the board says of a tag `paused` whose hold is of writes or of landing, or none.
const NOT_TURNS: &str = "The tag `paused` does not hold turns, and it is what stops a card's turns: write `hold = { what = \"turns\" }` under `[tag.paused]` in `tags.toml`.";

/// Why the board says that the tag `paused` declares no group and no route, type, acceptance or runner.
const CLASHES: &str = "it declares no group and no route, type, acceptance or runner, so that a person can put it on every card";

/// Why the board says that the tag `paused` declares no scope and no requirement.
const ONLY_ITS_HOLD: &str =
    "it declares no scope and no requirement, since a pause is its hold and nothing else";

/// Returns what the board says of a tag `paused` that declares `key`, its group or an effect other than its hold, for the reason `why`.
fn beside_the_hold(key: &str, why: &str) -> String {
    format!(
        "The tag `paused` declares `{key}`, and {why}: take `{key}` out of `[tag.paused]` in `tags.toml`."
    )
}

/// The default policy that the program carries has no problem of the board's.
///
/// Scenario: the board judges the default policy, read from its carried files.
///
/// Expected behavior:
/// - it has no problem.
#[test]
fn the_default_policy_has_no_problem_of_the_boards() {
    let found = problems(&carried());

    assert_eq!(found, []);
}

/// A policy that declares no tag `paused` is a problem at the tag, after the boards' problems and the leads'.
///
/// Scenario: the default policy loses `paused`; then, beside that, its one board is listed twice, and the sample's `channel-night`, which leads to ada@example.com, is declared, though the default names no person.
///
/// Expected behavior:
/// - the first is one problem, at `/tag/paused` of `tags.toml`, which names the file and the lines that mend it;
/// - the second is the second board's id and prefix, then `channel-night`'s lead, then `paused`, in that order.
#[test]
fn a_policy_that_declares_no_paused_is_a_problem_at_the_tag() {
    let mut alone = carried();
    alone.tags.tag.remove(&tag(PAUSED));
    let mut beside = alone.clone();
    let board = beside.boards.board[0].clone();
    beside.boards.board.push(board);
    let night = Policy::samples().remove(0).tags.tag[&tag("channel-night")].clone();
    beside.tags.tag.insert(tag("channel-night"), night);
    let lead = Problem::new(
        "tags.toml",
        Location::value(&["tag", "channel-night", "route", "lead"]),
        "No person of `people.toml` has the email `ada@example.com`, and a tag's lead is the person whom the cards that it brings go to.",
    );

    let found = [problems(&alone), problems(&beside)];

    assert_eq!(
        found,
        [
            vec![of_paused(&[], UNDECLARED)],
            vec![
                twice(1, "id", "main", BY_ID),
                twice(1, "prefix", "FO", BY_PREFIX),
                lead,
                of_paused(&[], UNDECLARED),
            ],
        ]
    );
}

/// A tag that a team declares of its own is asked nothing of what `paused` is, under the name `quarantined` as under any other, and it stands for no `paused`.
///
/// Scenario: the default policy, given the sample's people, declares a tag `quarantined` that is a copy of the sample's `channel-night`, which a kind of session and an actor set, and which has a group, a hold of writes and every other effect; then that tag holds turns, and the policy loses `paused`.
///
/// Expected behavior:
/// - the first has no problem;
/// - the second is one problem, at `/tag/paused`.
#[test]
fn a_tag_of_a_teams_own_is_asked_nothing_that_paused_is() {
    let sample = Policy::samples().remove(0);
    let mut own = carried();
    own.people = sample.people.clone();
    let mut night = sample.tags.tag[&tag("channel-night")].clone();
    own.tags.tag.insert(tag("quarantined"), night.clone());
    let mut alone = own.clone();
    night.hold = Some(Hold { what: Stops::Turns });
    alone.tags.tag.insert(tag("quarantined"), night);
    alone.tags.tag.remove(&tag(PAUSED));

    let found = [problems(&own), problems(&alone)];

    assert_eq!(found, [vec![], vec![of_paused(&[], UNDECLARED)]]);
}

/// A tag `paused` with a hold of writes or of landing, or none, is a problem at its hold.
///
/// Scenario: the default policy's `paused` is given no hold, then a hold of writes, then a hold of landing.
///
/// Expected behavior:
/// - each is one problem, at `/tag/paused/hold` of `tags.toml`, which names the file and the line that mends it.
#[test]
fn a_paused_with_a_hold_of_writes_or_of_landing_or_none_is_a_problem_at_its_hold() {
    let found = [None, Some(Stops::Writes), Some(Stops::Landing)].map(|what| {
        let mut policy = carried();
        paused(&mut policy).hold = what.map(|what| Hold { what });
        problems(&policy)
    });

    let at_hold = || vec![of_paused(&["hold"], NOT_TURNS)];
    assert_eq!(found, [at_hold(), at_hold(), at_hold()]);
}

/// A tag `paused` that a kind of session may set is one problem at its `set_by`, however many kinds of session it names, before a problem of its hold; an actor that sets it is none.
///
/// Scenario: the default policy's `paused` is set by `kind:build`; then by the actor `night`; then by `kind:investigate` and the actor `night`, with a hold of writes; then by `kind:build` and `kind:investigate`.
///
/// Expected behavior:
/// - the first is one problem, at `/tag/paused/set_by` of `tags.toml`, which names the file and the line that mends it;
/// - the second has no problem;
/// - the third is the problem at `set_by`, then the problem at `hold`;
/// - the fourth is one problem at `set_by`, and not one for each kind.
#[test]
fn a_paused_that_a_kind_of_session_sets_is_a_problem_at_its_set_by() {
    let night = || Setter::Actor("night".parse().unwrap());
    let set = |by: Vec<Setter>, hold: Stops| {
        let mut policy = carried();
        let tag = paused(&mut policy);
        tag.set_by = by;
        tag.hold = Some(Hold { what: hold });
        problems(&policy)
    };

    let found = [
        set(vec![Setter::Kind(Kind::Build)], Stops::Turns),
        set(vec![night()], Stops::Turns),
        set(
            vec![Setter::Kind(Kind::Investigate), night()],
            Stops::Writes,
        ),
        set(
            vec![Setter::Kind(Kind::Build), Setter::Kind(Kind::Investigate)],
            Stops::Turns,
        ),
    ];

    assert_eq!(
        found,
        [
            vec![of_paused(&["set_by"], SET_BY_A_KIND)],
            Vec::new(),
            vec![
                of_paused(&["set_by"], SET_BY_A_KIND),
                of_paused(&["hold"], NOT_TURNS),
            ],
            vec![of_paused(&["set_by"], SET_BY_A_KIND)],
        ]
    );
}

/// A gift of one key of the sample's `channel-night` to the tag `paused`.
type Gift = fn(&mut Tag, &Tag);

/// A tag `paused` that declares a group, or an effect but its hold, is a problem at the pointer of that key, one for each such key, in the order of the keys in `tags.toml`; its meaning is none.
///
/// Scenario: the default policy, given the sample's people, gives its `paused` one key of the sample's `channel-night` at a time: its `group`, `route`, `type`, `accept`, `runner`, `scope` and `require`; then `paused` becomes a copy of `channel-night` whole, with its meaning, a kind of session among its setters, and a hold of writes.
///
/// Expected behavior:
/// - each key alone is one problem, at `/tag/paused/<key>` of `tags.toml`, which names the key, says why, and says to take it out: of a group, a route, a type, an acceptance and a runner, so that a person can put the tag on every card; of a scope and a requirement, since a pause is its hold and nothing else;
/// - the copy is a problem at its `group`, its `set_by`, its `route`, `type` and `accept`, its `hold`, and its `runner`, `scope` and `require`, in that order, and none at its `means`.
#[test]
fn a_paused_that_declares_a_group_or_an_effect_but_its_hold_is_a_problem_at_each_key() {
    let sample = Policy::samples().remove(0);
    let night = sample.tags.tag[&tag("channel-night")].clone();
    let given = |gift: Gift| {
        let mut policy = carried();
        policy.people = sample.people.clone();
        gift(paused(&mut policy), &night);
        problems(&policy)
    };
    let gifts: [(&str, &str, Gift); 7] = [
        ("group", CLASHES, |tag, night| {
            tag.group = night.group.clone();
        }),
        ("route", CLASHES, |tag, night| {
            tag.route = night.route.clone();
        }),
        ("type", CLASHES, |tag, night| {
            tag.card_type = night.card_type.clone();
        }),
        ("accept", CLASHES, |tag, night| {
            tag.accept = night.accept.clone();
        }),
        ("runner", CLASHES, |tag, night| {
            tag.runner = night.runner.clone();
        }),
        ("scope", ONLY_ITS_HOLD, |tag, night| {
            tag.scope = night.scope.clone();
        }),
        ("require", ONLY_ITS_HOLD, |tag, night| {
            tag.require = night.require.clone();
        }),
    ];

    let found = (
        gifts.map(|(_, _, gift)| given(gift)),
        given(|tag, night| *tag = night.clone()),
    );

    let at = |key: &str, why: &str| of_paused(&[key], &beside_the_hold(key, why));
    assert_eq!(
        found,
        (
            gifts.map(|(key, why, _)| vec![at(key, why)]),
            vec![
                at("group", CLASHES),
                of_paused(&["set_by"], SET_BY_A_KIND),
                at("route", CLASHES),
                at("type", CLASHES),
                at("accept", CLASHES),
                of_paused(&["hold"], NOT_TURNS),
                at("runner", CLASHES),
                at("scope", ONLY_ITS_HOLD),
                at("require", ONLY_ITS_HOLD),
            ],
        )
    );
}
