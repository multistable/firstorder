// SPDX-License-Identifier: Apache-2.0
//! A card's tags in effect, which every rule that reads a tag's effects reads, and the one judgement of whether two declared tags may stand on one card.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use firstorder_board_domain::{
    Acceptance, Attempt, Card, Declared, Gate, Given, Required, Route, TagType, decide,
    disagreement, evolve, gate,
};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, CardAccepted, CardEdited, Check, CheckSet, CheckState, Command, Event, Stage, Subject,
    Tag, TagAdded, TagRemoved, Untag,
};
use wire::policy::Over;
use wire::{Code, Open};

use super::{create_tagged, two_values};
use crate::fixtures::{ada, bug, declared, engineer, entry, given, grace, now, turn};

/// Returns the given facts with `front` and `back` of the group `side`, `fast` routing to grace and `slow` to ada, `nobody`, which says that no one accepts, `checked`, which requires `lint` before landing, `quick`, which gives the type bug and says that it waits for no yes, and `aside`, which declares nothing.
fn declaring() -> Given {
    let mut given = given();
    let route = |lead| Declared {
        route: Some(Route {
            lead,
            cap_per_day: None,
        }),
        ..declared()
    };
    let side = Declared {
        group: Some("side".parse().unwrap()),
        ..declared()
    };
    let declarations = [
        ("front", side.clone()),
        ("back", side),
        ("fast", route(grace())),
        ("slow", route(ada())),
        (
            "nobody",
            Declared {
                acceptance: Some(Acceptance::Nobody),
                ..declared()
            },
        ),
        (
            "checked",
            Declared {
                requires: vec![Required {
                    check: "lint".parse().unwrap(),
                    before: Stage::Landing,
                }],
                ..declared()
            },
        ),
        (
            "quick",
            Declared {
                card_type: Some(TagType {
                    is: "bug".parse().unwrap(),
                    gated: Some(false),
                }),
                ..declared()
            },
        ),
        ("aside", declared()),
    ];
    for (name, declared) in declarations {
        given.tags.insert(name.parse().unwrap(), declared);
    }
    given
}

/// Returns the bug carrying each tag of `tags`, plain where its flag says so.
fn carrying(tags: &[(&str, bool)]) -> Card {
    let mut card = bug().0;
    for (name, plain) in tags {
        let name: wire::board::TagName = name.parse().unwrap();
        card.tags.insert(
            name.clone(),
            TagAdded {
                name,
                plain: *plain,
            },
        );
    }
    card
}

/// Returns a tag of `name`.
fn tag(name: &str) -> Command {
    Command::Tag(Tag {
        name: name.parse().unwrap(),
    })
}

