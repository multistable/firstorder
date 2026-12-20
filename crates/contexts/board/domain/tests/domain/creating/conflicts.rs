// SPDX-License-Identifier: Apache-2.0
//! What a `tag_conflict` refusal says, at `create` and at `tag`: the first key that two declared tags disagree over, and which tag it names.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use firstorder_board_domain::{
    Acceptance, Card, Declared, Given, Route, TagType, decide, disagreement,
};
use wire::Code;
use wire::board::{ActorId, Command, Tag, TagAdded};
use wire::policy::{Over, Runner};

use super::create_tagged;
use crate::fixtures::{ada, bug, declared, engineer, given, grace, now};

/// Returns a declared tag that routes to `lead`, with `cap` cards a day where one is given.
fn route(lead: ActorId, cap: Option<u32>) -> Declared {
    Declared {
        route: Some(Route {
            lead,
            cap_per_day: cap.and_then(NonZeroU32::new),
        }),
        ..declared()
    }
}

/// Returns a declared tag of the group `group`.
fn of(group: &str) -> Declared {
    Declared {
        group: Some(group.parse().unwrap()),
        ..declared()
    }
}

/// Returns the bug, carrying each of `names` in effect.
fn carrying(names: &[&str]) -> Card {
    let mut card = bug().0;
    for name in names {
        let name: wire::board::TagName = name.parse().unwrap();
        card.tags
            .insert(name.clone(), TagAdded { name, plain: false });
    }
    card
}

/// Returns an engineer's tag of `name`.
fn tag(name: &str) -> Command {
    Command::Tag(Tag {
        name: name.parse().unwrap(),
    })
}

/// Returns the code and the sentence of the refusal that an engineer's `command` meets on `card`, or as a create where there is none, with the facts `given`.
fn refusal(card: Option<&Card>, command: &Command, given: &Given) -> (Code, String) {
    let refused = decide(card, command, &engineer(), given, now()).unwrap_err();
    (refused.code(), refused.to_string())
}

/// A `tag_conflict` refusal names the first key that the two tags disagree over, at `create` and at `tag` alike: the group's sentence where they are of one group, whatever else they disagree over, and else the sentence of the one value.
///
/// Scenario: `channel:manual` and `channel:night` are the first pair of the sample that `policy check` publishes: both of the group `channel`, the first letting an engineer accept, the second letting its creator ada accept and giving a route, a type and a runner. `one` routes to ada and `two` to grace. An engineer creates a card with each pair, and tags a bug that carries the first of each pair with the second.
///
/// Expected behavior:
/// - the create with `channel:manual` and `channel:night` is refused `tag_conflict`: "The tags `channel:manual` and `channel:night` are both of the group `channel`, and a card carries one at most.";
/// - the tag of `channel:night` is refused `tag_conflict`: "The card carries `channel:manual`, of the same group `channel`, and a card carries one tag of a group at most: untag it first.";
/// - the create with `one` and `two` is refused `tag_conflict`: "The tags `one` and `two` give two values of `route`, and a card takes one.";
/// - the tag of `two` is refused `tag_conflict`: "The card carries `one`, whose `route` differs from that of `two`, and a card takes one `route`: untag it first."
#[test]
fn a_tag_conflict_names_the_first_key_at_create_and_at_tag() {
    let mut given = given();
    let manual = Declared {
        acceptance: Some(Acceptance::Engineer),
        ..of("channel")
    };
    let night = Declared {
        card_type: Some(TagType {
            is: "bug".parse().unwrap(),
            gated: Some(false),
        }),
        acceptance: Some(Acceptance::Creator(vec![ada()])),
        runner: Some(Runner {
            model: Some("a-model".to_owned()),
            fallback: None,
            effort: None,
            steps: None,
            fake: true,
            runs_as: None,
        }),
        route: route(ada(), Some(5)).route,
        ..of("channel")
    };
    for (name, declared) in [
        ("channel:manual", manual),
        ("channel:night", night),
        ("one", route(ada(), None)),
        ("two", route(grace(), None)),
    ] {
        given.tags.insert(name.parse().unwrap(), declared);
    }

    let met = [("channel:manual", "channel:night"), ("one", "two")].map(|(first, second)| {
        [
            refusal(None, &create_tagged(&[first, second]), &given),
            refusal(Some(&carrying(&[first])), &tag(second), &given),
        ]
    });

    let conflict = |sentence: &str| (Code::TagConflict, sentence.to_owned());
    assert_eq!(
        met,
        [
            [
                conflict(
                    "The tags `channel:manual` and `channel:night` are both of the group `channel`, and a card carries one at most."
                ),
                conflict(
                    "The card carries `channel:manual`, of the same group `channel`, and a card carries one tag of a group at most: untag it first."
                ),
            ],
            [
                conflict(
                    "The tags `one` and `two` give two values of `route`, and a card takes one."
                ),
                conflict(
                    "The card carries `one`, whose `route` differs from that of `two`, and a card takes one `route`: untag it first."
                ),
            ],
        ]
    );
}

