// SPDX-License-Identifier: Apache-2.0
//! What the policy in force gives: a declared tag's hold, as the policy writes it, and its first owner who has an actor. Held here since a caller reads the policy in force through `judging`, which needs access's store beside the board's, and this crate's tests can make no store of access's.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use access_application::Email;
use wire::access::Role;
use wire::board::ActorId;
use wire::policy::{Hold, People, Person, Reminders, Stops, Tag, Weekday, Working};

use super::{first_owner, one};

/// Returns a declared tag of the policy that means `means`, whose hold is `hold`, and that gives no other effect.
fn tag(means: &str, hold: Option<Hold>) -> Tag {
    Tag {
        means: means.to_owned(),
        group: None,
        set_by: Vec::new(),
        route: None,
        card_type: None,
        accept: None,
        hold,
        runner: None,
        scope: None,
        require: Vec::new(),
    }
}

/// A declared tag carries its hold as the policy writes it, and a tag that stops nothing carries none.
///
/// Scenario: the policy declares four tags, no person of it having an actor: one that stops turns, one that stops writes, one that stops landing, and one that stops nothing.
///
/// Expected behavior:
/// - the first holds turns, the second writes and the third landing;
/// - the fourth holds nothing.
#[test]
fn a_declared_tag_carries_its_hold_as_the_policy_writes_it() {
    let hold = |what| Some(Hold { what });
    let written = [
        tag("Paused.", hold(Stops::Turns)),
        tag("Frozen.", hold(Stops::Writes)),
        tag("Parked.", hold(Stops::Landing)),
        tag("Plain.", None),
    ];

    let carried = written.map(|written| one(&written, &BTreeMap::new()).hold);

    assert_eq!(
        carried,
        [
            hold(Stops::Turns),
            hold(Stops::Writes),
            hold(Stops::Landing),
            None
        ]
    );
}

/// Returns a person of the policy whose address is `email` and whose role is `role`.
fn person(email: &str, role: Role) -> Person {
    Person {
        email: email.parse().unwrap(),
        name: email.to_owned(),
        role,
        github: None,
        slack: None,
        linear: None,
    }
}

/// Returns the policy's people, who are `person`, in its order.
fn people(person: Vec<Person>) -> People {
    People {
        person,
        working: Working {
            days: vec![Weekday::Monday],
            zone: "Europe/London".to_owned(),
        },
        reminders: Reminders {
            unseen_after_hours: NonZeroU32::MIN,
        },
    }
}

/// Returns the address `email` as access keeps it, with the actor numbered `n` that it keeps for it.
fn actor(email: &str, n: u128) -> (Email, ActorId) {
    (Email::read(&email.parse().unwrap()), ActorId::numbered(n))
}

/// The first owner is the first person whom `people.toml` lists as an owner and who has an actor, in its order, never in the order of their ids; and no one where no owner has an actor.
///
/// Scenario: the policy lists an engineer, then the owners `away@example.com`, `first@example.com` and `second@example.com`. The engineer has the actor 1, the second owner 2 and the first 3, and `away@example.com` has none; then only the engineer has one.
///
/// Expected behavior:
/// - of the first, it is the actor 3, though the actor 2 is an owner too;
/// - of the second, there is none.
#[test]
fn direct_is_owned_by_the_first_owner_who_has_an_actor() {
    let people = people(vec![
        person("engineer@example.com", Role::Engineer),
        person("away@example.com", Role::Owner),
        person("first@example.com", Role::Owner),
        person("second@example.com", Role::Owner),
    ]);
    let engineer = actor("engineer@example.com", 1);
    let with_owners = BTreeMap::from([
        engineer.clone(),
        actor("second@example.com", 2),
        actor("first@example.com", 3),
    ]);

    assert_eq!(
        first_owner(&people, &with_owners),
        Some(ActorId::numbered(3))
    );
    assert_eq!(first_owner(&people, &BTreeMap::from([engineer])), None);
}

/// A person whom `people.toml` lists twice is the first owner only where their first line says that they are an owner, since that line gives them their role: whoever owns `direct` may own a card.
///
/// Scenario: the policy lists `ana@example.com` as a guest, `bo@example.com` as an owner, `Ana@example.com` as an owner, and `bo@example.com` as a guest. Each has an actor, 1 and 2; then only the first has one.
///
/// Expected behavior:
/// - of both, it is the actor 2, whom a later line calls a guest;
/// - of the first alone, there is none, though a later line calls them an owner.
#[test]
fn a_guest_whom_a_later_line_calls_an_owner_is_no_first_owner() {
    let people = people(vec![
        person("ana@example.com", Role::Guest),
        person("bo@example.com", Role::Owner),
        person("Ana@example.com", Role::Owner),
        person("bo@example.com", Role::Guest),
    ]);
    let ana = actor("ana@example.com", 1);
    let both = BTreeMap::from([ana.clone(), actor("bo@example.com", 2)]);

    assert_eq!(first_owner(&people, &both), Some(ActorId::numbered(2)));
    assert_eq!(first_owner(&people, &BTreeMap::from([ana])), None);
}
