// SPDX-License-Identifier: Apache-2.0
//! Law 18: what the board makes of a policy: its judgement, that a policy names each board once, that its leads are people and that it declares `paused`, which holds turns and which no kind of session sets; and the listing of the open cards whose tags in effect disagree under it.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use firstorder_board_domain::policy::{disagreeing, problems};
use firstorder_board_domain::{Acceptance, Card, Closed, Declared, Route};
use serde_json::json;
use wire::Sample;
use wire::access::Kind;
use wire::board::{TagAdded, TagName};
use wire::policy::{
    Board, Disagreeing, Hold, Location, Over, PAUSED, Policy, Problem, Setter, Stops, Tag,
    default_policy,
};

use crate::fixtures::{ada, bug, declared, grace, id, now};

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

/// A tag's lead whom no person of the policy has, by the email as it is written, is a problem at its lead, after the boards' problems, in the order of the tags' names.
///
/// Scenario: the sample policy, whose people are grace, ada and alan, lists `main` with `FO` twice; its tag `channel:night` leads to ada@example.com. Two copies of `channel:night` are added: `zeta`, which leads to ADA@example.com, and `alpha`, which leads to nobody@example.com.
///
/// Expected behavior:
/// - the second board is a problem of its id and of its prefix, first;
/// - then `alpha` and then `zeta`, each a problem at the pointer of its lead, which names the email as it is written;
/// - `channel:night`, which leads to a person, is none.
#[test]
fn a_lead_whom_no_person_has_is_a_problem_at_its_tag() {
    let mut policy = named(&[("main", "FO"), ("main", "FO")]);
    let night = policy.tags.tag[&tag("channel:night")].clone();
    for (name, lead) in [("zeta", "ADA@example.com"), ("alpha", "nobody@example.com")] {
        let mut copy = night.clone();
        copy.route.as_mut().unwrap().lead = lead.parse().unwrap();
        policy.tags.tag.insert(tag(name), copy);
    }
    let led = |name: &str, lead: &str| {
        Problem::new(
            "tags.toml",
            Location::value(&["tag", name, "route", "lead"]),
            &format!(
                "No person of `people.toml` has the email `{lead}`, and a tag's lead is the person whom the cards that it brings go to."
            ),
        )
    };

    let found = problems(&policy);

    assert_eq!(
        found,
        [
            twice(1, "id", "main", BY_ID),
            twice(1, "prefix", "FO", BY_PREFIX),
            led("alpha", "nobody@example.com"),
            led("zeta", "ADA@example.com"),
        ]
    );
}

/// A policy that names each board once, and whose leads are people, has no problem of the board's.
///
/// Scenario: a policy lists `main` with `FO` and `ops` with `OPS`, and the sample policy lists one board; the tag `channel:night` of each leads to ada, a person of the policy.
///
/// Expected behavior:
/// - neither has a problem.
#[test]
fn a_policy_whose_boards_are_named_once_has_no_problem() {
    let two = named(&[("main", "FO"), ("ops", "OPS")]);

    let found = [problems(&two), problems(&Policy::samples().remove(0))];

    assert_eq!(found, [Vec::new(), Vec::new()]);
}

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

/// What the board says of a tag `paused` that holds less than turns.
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

/// A tag `paused` that holds nothing, or holds only writes or landing, is a problem at its hold.
///
/// Scenario: the default policy's `paused` is given no hold, then a hold of writes, then a hold of landing.
///
/// Expected behavior:
/// - each is one problem, at `/tag/paused/hold` of `tags.toml`, which names the file and the line that mends it.
#[test]
fn a_paused_that_holds_less_than_turns_is_a_problem_at_its_hold() {
    let found = [None, Some(Stops::Writes), Some(Stops::Landing)].map(|what| {
        let mut policy = carried();
        paused(&mut policy).hold = what.map(|what| Hold { what });
        problems(&policy)
    });

    let at_hold = || vec![of_paused(&["hold"], NOT_TURNS)];
    assert_eq!(found, [at_hold(), at_hold(), at_hold()]);
}

/// A tag `paused` that a kind of session may set is a problem at its `set_by`, before a problem of its hold; an actor that sets it is none.
///
/// Scenario: the default policy's `paused` is set by `kind:build`; then by the actor `night`; then by `kind:investigate` and the actor `night`, with a hold of writes.
///
/// Expected behavior:
/// - the first is one problem, at `/tag/paused/set_by` of `tags.toml`, which names the file and the line that mends it;
/// - the second has no problem;
/// - the third is the problem at `set_by`, then the problem at `hold`.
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
        ]
    );
}

/// Returns the name `name` of a tag.
fn tag(name: &str) -> TagName {
    name.parse().unwrap()
}

