// SPDX-License-Identifier: Apache-2.0
//! Law 18's clauses on the boards: a policy names each once, by its id and by its prefix, and a board is judged as it is in force, and never only as its entry is written.

use firstorder_board_domain::policy::problems;

use super::{BY_ID, BY_PREFIX, named, twice};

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

/// A prefix that an entry leaves out is its id's letters, and is judged as one that an entry gives.
///
/// Scenario: a policy lists `web-shop` and `webshop`, neither of which gives a prefix, and then `shop`, which gives `WEBSHOP`.
///
/// Expected behavior:
/// - the second and the third are each a problem at their prefix, `WEBSHOP`, which an earlier board has in force.
#[test]
fn a_prefix_that_is_left_out_is_judged_as_it_is_in_force() {
    let mut policy = named(&[
        ("web-shop", "WEB"),
        ("webshop", "SHOP"),
        ("shop", "WEBSHOP"),
    ]);
    for entry in policy.boards.board.iter_mut().take(2) {
        entry.spec.prefix = None;
    }

    let found = problems(&policy);

    assert_eq!(
        found,
        [
            twice(1, "prefix", "WEBSHOP", BY_PREFIX),
            twice(2, "prefix", "WEBSHOP", BY_PREFIX),
        ]
    );
}
