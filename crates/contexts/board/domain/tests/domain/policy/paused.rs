// SPDX-License-Identifier: Apache-2.0
//! Law 18's clause on the tag `paused`: a policy declares it, with a hold of turns, and no kind of session sets it; and the default policy that the program carries has no problem of the board's.

use firstorder_board_domain::policy::problems;
use wire::Sample;
use wire::access::Kind;
use wire::policy::{
    Hold, Location, PAUSED, Policy, Problem, Setter, Stops, Tag, default_policy,
};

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
    let pointer = [["tag", "paused"].as_slice(), steps].concat();
    Problem::new("tags.toml", Location::value(&pointer), message)
}

/// What the board says of a policy that declares no tag `paused`.
const UNDECLARED: &str = "`tags.toml` declares no tag `paused`, and every policy declares it, so that a person can stop a card's turns: add `[tag.paused]`, with its `means` and `hold = { what = \"turns\" }`.";

/// What the board says of a tag `paused` that a kind of session sets.
const SET_BY_A_KIND: &str = "A kind of session may set the tag `paused`, and no agent lifts it: take each `kind:` out of `set_by` under `[tag.paused]` in `tags.toml`.";

/// What the board says of a tag `paused` whose hold is of writes or of landing, or none.
const NOT_TURNS: &str = "The tag `paused` does not hold turns, and it is what stops a card's turns: write `hold = { what = \"turns\" }` under `[tag.paused]` in `tags.toml`.";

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
/// Scenario: the default policy loses `paused`; then, beside that, its one board is listed twice, and the sample's `channel:night`, which leads to ada@example.com, is declared, though the default names no person.
///
/// Expected behavior:
/// - the first is one problem, at `/tag/paused` of `tags.toml`, which names the file and the lines that mend it;
/// - the second is the second board's id and prefix, then `channel:night`'s lead, then `paused`, in that order.
#[test]
fn a_policy_that_declares_no_paused_is_a_problem_at_the_tag() {
    let mut alone = carried();
    alone.tags.tag.remove(&tag(PAUSED));
    let mut beside = alone.clone();
    let board = beside.boards.board[0].clone();
    beside.boards.board.push(board);
    let night = Policy::samples().remove(0).tags.tag[&tag("channel:night")].clone();
    beside.tags.tag.insert(tag("channel:night"), night);
    let lead = Problem::new(
        "tags.toml",
        Location::value(&["tag", "channel:night", "route", "lead"]),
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