/// Returns the declared tags of the listing's tests: `manual` and `night`, of one group, the first accepted by no one and the second by an engineer; `to-ada` and `to-grace`, each routing to its lead; and `memo`, with no effect, whose name falls between `manual` and `night`.
fn tags() -> BTreeMap<TagName, Declared> {
    let channel = || Some("channel".parse().unwrap());
    let route = |lead| Declared {
        route: Some(Route {
            lead,
            cap_per_day: None,
        }),
        ..declared()
    };
    BTreeMap::from([
        (
            tag("manual"),
            Declared {
                group: channel(),
                acceptance: Some(Acceptance::Nobody),
                ..declared()
            },
        ),
        (
            tag("night"),
            Declared {
                group: channel(),
                acceptance: Some(Acceptance::Engineer),
                ..declared()
            },
        ),
        (tag("to-ada"), route(ada())),
        (tag("to-grace"), route(grace())),
        (tag("memo"), declared()),
    ])
}

/// Returns the bug of the tests under the id made from `n`, with the number `number` on its board, and the tags `carried`, each plain or not.
fn card(n: u128, number: u32, carried: &[(&str, bool)]) -> Card {
    let (mut card, _) = bug();
    card.id = id(n);
    card.number = NonZeroU32::new(number).unwrap();
    card.tags = carried
        .iter()
        .map(|(name, plain)| {
            let added = TagAdded {
                name: tag(name),
                plain: *plain,
            };
            (tag(name), added)
        })
        .collect();
    card
}

/// Returns the entry of the card whose id is made from `n` for the two tags `pair`, which disagree over `over`.
fn entry(n: u128, pair: [&str; 2], over: &[Over]) -> Disagreeing {
    Disagreeing {
        card: id(n),
        tags: pair.map(tag),
        over: over.iter().copied().collect::<BTreeSet<Over>>(),
    }
}

/// The open cards whose tags in effect disagree are listed pair by pair, each with every key that its two tags disagree over.
///
/// Scenario: one open card carries, in effect, `manual` and `night`, of one group and two acceptances; `to-ada` and `to-grace`, two routes; and `memo`, which says nothing and stands between `manual` and `night` by name.
///
/// Expected behavior:
/// - the card is listed twice: `manual` and `night` over their group and their acceptance, in that order, and `to-ada` and `to-grace` over their route;
/// - no pair with `memo`, and none of two tags that speak of different keys, is listed.
#[test]
fn the_open_cards_whose_tags_disagree_are_listed_pair_by_pair() {
    let carrying = card(
        100,
        1,
        &[
            ("manual", false),
            ("night", false),
            ("memo", false),
            ("to-ada", false),
            ("to-grace", false),
        ],
    );

    let listed = disagreeing([&carrying], &tags());

    assert_eq!(
        listed,
        [
            entry(100, ["manual", "night"], &[Over::Group, Over::Accept]),
            entry(100, ["to-ada", "to-grace"], &[Over::Route]),
        ]
    );
}

/// A closed card is never listed, nor a tag that is not in effect.
///
/// Scenario: an open card carries `manual` in effect and `night` plain; a closed card carries both in effect; an open card carries `to-ada` in effect and `to-grace`, which the policy no longer declares.
///
/// Expected behavior:
/// - nothing is listed.
#[test]
fn a_closed_card_and_a_plain_tag_are_not_listed() {
    let plain = card(100, 1, &[("manual", false), ("night", true)]);
    let mut closed = card(200, 2, &[("manual", false), ("night", false)]);
    closed.closed = Some(Closed {
        at: now(),
        how: None,
    });
    let undeclared = card(300, 3, &[("to-ada", false), ("to-grace", false)]);
    let mut declared = tags();
    declared.remove(&tag("to-grace"));

    let listed = disagreeing([&plain, &closed, &undeclared], &declared);

    assert_eq!(listed, []);
}

/// The listing follows the cards' ids, whatever their keys and whatever order they are given in, and then the tags' names; a card given twice is listed once.
///
/// Scenario: the card of id 200, the first on its board, and the card of id 100, the second, each carry `manual`, `night`, `to-ada` and `to-grace` in effect; they are given the higher id first, and the lower id twice.
///
/// Expected behavior:
/// - the card of the lower id comes first, though its key comes second, and each card's pairs come in the order of the tags' names;
/// - the card given twice is listed once.
#[test]
fn the_listing_follows_the_cards_ids_and_then_the_tags_names() {
    let carried = [
        ("to-grace", false),
        ("night", false),
        ("to-ada", false),
        ("manual", false),
    ];
    let first_on_the_board = card(200, 1, &carried);
    let second_on_the_board = card(100, 2, &carried);

    let listed = disagreeing(
        [
            &first_on_the_board,
            &second_on_the_board,
            &second_on_the_board,
        ],
        &tags(),
    );

    assert_eq!(
        listed,
        [
            entry(100, ["manual", "night"], &[Over::Group, Over::Accept]),
            entry(100, ["to-ada", "to-grace"], &[Over::Route]),
            entry(200, ["manual", "night"], &[Over::Group, Over::Accept]),
            entry(200, ["to-ada", "to-grace"], &[Over::Route]),
        ]
    );
}
