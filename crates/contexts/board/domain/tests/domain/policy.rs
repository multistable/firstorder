// SPDX-License-Identifier: Apache-2.0
//! Law 18: what the board makes of a policy: its judgement, that a policy names each board once, that whoever a tag names by an address is a person of it and that it declares `paused` and `quarantined`, whose tests stand in `policy/paused.rs` and `policy/quarantined.rs`; and the listing of the open cards whose tags in effect disagree under it.

#[cfg(test)]
mod paused;
#[cfg(test)]
mod quarantined;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use firstorder_board_domain::policy::{disagreeing, problems};
use firstorder_board_domain::{Acceptance, Card, Closed, Declared, Route};
use serde_json::json;
use wire::board::{TagAdded, TagName};
use wire::policy::{self, Board, Disagreeing, Over, Policy, Setter};
use wire::{Location, Problem, Sample};

use self::paused::problem_of;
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

/// A tag's lead whose email no person of the policy has is a problem at its lead, after the boards' problems, in the order of the tags' names.
///
/// Scenario: the sample policy, whose people are grace, ada and alan, lists `main` with `FO` twice; its tag `channel:night` leads to ada@example.com. Two copies of `channel:night` are added: `zeta`, which leads to No.One@example.com, and `alpha`, which leads to nobody@example.com.
///
/// Expected behavior:
/// - the second board is a problem of its id and of its prefix, first;
/// - then `alpha` and then `zeta`, each a problem at the pointer of its lead, which names the email as it is written;
/// - `channel:night`, which leads to a person, is none.
#[test]
fn a_lead_whom_no_person_has_is_a_problem_at_its_tag() {
    let mut policy = named(&[("main", "FO"), ("main", "FO")]);
    let night = policy.tags.tag[&tag("channel:night")].clone();
    for (name, lead) in [
        ("zeta", "No.One@example.com"),
        ("alpha", "nobody@example.com"),
    ] {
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
            led("zeta", "No.One@example.com"),
        ]
    );
}

/// A tag's lead whom the policy writes in another case than the person's own line is that person, whichever of the two holds the capitals.
///
/// Scenario: the sample policy lists ada@example.com, and the lead of its tag `channel:night` is written `ADA@Example.com`; then its lead is ada@example.com, and the person's own line is written `ADA@Example.com`.
///
/// Expected behavior:
/// - neither policy has a problem.
#[test]
fn a_lead_written_in_another_case_is_found() {
    let capitals = || "ADA@Example.com".parse().unwrap();
    let mut of_the_lead = Policy::samples().remove(0);
    let night = of_the_lead.tags.tag.get_mut(&tag("channel:night")).unwrap();
    night.route.as_mut().unwrap().lead = capitals();
    let mut of_the_person = Policy::samples().remove(0);
    let mut people = of_the_person.people.person.iter_mut();
    let ada = people.find(|person| person.email.as_str() == "ada@example.com");
    ada.unwrap().email = capitals();

    let found = [problems(&of_the_lead), problems(&of_the_person)];

    assert_eq!(found, [Vec::new(), Vec::new()]);
}

/// Returns the sample policy, whose people are grace, ada and alan, with a copy of its tag `good-first`, which has no effect, under the name `release`, set by the actors `set_by` and accepted by the creating of a card by one of `accept`.
fn naming(set_by: &[&str], accept: &[&str]) -> Policy {
    let mut policy = Policy::samples().remove(0);
    let mut release = policy.tags.tag[&tag("good-first")].clone();
    release.set_by = set_by
        .iter()
        .map(|name| Setter::Actor(name.parse().unwrap()))
        .collect();
    release.accept = Some(policy::Acceptance::Creator {
        actors: accept.iter().map(|name| name.parse().unwrap()).collect(),
    });
    policy.tags.tag.insert(tag("release"), release);
    policy
}

/// An address that a tag's `set_by` gives and that no person of the policy has is a problem at that name, and one that a person has in another case is none.
///
/// Scenario: the tag `release` is set by ada@example.com, by adda@example.com, whom no person is, and by GRACE@example.com, where the policy lists grace@example.com.
///
/// Expected behavior:
/// - the second alone is a problem, at `/tag/release/set_by/1` of `tags.toml`, which names the address, the tag and the key.
#[test]
fn a_setter_whom_no_person_has_is_a_problem_at_their_name() {
    let policy = naming(
        &["ada@example.com", "adda@example.com", "GRACE@example.com"],
        &[],
    );

    let found = problems(&policy);

    assert_eq!(
        found,
        [problem_of(
            "release",
            &["set_by", "1"],
            "No person of `people.toml` has the email `adda@example.com`, and the tag `release` names them in its `set_by`, as one who may set it."
        )]
    );
}