/// Returns what `command` by `caller` writes on `card` with the facts `given`, or the code of its refusal.
fn decided(
    card: &Card,
    command: &Command,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Code> {
    decide(Some(card), command, caller, given, now())
        .map(|lines| lines.into_iter().map(|line| line.event).collect())
        .map_err(|refused| refused.code())
}

/// Returns the event that adds the tag `name`, declared.
fn added(name: &str) -> Event {
    Event::TagAdded(TagAdded {
        name: name.parse().unwrap(),
        plain: false,
    })
}

/// Returns the event that sets `lint` passed on the card, holding up `stages`.
fn lint_set(stages: Vec<Stage>) -> Event {
    Event::CheckSet(CheckSet {
        check: "lint".parse().unwrap(),
        subject: Open::Known(Subject::Card),
        stages: stages.into_iter().map(Open::Known).collect(),
        state: Open::Known(CheckState::Passed),
        url: None,
        detail: None,
    })
}

/// A tag gives a card its declared effects only while it is in effect, declared when it was added and declared now: a tag added while it was plain gives none of them when the policy declares it later, to any rule that reads them, nor does one that the policy no longer declares.
///
/// Scenario: the policy now declares `front`, `fast`, `nobody`, `checked` and `quick`, as [`declaring`] says. One copy of the bug carries the five tags plain, added before the policy declared them; another carries them declared. The second copy is also judged by a policy that no longer declares the five, and declares the rest. Each time, ada tags `back`, of the group of `front`, and `slow`, whose route differs from that of `fast`, accepts the card, and sets `lint` passed; and the bug's gate is read.
///
/// Expected behavior:
/// - on the bug that carries them plain, and on the one that carries them declared by the policy that no longer declares them, the tag of `back` writes `tag.added` of `back` and that of `slow` of `slow`, each declared; the yes writes `card.accepted`, at no brief; `lint` is set holding up no stage; and the bug is gated, by the board's word for bugs;
/// - on the bug that carries them declared, by the policy that declares them, the tags of `back` and `slow` are refused `tag_conflict`; the yes is refused `not_yours`; `lint` is set holding up landing; and the bug is ungated, by the word of `quick`.
#[test]
fn a_tag_added_while_plain_gives_no_effect_when_it_is_declared_later() {
    let given = declaring();
    let names = ["front", "fast", "nobody", "checked", "quick"];
    let mut dropped = declaring();
    for name in names {
        dropped.tags.remove(&name.parse().unwrap());
    }
    let plain = carrying(&names.map(|name| (name, true)));
    let in_effect = carrying(&names.map(|name| (name, false)));
    let accept = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: None,
    });
    let lint = Command::Check(Check {
        check: "lint".parse().unwrap(),
        subject: Subject::Card,
        state: CheckState::Passed,
        detail: None,
        url: None,
    });
    let met = |card: &Card, given: &Given| {
        (
            decided(card, &tag("back"), &engineer(), given),
            decided(card, &tag("slow"), &engineer(), given),
            decided(card, &accept, &engineer(), given),
            decided(card, &lint, &engineer(), given),
            gate(card, given),
        )
    };

    let met = [
        met(&plain, &given),
        met(&in_effect, &dropped),
        met(&in_effect, &given),
    ];

    let yes = Event::CardAccepted(CardAccepted {
        brief_revision: None,
        cites: None,
    });
    let none = (
        Ok(vec![added("back")]),
        Ok(vec![added("slow")]),
        Ok(vec![yes]),
        Ok(vec![lint_set(Vec::new())]),
        Gate::Gated,
    );
    assert_eq!(
        met,
        [
            none.clone(),
            none,
            (
                Err(Code::TagConflict),
                Err(Code::TagConflict),
                Err(Code::NotYours),
                Ok(vec![lint_set(vec![Stage::Landing])]),
                Gate::Ungated,
            ),
        ]
    );
}

/// A tag that the card carries plain, and that the policy declares now, gains its effects by being added again: the `tag` is judged as that of a new declared tag, against the card's other tags in effect, and writes it declared, with the type that it gives. A tag carried in effect, or carried plain and still undeclared, is on the card already.
///
/// Scenario: the bug carries `front` plain, now of the group `side`; `later` plain, which the policy still does not declare; and `aside` declared. Ada tags `front`, and the line is folded; ada then tags `back`, of the group `side`, on the card that it folds into. Ada's laptop tags `front` on the bug; ada tags `later` and `aside` on it. Ada tags `front` on a copy of the bug that carries `front` plain and `back` in effect; and `quick`, which gives the type bug, on a question that carries `quick` plain.
///
/// Expected behavior:
/// - ada's tag of `front` writes `tag.added` of `front`, declared, and the card that it folds into carries `front` declared;
/// - on that card, the tag of `back` is refused `tag_conflict`;
/// - the laptop's tag of `front` is refused `person_only`, as a declared tag's is;
/// - the tags of `later` and `aside` are refused `duplicate`;
/// - the tag of `front` beside `back` in effect is refused `tag_conflict`;
/// - the tag of `quick` on the question writes `tag.added` of `quick`, declared, and `card.edited` to the type bug.
#[test]
fn a_plain_tag_declared_later_gains_its_effect_by_being_added_again() {
    let given = declaring();
    let bug = carrying(&[("front", true), ("later", true), ("aside", false)]);
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };

    let again = decided(&bug, &tag("front"), &engineer(), &given);
    let folded = again
        .iter()
        .flatten()
        .zip(20_u64..)
        .fold(bug.clone(), |card, (event, seq)| {
            evolve(Some(card), &entry(seq, &engineer(), now(), event)).unwrap()
        });
    let refused = [
        decided(&folded, &tag("back"), &engineer(), &given),
        decided(&bug, &tag("front"), &laptop, &given),
        decided(&bug, &tag("later"), &engineer(), &given),
        decided(&bug, &tag("aside"), &engineer(), &given),
        decided(
            &carrying(&[("front", true), ("back", false)]),
            &tag("front"),
            &engineer(),
            &given,
        ),
    ];
    let question = Card {
        card_type: Some("question".parse().unwrap()),
        ..carrying(&[("quick", true)])
    };
    let typed = decided(&question, &tag("quick"), &engineer(), &given);

    assert_eq!(again, Ok(vec![added("front")]));
    assert_eq!(
        folded.tags.get(&"front".parse().unwrap()),
        Some(&TagAdded {
            name: "front".parse().unwrap(),
            plain: false,
        })
    );
    assert_eq!(
        refused,
        [
            Err(Code::TagConflict),
            Err(Code::PersonOnly),
            Err(Code::Duplicate),
            Err(Code::Duplicate),
            Err(Code::TagConflict),
        ]
    );
    assert_eq!(
        typed,
        Ok(vec![
            added("quick"),
            Event::CardEdited(CardEdited {
                title: None,
                body: None,
                r#type: Some("bug".parse().unwrap()),
                priority: None,
            }),
        ])
    );
}

