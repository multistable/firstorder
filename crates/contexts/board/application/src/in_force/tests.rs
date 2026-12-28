// SPDX-License-Identifier: Apache-2.0
//! What the policy in force gives: a declared tag's hold, as the policy writes it, each person's role with an owner's for each admin, the first owner, and the round robin's engineers. Held here since a caller reads the policy in force through `judging`, which needs access's store beside the board's, and this crate's tests can make no store of access's.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use access_application::{Email, roles};
use board_domain::{decide, evolve};
use board_ports::Facts;
use wire::Sample;
use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, CardId, Command, Create, PolicyNumber};
use wire::log::Entry;
use wire::policy::{Boards, Hold, People, Person, Policy, Stops, Tag};

use super::{engineers, first_owner, judging_of, one};
use crate::judging::Judging;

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
    People { person }
}

/// Returns the judging that a policy whose people are `people` gives, with the actors `actors` and the admins numbered `admins`, in that order.
fn judged_by(people: People, actors: &BTreeMap<Email, ActorId>, admins: &[u128]) -> Judging {
    let policy = Policy {
        people,
        ..Policy::samples().remove(0)
    };
    let admins: Vec<ActorId> = admins.iter().copied().map(ActorId::numbered).collect();
    judging_of(PolicyNumber::new(NonZeroU32::MIN), &policy, actors, &admins)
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
        first_owner(&people, &with_owners, &[]),
        Some(ActorId::numbered(3))
    );
    assert_eq!(first_owner(&people, &BTreeMap::from([engineer]), &[]), None);
}

/// Where no owner of the policy has an actor, `direct` is the first admin's, in the order that they come in and never in that of their ids; and an admin takes it from no owner who has one.
///
/// Scenario: the policy lists the owner `owner@example.com` alone; the admins are the actors 5 and 4, in that order. The owner has no actor; then they have the actor 6.
///
/// Expected behavior:
/// - of the first, it is the actor 5;
/// - of the second, the actor 6.
#[test]
fn direct_is_the_first_admins_where_no_owner_has_an_actor() {
    let people = people(vec![person("owner@example.com", Role::Owner)]);
    let with_owner = BTreeMap::from([actor("owner@example.com", 6)]);

    let given = [BTreeMap::new(), with_owner]
        .map(|actors| judged_by(people.clone(), &actors, &[5, 4]).first_owner);

    assert_eq!(given, [5, 6].map(|n| Some(ActorId::numbered(n))));
}

/// An admin has an owner's role whatever the policy says of them, or where it does not list them, and everyone else the role that it gives them; and an admin whom it lists as an engineer stays in the round robin.
///
/// Scenario: the policy lists a guest, an engineer and two reporters, who have the actors 1 to 4. The admins are the actors 1, 2 and 3, and the actor 5, whom it does not list.
///
/// Expected behavior:
/// - the actors 1, 2, 3 and 5 have an owner's role, and the actor 4 a reporter's;
/// - the round robin's one engineer is the actor 2.
#[test]
fn an_admin_has_an_owners_role_whatever_the_policy_says() {
    let people = people(vec![
        person("guest@example.com", Role::Guest),
        person("engineer@example.com", Role::Engineer),
        person("reporter@example.com", Role::Reporter),
        person("other@example.com", Role::Reporter),
    ]);
    let actors = BTreeMap::from([
        actor("guest@example.com", 1),
        actor("engineer@example.com", 2),
        actor("reporter@example.com", 3),
        actor("other@example.com", 4),
    ]);

    let judging = judged_by(people, &actors, &[1, 2, 3, 5]);
    let listed: Vec<ActorId> = judging
        .engineers
        .iter()
        .map(|engineer| engineer.actor)
        .collect();

    let owner = |n| (ActorId::numbered(n), Role::Owner);
    let reporter = (ActorId::numbered(4), Role::Reporter);
    assert_eq!(
        judging.roles,
        BTreeMap::from([owner(1), owner(2), owner(3), reporter, owner(5)])
    );
    assert_eq!(listed, [ActorId::numbered(2)]);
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

    assert_eq!(first_owner(&people, &both, &[]), Some(ActorId::numbered(2)));
    assert_eq!(first_owner(&people, &BTreeMap::from([ana]), &[]), None);
}