/// An address that a tag's `accept.actors` gives and that no person of the policy has is a problem at that name, and one that a person has in another case is none.
///
/// Scenario: a card of the tag `release` is accepted by its creating where its creator is ada@example.com, adda@example.com, whom no person is, or GRACE@example.com, where the policy lists grace@example.com.
///
/// Expected behavior:
/// - the second alone is a problem, at `/tag/release/accept/actors/1` of `tags.toml`, which names the address, the tag and the key.
#[test]
fn an_accepting_actor_whom_no_person_has_is_a_problem_at_their_name() {
    let policy = naming(
        &[],
        &["ada@example.com", "adda@example.com", "GRACE@example.com"],
    );

    let found = problems(&policy);

    assert_eq!(
        found,
        [problem_of(
            "release",
            &["accept", "actors", "1"],
            "No person of `people.toml` has the email `adda@example.com`, and the tag `release` names them in its `accept.actors`, as one whose creating a card accepts it."
        )]
    );
}

/// The people whom one tag names are judged in the order of its keys in `tags.toml`, each address for itself.
///
/// Scenario: the tag `release` is set by one@example.com and by two@example.com, leads to three@example.com, and is accepted by four@example.com's creating a card; the policy lists none of the four.
///
/// Expected behavior:
/// - the problems are at `set_by/0`, `set_by/1`, `route/lead` and `accept/actors/0` below `/tag/release`, in that order.
#[test]
fn a_tags_people_are_judged_in_the_order_of_its_keys() {
    let mut policy = naming(
        &["one@example.com", "two@example.com"],
        &["four@example.com"],
    );
    let mut route = policy.tags.tag[&tag("channel:night")].route.clone();
    route.as_mut().unwrap().lead = "three@example.com".parse().unwrap();
    policy.tags.tag.get_mut(&tag("release")).unwrap().route = route;

    let found: Vec<Location> = problems(&policy)
        .into_iter()
        .map(|problem| problem.location)
        .collect();

    assert_eq!(
        found,
        [
            Location::value(&["tag", "release", "set_by", "0"]),
            Location::value(&["tag", "release", "set_by", "1"]),
            Location::value(&["tag", "release", "route", "lead"]),
            Location::value(&["tag", "release", "accept", "actors", "0"]),
        ]
    );
}

/// An actor's name that is no email address is no problem, since it may be an extension's.
///
/// Scenario: the tag `release` is set by `night`, a name with no `@`, and by `@night`, which has one and is no address; and it is accepted by the creating of a card by either.
///
/// Expected behavior:
/// - the policy has no problem.
#[test]
fn an_actors_name_that_is_no_address_is_no_problem() {
    let policy = naming(&["night", "@night"], &["night", "@night"]);

    let found = problems(&policy);

    assert_eq!(found, []);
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

/// A zone whose name no zone of the time zone database has is a problem at the setting, after every other; and one that a zone has, in any case of its letters, is none, nor is a zone left out.
///
/// Scenario: the sample policy is given each of the zones `Europe/London`, `europe/london` and `UTC`, and then none; then `Europe/Londn`, then the empty name, and then `Mars/Olympus` where the policy declares no tag `quarantined` either.
///
/// Expected behavior:
/// - the first four policies have no problem;
/// - each of the last three has one at `/zone` of `settings.toml`, which says the name and what to write;
/// - the last has the tag's problem before it.
#[test]
fn a_zone_that_the_time_zone_database_does_not_name_is_a_problem_at_the_setting() {
    let given = |zone: Option<&str>| {
        let mut policy = Policy::samples().remove(0);
        policy.settings.zone = zone.map(str::to_owned);
        policy
    };
    let no_zone = |name: &str| {
        Problem::new(
            "settings.toml",
            Location::value(&["zone"]),
            &format!(
                "No zone of the time zone database has the name `{name}`: write a name that one has, as `Europe/London`, or leave `zone` out, and it is `UTC`."
            ),
        )
    };
    let mut two = given(Some("Mars/Olympus"));
    two.tags.tag.remove(&tag("quarantined"));

    let good = [
        Some("Europe/London"),
        Some("europe/london"),
        Some("UTC"),
        None,
    ]
    .map(|zone| problems(&given(zone)));
    let bad = [Some("Europe/Londn"), Some("")].map(|zone| problems(&given(zone)));
    let both = problems(&two);

    assert_eq!(good, [const { Vec::new() }; 4]);
    assert_eq!(bad, [vec![no_zone("Europe/Londn")], vec![no_zone("")]]);
    let places: Vec<&Location> = both.iter().map(|problem| &problem.location).collect();
    assert_eq!(
        places,
        [
            &Location::value(&["tag", "quarantined"]),
            &Location::value(&["zone"]),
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
