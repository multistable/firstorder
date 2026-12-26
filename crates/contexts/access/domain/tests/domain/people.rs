// SPDX-License-Identifier: Apache-2.0
//! A person's address as access keeps it, the owners to whom the first token goes, and each actor's role.

use std::collections::BTreeMap;

use firstorder_access_domain::{Email, owners, role, roles};
use wire::Sample;
use wire::access::Role;
use wire::board::ActorId;
use wire::policy::{self, People, Person};

/// Returns the policy's address `text`.
fn address(text: &str) -> policy::Email {
    text.parse().unwrap()
}

/// Returns a person of `role` at `email`, with no identity.
fn person(email: &str, role: Role) -> Person {
    Person {
        email: address(email),
        name: "Someone".to_owned(),
        role,
        github: None,
        slack: None,
        linear: None,
    }
}

/// An address that the policy writes in two cases is one person to access.
///
/// Scenario: the addresses `Grace@Example.com` and `grace@example.com` are read.
///
/// Expected behavior:
/// - both read as one address, written `grace@example.com`.
#[test]
fn an_address_in_two_cases_is_one_person() {
    let upper = Email::read(&address("Grace@Example.com"));
    let lower = Email::read(&address("grace@example.com"));

    assert_eq!(upper, lower);
    assert_eq!(upper.as_str(), "grace@example.com");
}

/// Two addresses that differ in more than the case of `A` to `Z` are two people to access.
///
/// Scenario: `Kelvin@example.com` is read with a capital K; then with the Kelvin sign in its place, whose lower case in Unicode is a `k`; with an `é` for its `e`, and with that letter's capital; with a space before it, one after it, and a tab before it; and with a dot in it, and a part after a plus.
///
/// Expected behavior:
/// - the first is written `kelvin@example.com`;
/// - each other is written as it was, so that no two of them are one address.
#[test]
fn two_addresses_that_differ_in_more_than_ascii_case_are_two_people() {
    let letter = Email::read(&address("Kelvin@example.com"));

    assert_eq!(letter.as_str(), "kelvin@example.com");
    for text in [
        "\u{212a}elvin@example.com",
        "k\u{e9}lvin@example.com",
        "k\u{c9}lvin@example.com",
        " kelvin@example.com",
        "kelvin@example.com ",
        "\tkelvin@example.com",
        "kel.vin@example.com",
        "kelvin+one@example.com",
    ] {
        assert_eq!(Email::read(&address(text)).as_str(), text, "{text:?}");
    }
}

/// The owners are the people whom `people.toml` lists as owners, in its order, each address in lower case.
///
/// Scenario: the sample people, an owner, an engineer and a reporter, with a second owner, `Hopper@Example.com`, listed last; then the same people with no owner.
///
/// Expected behavior:
/// - the owners are `grace@example.com`, then `hopper@example.com`;
/// - with no owner, there are none.
#[test]
fn the_owners_are_those_that_people_toml_lists_in_its_order() {
    let mut people = People::samples().remove(0);
    people
        .person
        .push(person("Hopper@Example.com", Role::Owner));
    let listed: Vec<String> = owners(&people)
        .iter()
        .map(|email| email.as_str().to_owned())
        .collect();
    people.person.retain(|person| person.role != Role::Owner);

    assert_eq!(listed, ["grace@example.com", "hopper@example.com"]);
    assert_eq!(owners(&people), []);
}

/// A person whom the policy does not list is a guest, and an actor's role is the one that the policy gives their address, in any case.
///
/// Scenario: the policy lists `Grace@Example.com` as an owner and `ada@example.com` as an engineer; actors are kept for `grace@example.com`, for `ada@example.com` and for `turing@example.com`, whom the policy does not list; `hopper@example.com`, listed as a reporter, has no actor.
///
/// Expected behavior:
/// - the roles are grace's, an owner's, and ada's, an engineer's, and no other;
/// - turing's actor is a guest, as is an actor that the store does not keep, and grace's an owner.
#[test]
fn a_person_the_policy_does_not_list_is_a_guest() {
    let mut people = People::samples().remove(0);
    people.person = vec![
        person("Grace@Example.com", Role::Owner),
        person("ada@example.com", Role::Engineer),
        person("hopper@example.com", Role::Reporter),
    ];
    let actor = ActorId::numbered;
    let actors = BTreeMap::from([
        (Email::read(&address("grace@example.com")), actor(1)),
        (Email::read(&address("ada@example.com")), actor(2)),
        (Email::read(&address("turing@example.com")), actor(3)),
    ]);

    let given = roles(&people, &actors);

    assert_eq!(
        given,
        BTreeMap::from([(actor(1), Role::Owner), (actor(2), Role::Engineer)])
    );
    assert_eq!(
        [
            role(&given, actor(3)),
            role(&given, actor(4)),
            role(&given, actor(1))
        ],
        [Role::Guest, Role::Guest, Role::Owner]
    );
}