/// A tag that disagrees with two tags, one by their group and the other by a value, is refused naming the first of them: at `tag`, the first carried tag by name; at `create`, the first named before it. Each is told by its own key.
///
/// Scenario: `mid` is of the group `side` and routes to ada. In one policy `aaa` routes to grace and `zzz` is of `side`; in the other `aaa` is of `side` and `zzz` routes to grace. In each, an engineer tags a bug that carries `aaa` and `zzz` with `mid`, and creates a card with `aaa`, `zzz` and `mid`.
///
/// Expected behavior:
/// - where `aaa` routes to grace, the tag is refused naming `aaa` by its route: "The card carries `aaa`, whose `route` differs from that of `mid`, and a card takes one `route`: untag it first.", and the create "The tags `aaa` and `mid` give two values of `route`, and a card takes one.";
/// - where `aaa` is of `side`, the tag is refused naming `aaa` by its group: "The card carries `aaa`, of the same group `side`, and a card carries one tag of a group at most: untag it first.", and the create "The tags `aaa` and `mid` are both of the group `side`, and a card carries one at most."
#[test]
fn a_tag_that_meets_two_tags_names_the_first() {
    let mid = Declared {
        route: route(ada(), None).route,
        ..of("side")
    };
    let met = [
        (route(grace(), None), of("side")),
        (of("side"), route(grace(), None)),
    ]
    .map(|(aaa, zzz)| {
        let mut given = given();
        for (name, declared) in [("aaa", aaa), ("zzz", zzz), ("mid", mid.clone())] {
            given.tags.insert(name.parse().unwrap(), declared);
        }
        [
            refusal(Some(&carrying(&["aaa", "zzz"])), &tag("mid"), &given).1,
            refusal(None, &create_tagged(&["aaa", "zzz", "mid"]), &given).1,
        ]
    });

    assert_eq!(
        met,
        [
            [
                "The card carries `aaa`, whose `route` differs from that of `mid`, and a card takes one `route`: untag it first.",
                "The tags `aaa` and `mid` give two values of `route`, and a card takes one.",
            ],
            [
                "The card carries `aaa`, of the same group `side`, and a card carries one tag of a group at most: untag it first.",
                "The tags `aaa` and `mid` are both of the group `side`, and a card carries one at most.",
            ],
        ]
    );
}

/// Two routes to one lead disagree where they bring cards at two caps a day, since a route's value holds its cap.
///
/// Scenario: `five` routes to ada with a cap of five cards a day, `six` to ada with a cap of six, and `free` to ada with no cap. Each pair is judged, and an engineer tags a bug that carries `five` with `six`.
///
/// Expected behavior:
/// - `five` and `six` disagree over `route`, as do `five` and `free`; `five` beside itself disagrees over nothing;
/// - the tag of `six` is refused `tag_conflict`: "The card carries `five`, whose `route` differs from that of `six`, and a card takes one `route`: untag it first."
#[test]
fn two_routes_to_one_lead_disagree_over_their_caps() {
    let [five, six, free] = [Some(5), Some(6), None].map(|cap| route(ada(), cap));
    let mut given = given();
    given.tags.insert("five".parse().unwrap(), five.clone());
    given.tags.insert("six".parse().unwrap(), six.clone());

    let judged = [
        disagreement(&five, &six),
        disagreement(&five, &free),
        disagreement(&five, &five),
    ];
    let tagged = refusal(Some(&carrying(&["five"])), &tag("six"), &given);

    let route = BTreeSet::from([Over::Route]);
    assert_eq!(judged, [route.clone(), route, BTreeSet::new()]);
    assert_eq!(
        tagged,
        (
            Code::TagConflict,
            "The card carries `five`, whose `route` differs from that of `six`, and a card takes one `route`: untag it first.".to_owned()
        )
    );
}
