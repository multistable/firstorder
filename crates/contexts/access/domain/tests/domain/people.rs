// SPDX-License-Identifier: Apache-2.0
//! A person's address as access keeps it, and the owners to whom the first token goes.

use firstorder_access_domain::{Email, owners};
use wire::Sample;
use wire::access::Role;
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
