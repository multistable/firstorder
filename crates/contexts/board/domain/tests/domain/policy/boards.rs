// SPDX-License-Identifier: Apache-2.0
//! Law 18's clauses on the boards: a policy names each once, by its id and by its prefix, a board is judged as it is in force, and never only as its entry is written, and its name holds no hidden text.

use firstorder_board_domain::policy::problems;
use wire::{Location, Problem};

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

/// A name that holds what a reader does not see is a problem, so that what a screen draws of a board is all that its name says; and a name that another board has is none, since the id tells the two apart.
///
/// Scenario: a policy lists `web` with the name `Shop`, `ops` with the name `Shop` too, and `ops` again under another prefix, whose name holds a zero-width space.
///
/// Expected behavior:
/// - the third board is a problem of its id, and then of its name, at the name's pointer, which says the board by its id;
/// - no other board is a problem.
#[test]
fn a_name_that_holds_hidden_text_is_a_problem_and_a_name_twice_is_none() {
    let mut policy = named(&[("web", "WEB"), ("ops", "OPS"), ("ops", "OP")]);
    let names = ["Shop", "Shop", "Sh\u{200b}op"];
    for (entry, name) in policy.boards.board.iter_mut().zip(names) {
        entry.spec.name = Some(name.to_owned().try_into().unwrap());
    }

    let found = problems(&policy);

    assert_eq!(
        found,
        [
            twice(2, "id", "ops", BY_ID),
            Problem::new(
                "board.toml",
                Location::value(&["board", "2", "name"]),
                "The name of the board `ops` holds hidden text, which a reader does not see: type the name anew, without it.",
            ),
        ]
    );
}