/// A create writes each of its tags plain where the policy does not declare it, so that such a tag gives the card no effect when the policy declares it later, as one added by `tag` does.
///
/// Scenario: ada creates the card of the tests with `front` while the policy declares no tag, and the lines are folded; ada creates it with `front` again under the policy of [`declaring`], which gives `front` the group `side`, and those lines are folded. Under that policy, ada tags `back`, of the group `side`, on each card.
///
/// Expected behavior:
/// - the first create writes, after `card.created`, `tag.added` of `front`, plain, and its card carries `front` plain;
/// - the second writes, after `card.created`, `tag.added` of `front`, declared;
/// - the tag of `back` is written, declared, on the first card, and refused `tag_conflict` on the second.
#[test]
fn a_create_writes_a_tag_plain_where_the_policy_does_not_declare_it() {
    let create = create_tagged(&["front"]);
    let made = |policy: &Given| {
        let lines = decide(None, &create, &engineer(), policy, now()).unwrap();
        let card = lines
            .iter()
            .zip(1_u64..)
            .fold(None, |card, (line, seq)| {
                evolve(card, &entry(seq, &engineer(), now(), &line.event))
            })
            .unwrap();
        let front = lines.into_iter().nth(1).map(|line| line.event);
        (front, card)
    };
    let (plain_front, plain_card) = made(&given());
    let (declared_front, declared_card) = made(&declaring());

    let backs = [&plain_card, &declared_card]
        .map(|card| decided(card, &tag("back"), &engineer(), &declaring()));

    let front = |plain| TagAdded {
        name: "front".parse().unwrap(),
        plain,
    };
    assert_eq!(
        [plain_front, declared_front],
        [
            Some(Event::TagAdded(front(true))),
            Some(Event::TagAdded(front(false)))
        ]
    );
    assert_eq!(
        plain_card.tags.get(&"front".parse().unwrap()),
        Some(&front(true))
    );
    assert_eq!(backs, [Ok(vec![added("back")]), Err(Code::TagConflict)]);
}

/// An untag is judged by the tag that the card carries: one in effect by its declaration, an engineer's or a setter's and never a laptop's; one carried plain, or no longer declared, as a plain tag, by whoever marks cards, whatever the policy declares of its name now, since removing it changes no effect. A tag that the card does not carry is judged by what the policy declares of its name, and only then refused `no_tag`.
///
/// Scenario: the policy declares `front`, `back` and `aside`, as [`declaring`] says, and no longer declares `gone`. The bug carries `front` plain, added before the policy declared it; `aside` declared; and `gone`, declared when it was added. Ada's laptop and a build's turn, which is no setter, each untag the three; ada untags `aside`. Ada's laptop untags `back`, which the bug does not carry, and `never`, which the policy does not declare and the bug does not carry.
///
/// Expected behavior:
/// - the laptop's and the turn's untags of `front` and of `gone` each write `tag.removed` of the tag;
/// - the laptop's untag of `aside` is refused `person_only`, and the turn's `not_yours`;
/// - ada's untag of `aside` writes `tag.removed` of `aside`;
/// - the laptop's untag of `back` is refused `person_only`, as a declared tag's is, and its untag of `never` `no_tag`.
#[test]
fn an_untag_is_judged_by_the_tag_that_the_card_carries() {
    let given = declaring();
    let bug = carrying(&[("front", true), ("aside", false), ("gone", false)]);
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let build = turn(Kind::Build, Attempt::Live);
    let untag = |name: &str| {
        Command::Untag(Untag {
            name: name.parse().unwrap(),
        })
    };
    let removed = |name: &str| {
        Ok(vec![Event::TagRemoved(TagRemoved {
            name: name.parse().unwrap(),
        })])
    };

    let met = [&laptop, &build].map(|caller| {
        ["front", "gone", "aside"].map(|name| decided(&bug, &untag(name), caller, &given))
    });
    let by_ada = decided(&bug, &untag("aside"), &engineer(), &given);
    let not_carried = ["back", "never"].map(|name| decided(&bug, &untag(name), &laptop, &given));

    assert_eq!(
        met,
        [
            [removed("front"), removed("gone"), Err(Code::PersonOnly)],
            [removed("front"), removed("gone"), Err(Code::NotYours)],
        ]
    );
    assert_eq!(by_ada, removed("aside"));
    assert_eq!(not_carried, [Err(Code::PersonOnly), Err(Code::NoTag)]);
}

