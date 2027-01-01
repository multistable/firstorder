// SPDX-License-Identifier: Apache-2.0
//! Laws 4 and 27: the flaws of a change, which keep the pulls of a card from being one change that may merge, and who acts on each.

use firstorder_landing_domain::{Flaw, Pulls, WhoActs, flaws};
use serde_json::json;
use wire::landing::{Login, PullRead, PullRef};
use wire::policy::Repositories;

use crate::fixtures::{PROGRAM, number, pull, read};

/// The repository that the policy names first.
const CORE: &str = "multistable/firstorder";

/// The repository that the policy names second.
const SITE: &str = "multistable/site";

/// A repository that the policy does not name.
const OTHER: &str = "elsewhere/tool";

/// Returns the policy's table, which names [`CORE`] and then [`SITE`].
fn table() -> Repositories {
    read(json!({"repository": [
        {"name": CORE, "required": ["ci-ok"], "merge": "queue"},
        {"name": SITE, "required": ["ci-ok"], "merge": "direct"},
    ]}))
}

/// Returns the pulls of the change whose pulls are `reads` and `unread`, each named once.
fn change(reads: &[PullRead], unread: &[PullRef]) -> Pulls {
    Pulls::new(reads.to_vec(), unread.to_vec()).unwrap()
}

/// Returns the flaws of the change whose pulls are `reads` and `unread`, under [`table`].
fn of(reads: &[PullRead], unread: &[PullRef]) -> Vec<Flaw> {
    flaws(&change(reads, unread), &table(), &program())
}

/// Returns the program's login.
fn program() -> Login {
    PROGRAM.parse().unwrap()
}

/// Returns an open pull of the program's, `number` of `repository`, with nothing that flaws it.
fn fine(repository: &str, at: u32) -> PullRead {
    pull(repository, at, "open", &json!({}))
}

/// A card whose change names no pull has that one flaw, a person's to act on; a change whose only pull closed without merging has a pull, and that pull is its flaw.
///
/// Scenario: the change has no pull; then only a pull closed without merging.
///
/// Expected behavior:
/// - the first has one flaw, no pull, which a person acts on;
/// - the second has one flaw, its pull, closed.
#[test]
fn a_card_with_no_pull_has_that_flaw_alone() {
    assert_eq!(of(&[], &[]), [Flaw::NoPull]);
    assert_eq!(
        of(&[pull(CORE, 4, "closed", &json!({}))], &[]),
        [Flaw::Closed(number(CORE, 4))]
    );
    assert_eq!(Flaw::NoPull.acts(), WhoActs::Person);
}

/// A pull that the read did not reach is unread, and waits for nobody, beside the others' flaws; an unread pull alone is no card without a pull.
///
/// Scenario: the read did not reach pull 7 of the first repository, and pull 3 of the second is open and fine; then pull 7 beside pull 3 of the first repository, open and fine; then pull 7 is the change's only pull.
///
/// Expected behavior:
/// - the flaw is pull 7, unread, in each, and nobody acts on it;
/// - an unread pull is not counted among the pulls open in its repository.
#[test]
fn an_unread_pull_waits_for_nobody() {
    let seven = number(CORE, 7);

    assert_eq!(
        of(&[fine(SITE, 3)], std::slice::from_ref(&seven)),
        [Flaw::Unread(seven.clone())]
    );
    assert_eq!(
        of(&[fine(CORE, 3)], std::slice::from_ref(&seven)),
        [Flaw::Unread(seven.clone())]
    );
    assert_eq!(
        of(&[], std::slice::from_ref(&seven)),
        [Flaw::Unread(seven.clone())]
    );
    assert_eq!(Flaw::Unread(seven).acts(), WhoActs::Nobody);
}

