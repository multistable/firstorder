// SPDX-License-Identifier: Apache-2.0
//! The caller, the door that an entry writes of it, and the credentials that a laptop calls with.

use firstorder_wire::Credentials;
use firstorder_wire::access::{Caller, Connector, Kind, Role, Surface, Turn};
use firstorder_wire::board::{ActorId, CardId, Via};

/// Returns the actor whose id is `last` in its final group.
fn actor(last: &str) -> ActorId {
    format!("6f9619ff-8b86-4011-b42d-{last:0>12}")
        .parse()
        .unwrap()
}

/// Each sort of caller comes through one door, and an entry names the person for whom a laptop or a connector acts.
///
/// Scenario: a caller of each sort, a person on the page and at the command line, a laptop, a turn, an extension, each connector and the platform, each with its own actor, gives its door and its actor.
///
/// Expected behavior:
/// - the doors are, in order, `page`, `cli`, `laptop`, `turn`, `extension`, `linear`, `slack` and `engine`;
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
            live: true,
        }),
        Caller::Extension { actor: actor("5") },
        Caller::Connector {
            connector: Connector::Linear,
            actor: actor("6"),
            role: Role::Guest,
        },
        Caller::Connector {
            connector: Connector::Slack,
            actor: actor("7"),
            role: Role::Engineer,
        },
        Caller::Platform { actor: actor("8") },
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
            Via::Linear,
            Via::Slack,
            Via::Engine,
        ]
    );
    let expected: Vec<ActorId> = (1..=8).map(|n| actor(&n.to_string())).collect();
    assert_eq!(actors, expected.iter().collect::<Vec<_>>());
}

/// The `Debug` of credentials writes the server's address, and nothing of the token, so that no value printed for a person or a test shows it.
///
/// Scenario: credentials of an invented server's address and an invented token are written by `Debug`, plainly and in its alternate form.
///
/// Expected behavior:
/// - each holds the address;
/// - neither holds the token, nor its 43 characters after its kind.
#[test]
fn the_debug_of_credentials_writes_the_address_alone() {
    let secret = "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCdE";
    let credentials = Credentials {
        url: "http://127.0.0.1:7171".to_owned(),
        token: format!("fo_laptop_{secret}"),
    };

    let written = [format!("{credentials:?}"), format!("{credentials:#?}")];

    for text in written {
        assert!(text.contains("http://127.0.0.1:7171"), "{text}");
        assert!(!text.contains(secret), "{text}");
        assert!(!text.contains("fo_laptop_"), "{text}");
    }
}
