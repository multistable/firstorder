// SPDX-License-Identifier: Apache-2.0
//! What the policy in force gives: a declared tag's hold, as the policy writes it, each person's role with an owner's for each admin, and as the policy alone gives it, their name, the first owner, the round robin's engineers and so whom a card may be assigned to, what each kind of a turn may read, and whether it names a repository. Held here since a caller reads the policy in force through `judging`, which needs access's store beside the board's, and this crate's tests can make no store of access's.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use access_application::Email;
use board_domain::{Engineer, MayRead, Presence, decide, evolve};
use board_ports::Facts;
use wire::access::{Caller, Classification, Role, Surface};
use wire::board::{ActorId, Assign, Command, PolicyNumber};
use wire::log::Entry;
use wire::policy::{Hold, Kinds, People, Person, Policy, Repositories, Stops, Tag};
use wire::{Code, Open, Sample};

use super::{first_owner, judging_of, one};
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
/// - what the policy's list alone gives is the role that it writes of each of the actors 1 to 4, and none of the actor 5;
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
    let engineers: Vec<ActorId> = judging
        .engineers
        .iter()
        .map(|engineer| engineer.actor)
        .collect();

    let written = [Role::Guest, Role::Engineer, Role::Reporter, Role::Reporter];
    assert_eq!(
        judging.listed,
        (1..).map(ActorId::numbered).zip(written).collect()
    );
    let owner = |n| (ActorId::numbered(n), Role::Owner);
    let reporter = (ActorId::numbered(4), Role::Reporter);
    assert_eq!(
        judging.roles,
        BTreeMap::from([owner(1), owner(2), owner(3), reporter, owner(5)])
    );
    assert_eq!(engineers, [ActorId::numbered(2)]);
}

/// A person is named, by their actor, as the policy writes their name, and nobody else has a name.
///
/// Scenario: the policy lists Ana, who has the actor 2, and Bo, who has none; the actor 1 is an admin whom it does not list.
///
/// Expected behavior:
/// - the one name is Ana's, by the actor 2, and it is not her address.
#[test]
fn a_person_is_named_by_their_actor_as_the_policy_writes_it() {
    let called = |email, name: &str| Person {
        name: name.to_owned(),
        ..person(email, Role::Engineer)
    };
    let people = people(vec![
        called("ana@example.com", "Ana"),
        called("bo@example.com", "Bo"),
    ]);
    let actors = BTreeMap::from([actor("ana@example.com", 2)]);

    let judging = judged_by(people, &actors, &[1]);

    assert_eq!(
        judging.names,
        BTreeMap::from([(ActorId::numbered(2), "Ana".to_owned())])
    );
}

/// The round robin's engineers are the people whom `people.toml` lists as engineers and who have an actor, in its order, never in the order of their ids, and each of them is present.
///
/// Scenario: the policy lists the engineer `ana@example.com`, an owner, and the engineers `away@example.com` and `bo@example.com`. Ana has the actor 3, the owner 2 and Bo 1, and `away@example.com` has none.
///
/// Expected behavior:
/// - they are the actor 3 and then the actor 1, both present.
#[test]
fn the_round_robins_engineers_come_in_the_policys_order() {
    let people = people(vec![
        person("ana@example.com", Role::Engineer),
        person("owner@example.com", Role::Owner),
        person("away@example.com", Role::Engineer),
        person("bo@example.com", Role::Engineer),
    ]);
    let actors = BTreeMap::from([
        actor("ana@example.com", 3),
        actor("owner@example.com", 2),
        actor("bo@example.com", 1),
    ]);

    let judging = judged_by(people, &actors, &[]);

    assert_eq!(judging.engineers, [present(3), present(1)]);
}

/// Returns the engineer who is the actor numbered `n`, present.
fn present(n: u128) -> Engineer {
    Engineer {
        actor: ActorId::numbered(n),
        presence: Presence::Present,
    }
}

/// Where no engineer of the policy has an actor, the owner of `direct`, an admin of the organisation, stands in the round robin alone, so that a card which waits on its engineer has somebody to wait for; and an engineer who has an actor takes the place from them.
///
/// Scenario: the policy lists an engineer and an owner, and the admins are the actors 5 and 4, in that order. Neither person has an actor; then the owner has the actor 6; and then the engineer has the actor 7 too. Last, neither has one, and nobody is an admin.
///
/// Expected behavior:
/// - of the first, the one engineer is the actor 5, present;
/// - of the second, the actor 6, present;
/// - of the third, the actor 7, present;
/// - of the last, there is none.
#[test]
fn an_admin_stands_in_the_round_robin_where_no_engineer_has_an_actor() {
    let people = people(vec![
        person("engineer@example.com", Role::Engineer),
        person("owner@example.com", Role::Owner),
    ]);
    let owner = actor("owner@example.com", 6);
    let both = BTreeMap::from([actor("engineer@example.com", 7), owner.clone()]);
    let given = [
        (BTreeMap::new(), &[5, 4][..]),
        (BTreeMap::from([owner]), &[5, 4]),
        (both, &[5, 4]),
        (BTreeMap::new(), &[]),
    ];

    let engineers =
        given.map(|(actors, admins)| judged_by(people.clone(), &actors, admins).engineers);

    assert_eq!(
        engineers,
        [
            vec![present(5)],
            vec![present(6)],
            vec![present(7)],
            Vec::new()
        ]
    );
}