/// A pull open or unread in a repository that the policy does not name is that flaw alone, a person's to act on; under a table that names none, every pull is.
///
/// Scenario: the change has a draft opened by `ada` in a fork of another repository, open, and an unread pull of that repository; then two fine pulls open in that repository; then a fine pull of the first repository under a table that names no repository.
///
/// Expected behavior:
/// - each pull of the other repository is unnamed, and nothing else: two open there are not several;
/// - under the empty table, the fine pull is unnamed.
#[test]
fn a_pull_in_a_repository_that_the_policy_does_not_name_is_that_flaw_alone() {
    let draft = pull(
        OTHER,
        2,
        "open",
        &json!({"draft": true, "fork": true, "author": {"person": "ada"}}),
    );

    assert_eq!(
        of(&[draft], &[number(OTHER, 9)]),
        [
            Flaw::Unnamed(number(OTHER, 2)),
            Flaw::Unnamed(number(OTHER, 9)),
        ]
    );
    assert_eq!(
        of(&[fine(OTHER, 3), fine(OTHER, 2)], &[]),
        [
            Flaw::Unnamed(number(OTHER, 2)),
            Flaw::Unnamed(number(OTHER, 3)),
        ]
    );
    assert_eq!(
        flaws(
            &change(&[fine(CORE, 1)], &[]),
            &Repositories::default(),
            &program()
        ),
        [Flaw::Unnamed(number(CORE, 1))]
    );
    assert_eq!(Flaw::Unnamed(number(CORE, 1)).acts(), WhoActs::Person);
}

/// An open pull in a named repository is flawed by being a draft, by another base than its main branch, by a branch in a fork, and by an author that is a bot other than the program, which a person's pull never is; each is a person's to act on.
///
/// Scenario: a pull that is all four, opened by the bot `helper`; a draft in a fork on `release`, where the repository's main branch is `trunk`, opened by the person `ada`; one on `release` that `ada` opened; and one of the program's on `trunk`, whose main branch is `trunk`.
///
/// Expected behavior:
/// - the first is a draft, of another base, in a fork and another bot's, in that order;
/// - the second is a draft, of another base and in a fork, and never another bot's;
/// - the third is of another base alone;
/// - the fourth has no flaw.
#[test]
fn an_open_pull_is_flawed_by_each_of_its_marks() {
    let all = pull(
        CORE,
        1,
        "open",
        &json!({"draft": true, "base": "next", "fork": true, "author": {"bot": "helper"}}),
    );
    let persons = pull(
        CORE,
        1,
        "open",
        &json!({"base": "release", "main": "trunk", "author": {"person": "ada"}}),
    );
    let persons_draft = pull(
        CORE,
        1,
        "open",
        &json!({"draft": true, "fork": true, "base": "release", "main": "trunk", "author": {"person": "ada"}}),
    );
    let programs = pull(CORE, 1, "open", &json!({"base": "trunk", "main": "trunk"}));
    let one = number(CORE, 1);

    let found = of(&[all], &[]);

    assert_eq!(
        found,
        [
            Flaw::Draft(one.clone()),
            Flaw::OtherBase(one.clone()),
            Flaw::Fork(one.clone()),
            Flaw::OtherBot(one.clone()),
        ]
    );
    assert!(found.iter().all(|flaw| flaw.acts() == WhoActs::Person));
    assert_eq!(
        of(&[persons_draft], &[]),
        [
            Flaw::Draft(one.clone()),
            Flaw::OtherBase(one.clone()),
            Flaw::Fork(one.clone()),
        ]
    );
    assert_eq!(of(&[persons], &[]), [Flaw::OtherBase(one)]);
    assert_eq!(of(&[programs], &[]), []);
}

