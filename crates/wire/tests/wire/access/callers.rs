// SPDX-License-Identifier: Apache-2.0
//! The sorts of caller, each with its actor and the door that an entry writes of it, and the word by which a caller is told their own.

use firstorder_wire::access::{Caller, CallerSort, Connector, Kind, Role, Surface, Turn};
use firstorder_wire::board::{ActorId, CardId, Via};
use serde_json::json;

use super::actor;

/// Each sort of caller comes through one door, and an entry names the person for whom a laptop or a connector acts.
///
/// Scenario: a caller of each sort, a person on the page and at the command line, a laptop, a turn, an extension, an automation, each connector and the platform, each with its own actor, gives its door and its actor.
///
/// Expected behavior:
/// - the doors are, in order, `page`, `cli`, `laptop`, `turn`, `extension`, `automation`, `linear`, `slack` and `engine`;
/// - each caller gives its own actor, the person's for the laptop and the connectors.
#[test]
fn each_sort_of_caller_comes_through_one_door() {
    let card: CardId = "6f9619ff-8b86-4011-b42d-00c04fc964ff".parse().unwrap();
    let callers = [
        Caller::Person {
            actor: actor("1"),
            role: Role::Engineer,
            surface: Surface::Page,
        },
        Caller::Person {
            actor: actor("2"),
            role: Role::Reporter,
            surface: Surface::CommandLine,
        },
        Caller::Laptop {
            actor: actor("3"),
            role: Role::Owner,
        },
        Caller::Turn(Turn {
            actor: actor("4"),
            kind: Kind::Build,
            card,
            number: firstorder_wire::flow::TurnNumber::FIRST,
            live: true,
        }),
        Caller::Extension { actor: actor("5") },
        Caller::Automation { actor: actor("6") },
        Caller::Connector {
            connector: Connector::Linear,
            actor: actor("7"),
            role: Role::Guest,
        },
        Caller::Connector {
            connector: Connector::Slack,
            actor: actor("8"),
            role: Role::Engineer,
        },
        Caller::Platform { actor: actor("9") },
    ];

    let doors: Vec<Via> = callers.iter().map(Caller::via).collect();
    let actors: Vec<&ActorId> = callers.iter().map(Caller::actor).collect();

    assert_eq!(
        doors,
        [
            Via::Page,
            Via::Cli,
            Via::Laptop,
            Via::Turn,
            Via::Extension,
            Via::Automation,
            Via::Linear,
            Via::Slack,
            Via::Engine,
        ]
    );
    let expected: Vec<ActorId> = (1..=9).map(|n| actor(&n.to_string())).collect();
    assert_eq!(actors, expected.iter().collect::<Vec<_>>());
}

/// A caller is told their sort by the word with which a line of the log says the door of such a caller, so that the two words, each written by hand, say one thing.
///
/// Scenario: each sort that a caller may be told is written beside the door of that caller.
///
/// Expected behavior:
/// - a person at a page, a laptop and an automation are each written as their door is.
#[test]
fn a_caller_is_told_their_sort_by_the_word_of_their_door() {
    let sorts = [CallerSort::Page, CallerSort::Laptop, CallerSort::Automation];

    let doors = sorts.map(|sort| match sort {
        CallerSort::Page => Via::Page,
        CallerSort::Laptop => Via::Laptop,
        CallerSort::Automation => Via::Automation,
    });

    assert_eq!(sorts.map(|sort| json!(sort)), doors.map(|door| json!(door)));
}