/// Returns the engineer that each of the cards numbered 1 to `last` is given as the actor `asker`, an engineer, creates it, under a policy whose people are `people`, with the actors `actors`. Each card is of the one type of the sample's board that waits for no yes, so that its create asks the round robin.
fn engineers_given(
    people: &People,
    actors: &BTreeMap<Email, ActorId>,
    asker: ActorId,
    last: u32,
) -> Vec<Option<ActorId>> {
    let board = Boards::samples().remove(0).board.remove(0);
    let judging = Judging {
        policy: PolicyNumber::new(NonZeroU32::MIN),
        boards: vec![board.clone()],
        tags: BTreeMap::new(),
        engineers: engineers(people, actors),
        roles: roles(people, actors),
        first_owner: first_owner(people, actors, &[]),
    };
    let caller = Caller::Person {
        actor: asker,
        role: Role::Engineer,
        surface: Surface::Page,
    };
    let line = Entry::samples().remove(0);
    (1..=last)
        .map(|n| {
            let create = Command::Create(Create {
                id: CardId::numbered(n.into()),
                title: format!("The card {n}"),
                body: None,
                r#type: Some("question".parse().unwrap()),
                priority: None,
                tags: Vec::new(),
                board: None,
                from: None,
                take: None,
                channel: None,
            });
            let facts = Facts {
                today: BTreeMap::new(),
                from_reporter: None,
                cause: None,
            };
            let given = judging.given(&board, NonZeroU32::new(n).unwrap(), facts, None);
            let event = decide(None, &create, &caller, &given, line.at)
                .unwrap()
                .remove(0)
                .event;
            let created = Entry {
                event,
                ..line.clone()
            };
            evolve(None, &created).unwrap().engineer
        })
        .collect()
}

/// A person whom `people.toml` lists twice as an engineer stands in the round robin once, at their first line, so that they are given no more cards than another.
///
/// Scenario: the policy lists `ana@example.com`, `bo@example.com` and `Ana@example.com`, each as an engineer. Ana has the actor 1 and Bo the actor 2. Bo creates the cards 1 to 6, of a type that waits for no yes.
///
/// Expected behavior:
/// - the cards go to Bo and to Ana in turn, three to each: the card 1 to the second of two, Bo, and the card 2 to the first, Ana.
#[test]
fn a_person_listed_twice_as_an_engineer_stands_once_in_the_round_robin() {
    let people = people(vec![
        person("ana@example.com", Role::Engineer),
        person("bo@example.com", Role::Engineer),
        person("Ana@example.com", Role::Engineer),
    ]);
    let (ana, bo) = (ActorId::numbered(1), ActorId::numbered(2));
    let actors = BTreeMap::from([actor("ana@example.com", 1), actor("bo@example.com", 2)]);

    let given = engineers_given(&people, &actors, bo, 6);

    assert_eq!(given, [bo, ana, bo, ana, bo, ana].map(Some));
}

/// A person whom `people.toml` lists twice stands in the round robin only where their first line says that they are an engineer, since that line gives them their role.
///
/// Scenario: the policy lists `ana@example.com` as a guest, `bo@example.com` as an engineer, `Ana@example.com` as an engineer, and `bo@example.com` as a guest. Ana has the actor 1 and Bo the actor 2. Bo creates the cards 1 and 2, of a type that waits for no yes.
///
/// Expected behavior:
/// - both cards go to Bo, whom a later line calls a guest, and none to Ana, whom a later line calls an engineer.
#[test]
fn a_person_whose_first_line_is_no_engineers_stands_in_no_round_robin() {
    let people = people(vec![
        person("ana@example.com", Role::Guest),
        person("bo@example.com", Role::Engineer),
        person("Ana@example.com", Role::Engineer),
        person("bo@example.com", Role::Guest),
    ]);
    let bo = ActorId::numbered(2);
    let actors = BTreeMap::from([actor("ana@example.com", 1), actor("bo@example.com", 2)]);

    let given = engineers_given(&people, &actors, bo, 2);

    assert_eq!(given, [bo, bo].map(Some));
}