/// An open pull in a repository whose entry leaves `required` out is a flaw, a person's to act on, after whatever else flaws the pull, since what it must pass is not known and is never taken for nothing; an entry that says that the repository requires none has no such flaw, and nor has a pull that merged there or that the read did not reach.
///
/// Scenario: the policy names the first repository with `required` left out, and the second with an empty `required`. The change has a draft open in the first; then a pull open and fine in each; then a merged pull in the first; then an unread one in the first.
///
/// Expected behavior:
/// - the draft is a draft, and then of a repository of which what it requires is not known;
/// - of the two that are fine, the first repository's alone is flawed, by that;
/// - the merged pull has no flaw, and the unread one is unread alone.
#[test]
fn an_open_pull_is_flawed_where_what_its_repository_requires_is_not_known() {
    let table: Repositories = read(json!({"repository": [
        {"name": CORE},
        {"name": SITE, "required": []},
    ]}));
    let of =
        |reads: &[PullRead], unread: &[PullRef]| flaws(&change(reads, unread), &table, &program());
    let one = number(CORE, 1);
    let unknown = Flaw::RequiredUnknown(one.clone());

    assert_eq!(
        of(&[pull(CORE, 1, "open", &json!({"draft": true}))], &[]),
        [Flaw::Draft(one.clone()), unknown.clone()]
    );
    assert_eq!(
        of(&[fine(CORE, 1), fine(SITE, 2)], &[]),
        std::slice::from_ref(&unknown)
    );
    assert_eq!(of(&[pull(CORE, 1, "merged", &json!({}))], &[]), []);
    assert_eq!(of(&[], std::slice::from_ref(&one)), [Flaw::Unread(one)]);
    assert_eq!(unknown.acts(), WhoActs::Person);
}

/// A pull closed without merging is an earlier attempt, and nothing, where another pull of the change in its repository is open, merged or unread; where none is, whatever is open, merged or unread in another repository, it is a flaw, a person's to act on, and each such pull is one.
///
/// Scenario: pull 1 of the first repository merged and pull 2 of the second closed without merging; then the same with pull 3 of the second open; then pull 2 closed beside pull 1 of the second, merged; then pull 2 closed beside pull 7 of the first, unread, with none merged; then pull 2 closed beside pull 1 of the first merged and pull 7 unread; then pull 2 closed beside pull 4 of the first, open; then pulls 5 and 2 of the second, both closed, alone; then pull 2 closed beside pull 7 of the second, unread.
///
/// Expected behavior:
/// - the first change's flaw is pull 2, closed;
/// - the second and the third have no flaw;
/// - the fourth's and the fifth's are pull 7, unread, and pull 2, closed, in the order of their repositories;
/// - the sixth's is pull 2, closed;
/// - the seventh's are pulls 2 and 5, each closed;
/// - the last's is pull 7, unread, alone, since it may be the pull that makes pull 2 an earlier attempt.
#[test]
fn a_pull_closed_without_merging_is_a_flaw_where_its_repository_holds_no_other_pull() {
    let merged = pull(CORE, 1, "merged", &json!({}));
    let closed = pull(SITE, 2, "closed", &json!({}));
    let two = Flaw::Closed(number(SITE, 2));

    assert_eq!(
        of(&[merged.clone(), closed.clone()], &[]),
        std::slice::from_ref(&two)
    );
    assert_eq!(
        of(&[merged.clone(), closed.clone(), fine(SITE, 3)], &[]),
        []
    );
    assert_eq!(
        of(&[pull(SITE, 1, "merged", &json!({})), closed.clone()], &[]),
        []
    );
    assert_eq!(
        of(std::slice::from_ref(&closed), &[number(CORE, 7)]),
        [Flaw::Unread(number(CORE, 7)), two.clone()]
    );
    assert_eq!(
        of(&[merged, closed.clone()], &[number(CORE, 7)]),
        [Flaw::Unread(number(CORE, 7)), two.clone()]
    );
    assert_eq!(
        of(&[fine(CORE, 4), closed.clone()], &[]),
        std::slice::from_ref(&two)
    );
    assert_eq!(
        of(&[pull(SITE, 5, "closed", &json!({})), closed.clone()], &[]),
        [two.clone(), Flaw::Closed(number(SITE, 5))]
    );
    assert_eq!(
        of(&[closed], &[number(SITE, 7)]),
        [Flaw::Unread(number(SITE, 7))]
    );
    assert_eq!(two.acts(), WhoActs::Person);
}