/// Returns a tag of the group `side` that gives each of `route`, `type`, `accept` and `runner` the value of [`two_values`] that `pick` takes of its two tags.
fn every_key(pick: fn((&'static str, Declared, Declared)) -> Declared) -> Declared {
    let [route, typed, accept, runner] = two_values().map(pick);
    Declared {
        group: Some("side".parse().unwrap()),
        route: route.route,
        card_type: typed.card_type,
        acceptance: accept.acceptance,
        runner: runner.runner,
        ..declared()
    }
}

/// One judgement says whether a card may carry two declared tags: it gives every key that they disagree over, empty where a card may carry both. It reads both alike, finds each key that both give two values of, two keys as well as one, and a tag that says nothing of an effect disagrees with none over it.
///
/// Scenario: for each of `route`, `type`, `accept` and `runner`, two declared tags give it two values, as the tests of law 7 build them, and each is judged beside the other, beside itself and beside a tag that declares nothing. Two tags of the group `side` are judged, and one of `side` beside one of `other`. Two tags of the group `channel` are judged as the first pair of the sample that `policy check` publishes: `manual` lets an engineer accept, and `night` lets its creator ada accept and gives a route, a type and a runner that `manual` says nothing of; then two tags that give the type bug, one saying that it waits for a yes and the other that it does not; then two tags that differ in every key; then a tag that routes to ada and gives the type bug beside one that routes to ada and says nothing of a type.
///
/// Expected behavior:
/// - each pair of two values disagrees over its key alone, whichever is judged first; a tag beside itself, and beside a tag that declares nothing, disagrees over nothing;
/// - the two tags of `side` disagree over `group`, and those of `side` and `other` over nothing;
/// - `manual` and `night` disagree over `group` and `accept`, and over nothing that one of them says nothing of; the two tags of the type bug over `type`, since a type is given with its word on the gate;
/// - the two tags that differ in every key disagree over `group`, `route`, `type`, `accept` and `runner`;
/// - the tag that gives a type beside the one that says nothing of it disagrees over nothing.
#[test]
fn two_declared_tags_disagree_over_every_key_that_they_give_two_values_of() {
    let values: Vec<_> = two_values()
        .into_iter()
        .map(|(_, one, two)| {
            [
                disagreement(&one, &two),
                disagreement(&two, &one),
                disagreement(&one, &one),
                disagreement(&one, &declared()),
            ]
        })
        .collect();
    let of = |group: &str| Declared {
        group: Some(group.parse().unwrap()),
        ..declared()
    };
    let [route, typed, _, _] = two_values();
    let manual = Declared {
        acceptance: Some(Acceptance::Engineer),
        ..of("channel")
    };
    let night = Declared {
        group: Some("channel".parse().unwrap()),
        ..every_key(|(_, one, _)| one)
    };
    let gated = |waits| Declared {
        card_type: Some(TagType {
            is: "bug".parse().unwrap(),
            gated: Some(waits),
        }),
        ..declared()
    };
    let silent = Declared {
        card_type: None,
        ..route.1.clone()
    };
    let routed_and_typed = Declared {
        card_type: typed.1.card_type.clone(),
        ..route.1.clone()
    };
    let pairs = [
        disagreement(&of("side"), &of("side")),
        disagreement(&of("side"), &of("other")),
        disagreement(&manual, &night),
        disagreement(&gated(true), &gated(false)),
        disagreement(&every_key(|(_, one, _)| one), &every_key(|(_, _, two)| two)),
        disagreement(&routed_and_typed, &silent),
    ];

    let over = |keys: &[Over]| keys.iter().copied().collect::<BTreeSet<_>>();
    let none = over(&[]);
    assert_eq!(
        values,
        [Over::Route, Over::Type, Over::Accept, Over::Runner].map(|key| [
            over(&[key]),
            over(&[key]),
            none.clone(),
            none.clone()
        ])
    );
    assert_eq!(
        pairs,
        [
            over(&[Over::Group]),
            none.clone(),
            over(&[Over::Group, Over::Accept]),
            over(&[Over::Type]),
            over(&[
                Over::Group,
                Over::Route,
                Over::Type,
                Over::Accept,
                Over::Runner
            ]),
            none,
        ]
    );
}
