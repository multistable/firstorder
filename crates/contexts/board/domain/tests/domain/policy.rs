// SPDX-License-Identifier: Apache-2.0
//! Law 18: the board's judgements of a policy, starting with a policy that names each board once.

use firstorder_board_domain::policy::problems;
use serde_json::json;
use wire::Sample;
use wire::policy::{Board, Location, Policy, Problem};

/// Returns the sample policy, whose boards are the sample board under each of `named`, an id and a prefix, in their order.
fn named(boards: &[(&str, &str)]) -> Policy {
    let mut policy = Policy::samples().remove(0);
    let sample = policy.boards.board.remove(0);
    policy.boards.board = boards
        .iter()
        .map(|(board, prefix)| Board {
            id: board.parse().unwrap(),
            prefix: serde_json::from_value(json!(prefix)).unwrap(),
            ..sample.clone()
        })
        .collect();
    policy
}

/// Returns the problem of the board at `index` whose `key` an earlier board has, under the name `name`.
fn twice(index: usize, key: &str, name: &str, because: &str) -> Problem {
    Problem::new(
        "board.toml",
        Location::value(&["board", &index.to_string(), key]),
        &format!("Two boards have the {key} `{name}`, and {because}."),
    )
}

/// Why two boards may not share an id.
const BY_ID: &str = "a card names its board by its id";

/// Why two boards may not share a prefix.
const BY_PREFIX: &str = "a card's key opens with its board's prefix";

/// A board whose id or prefix an earlier board has is a problem at its later entry, one for each key that repeats.
///
/// Scenario: a policy lists `main` with `FO`, `ops` with `OPS`, `main` with `FO` again, and `main` with `WEB`.
///
/// Expected behavior:
/// - the third board is a problem of its id and of its prefix, each by the pointer of its own entry;
/// - the fourth is a problem of its id, which two earlier boards have, once;
/// - each message names the key, the name and why two boards may not share it.
#[test]
fn a_board_named_twice_is_a_problem_at_its_later_entry() {
    let policy = named(&[
        ("main", "FO"),
        ("ops", "OPS"),
        ("main", "FO"),
        ("main", "WEB"),
    ]);

    let found = problems(&policy);

    assert_eq!(
        found,
        [
            twice(2, "id", "main", BY_ID),
            twice(2, "prefix", "FO", BY_PREFIX),
            twice(3, "id", "main", BY_ID),
        ]
    );
}

/// The problems come in the order of their entries, and of the keys within one entry, never of the keys first.
///
/// Scenario: the second board repeats the first's prefix, and the third repeats its id.
///
/// Expected behavior:
/// - the second board's prefix comes before the third board's id.
#[test]
fn the_problems_come_in_the_order_of_their_entries() {
    let policy = named(&[("main", "FO"), ("ops", "FO"), ("main", "WEB")]);

    let found = problems(&policy);

    assert_eq!(
        found,
        [
            twice(1, "prefix", "FO", BY_PREFIX),
            twice(2, "id", "main", BY_ID),
        ]
    );
}

/// A policy that names each board once has no problem of the board's.
///
/// Scenario: a policy lists `main` with `FO` and `ops` with `OPS`, and the sample policy lists one board.
///
/// Expected behavior:
/// - neither has a problem.
#[test]
fn a_policy_whose_boards_are_named_once_has_no_problem() {
    let two = named(&[("main", "FO"), ("ops", "OPS")]);

    let found = [problems(&two), problems(&Policy::samples().remove(0))];

    assert_eq!(found, [Vec::new(), Vec::new()]);
}