/// A pull closed without merging is judged by its repository whether or not the policy names it: beside a merged pull of its own repository that the policy does not name it is nothing, and alone there it is the flaw of a closed pull, since only an open or an unread pull there is unnamed.
///
/// Scenario: pull 1 of a repository that the policy does not name merged, and its pull 2 closed without merging; then pull 2 closed alone.
///
/// Expected behavior:
/// - the first change has no flaw;
/// - the second's one flaw is pull 2, closed.
#[test]
fn a_closed_pull_in_a_repository_that_the_policy_does_not_name_is_judged_by_its_repository() {
    let closed = pull(OTHER, 2, "closed", &json!({}));

    assert_eq!(
        of(&[pull(OTHER, 1, "merged", &json!({})), closed.clone()], &[]),
        []
    );
    assert_eq!(
        of(std::slice::from_ref(&closed), &[]),
        [Flaw::Closed(number(OTHER, 2))]
    );
}

/// Two or more pulls open in one named repository are one flaw, their author's to act on, with the pulls from the lowest number.
///
/// Scenario: pulls 9, 4 and 6 are open in the first repository, and pull 1 in the second.
///
/// Expected behavior:
/// - the one flaw is several pulls open in the first repository: 4, 6 and 9.
#[test]
fn several_open_pulls_in_one_repository_are_one_flaw() {
    let found = of(
        &[fine(CORE, 9), fine(CORE, 4), fine(SITE, 1), fine(CORE, 6)],
        &[],
    );

    assert_eq!(
        found,
        [Flaw::Several {
            repository: CORE.parse().unwrap(),
            pulls: [4, 6, 9].map(|n| number(CORE, n).number).to_vec(),
        }]
    );
    assert_eq!(found[0].acts(), WhoActs::Author);
}

/// The flaws come in one order whatever the order of the reads: each pull's, by its repository's name and its number; and then several open in one repository, by the repository's name, each with its numbers from the lowest.
///
/// Scenario: the second repository's pull 5 is a draft and its pull 2 is a fork, both open; the first repository's pulls 9 and 3 are open and fine, and its pull 8 is unread; and the other repository's pull 1 is open; the reads are given in that order and then reversed.
///
/// Expected behavior:
/// - both give the other repository's pull 1, unnamed; the first's pull 8, unread; the second's pull 2, in a fork; its pull 5, a draft; then several open in the first repository, 3 and 9, and in the second, 2 and 5.
#[test]
fn the_flaws_come_in_their_order_whatever_the_order_of_the_reads() {
    let reads = [
        pull(SITE, 5, "open", &json!({"draft": true})),
        pull(SITE, 2, "open", &json!({"fork": true})),
        fine(CORE, 9),
        fine(CORE, 3),
        fine(OTHER, 1),
    ];
    let mut reversed = reads.clone();
    reversed.reverse();
    let expected = [
        Flaw::Unnamed(number(OTHER, 1)),
        Flaw::Unread(number(CORE, 8)),
        Flaw::Fork(number(SITE, 2)),
        Flaw::Draft(number(SITE, 5)),
        Flaw::Several {
            repository: CORE.parse().unwrap(),
            pulls: [3, 9].map(|n| number(CORE, n).number).to_vec(),
        },
        Flaw::Several {
            repository: SITE.parse().unwrap(),
            pulls: [2, 5].map(|n| number(SITE, n).number).to_vec(),
        },
    ];

    assert_eq!(of(&reads, &[number(CORE, 8)]), expected);
    assert_eq!(of(&reversed, &[number(CORE, 8)]), expected);
}

/// A name compares as it is written, character by character, so that a capital makes another name.
///
/// Scenario: an open pull of `Multistable/Firstorder`, a repository that the policy writes in small letters; and an open pull of the first repository opened by the bot `Firstorder`, where the program is `firstorder`.
///
/// Expected behavior:
/// - the first is unnamed;
/// - the second is another bot's.
#[test]
fn a_name_compares_as_it_is_written() {
    let capitals = "Multistable/Firstorder";
    let other_bot = pull(CORE, 4, "open", &json!({"author": {"bot": "Firstorder"}}));

    assert_eq!(
        of(&[fine(capitals, 1)], &[]),
        [Flaw::Unnamed(number(capitals, 1))]
    );
    assert_eq!(of(&[other_bot], &[]), [Flaw::OtherBot(number(CORE, 4))]);
}