/// Returns the code that an admin, the actor numbered 5, is refused with who assigns a card to the actor numbered `n` under `judging`, or none where it is written.
fn assigned_to(judging: &Judging, n: u128) -> Option<Open<Code>> {
    let created = Entry::samples()
        .into_iter()
        .find(|entry| entry.event.kind() == "card.created")
        .unwrap();
    let card = evolve(None, &created).unwrap();
    let facts = Facts {
        today: BTreeMap::new(),
        from_reporter: None,
    };
    let given = judging.given(&judging.boards[0], NonZeroU32::MIN, facts);
    let admin = Caller::Person {
        actor: ActorId::numbered(5),
        role: Role::Owner,
        surface: Surface::Page,
    };
    let command = Command::Assign(Assign {
        engineer: ActorId::numbered(n),
    });
    let assigned = decide(Some(&card), &command, &admin, &given, created.at);
    assigned.err().map(|refusal| refusal.code())
}

/// A card is assigned to whoever stands in the round robin, and to nobody else: to the first owner while no engineer has an actor, and, once one has, to them and no longer to the first owner.
///
/// Scenario: the policy lists an engineer, and the one admin is the actor 5. They assign a card to themselves and to the actor 7, while the engineer has no actor; and to both again once the engineer has the actor 7.
///
/// Expected behavior:
/// - first the card is assigned to the actor 5, and the actor 7 is refused `not_an_engineer`;
/// - then the actor 5 is refused it, and the card is assigned to the actor 7.
#[test]
fn a_card_is_assigned_to_whoever_stands_in_the_round_robin_alone() {
    let people = people(vec![person("engineer@example.com", Role::Engineer)]);
    let given = [
        BTreeMap::new(),
        BTreeMap::from([actor("engineer@example.com", 7)]),
    ];

    let met = given.map(|actors| {
        let judging = judged_by(people.clone(), &actors, &[5]);
        [5, 7].map(|n| assigned_to(&judging, n))
    });

    let refused = Some(Open::Known(Code::NotAnEngineer));
    assert_eq!(met, [[None, refused.clone()], [refused, None]]);
}

/// What each kind of a turn may read is what the policy in force says, and the program's own where that says nothing of it: internal data for a build and restricted data for an investigation, so that a team that says nothing has an investigation's words held.
///
/// Scenario: a policy that says nothing of a kind is taken in force, and then one that lets an investigation read internal data.
///
/// Expected behavior:
/// - under the first a build may read internal data, and an investigation restricted data;
/// - under the second each may read internal data.
#[test]
fn what_each_kind_may_read_is_what_the_policy_says() {
    let under = |kinds| {
        let policy = Policy {
            kinds,
            ..Policy::samples().remove(0)
        };
        let number = PolicyNumber::new(NonZeroU32::MIN);
        judging_of(number, &policy, &BTreeMap::new(), &[]).may_read
    };

    let [unsaid, lowered] = Kinds::samples().try_into().unwrap();

    let may_read = |build, investigate| MayRead { build, investigate };
    assert_eq!(
        under(unsaid),
        may_read(Classification::Internal, Classification::Restricted)
    );
    assert_eq!(
        under(lowered),
        may_read(Classification::Internal, Classification::Internal)
    );
}

/// A policy that names no repository says that it names none, and one that names some says so, whatever else it states.
///
/// Scenario: a policy that names no repository is taken in force, and then the same one with three.
///
/// Expected behavior:
/// - under the first, no repository is named;
/// - under the second, one is.
#[test]
fn a_policy_with_no_repository_says_so() {
    let told = Repositories::samples().into_iter().map(|repositories| {
        let policy = Policy {
            repositories,
            ..Policy::samples().remove(0)
        };
        let number = PolicyNumber::new(NonZeroU32::MIN);
        let named = policy.repositories.repository.len();
        let judging = judging_of(number, &policy, &BTreeMap::new(), &[]);
        (named, judging.has_repository)
    });

    assert_eq!(told.collect::<Vec<_>>(), [(0, false), (3, true)]);
}
