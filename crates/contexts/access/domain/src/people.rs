// SPDX-License-Identifier: Apache-2.0
//! A person as access knows them from the policy: their email address, its ASCII case folded; the owners, in the order that `people.toml` lists them; and the role of each actor, a guest's where the policy does not list them.

use std::collections::BTreeMap;

use wire::access::Role;
use wire::board::ActorId;
use wire::policy::{self, People};

/// A person's email address as access keeps it: the policy's, its capitals `A` to `Z` in lower case, so that an address that two files, or two lines, write in two cases is one person. It is folded here and nowhere else, and a store keeps it as this type writes it.
///
/// No other character is folded: Unicode's lower case makes a `k` of the Kelvin sign, and so one address of two, which may be two people's. So an address that differs only by the case of a letter outside ASCII is another. Nothing is taken off either: a text with white space is no address, and the policy's own type refuses it where it is read, so only case is left to fold.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Email(String);

impl Email {
    /// Returns the address that the policy writes as `email`, its capitals `A` to `Z` in lower case.
    #[must_use]
    pub fn read(email: &policy::Email) -> Self {
        Self(email.as_str().to_ascii_lowercase())
    }

    /// Returns the address as it is kept.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Returns the addresses of the owners of `people`, in the order that `people.toml` lists them: the first is the one whom the first token is given to. Empty where the policy names no owner.
#[must_use]
pub fn owners(people: &People) -> Vec<Email> {
    people
        .person
        .iter()
        .filter(|person| person.role == Role::Owner)
        .map(|person| Email::read(&person.email))
        .collect()
}

/// Returns the role (of a person) that `people` gives each actor of `actors`, which holds the actor of each address that has one: the role of the first line of `people.toml` that lists the address, in any case. A person that the policy lists and that has no actor yet holds no role here, since no token is theirs.
#[must_use]
pub fn roles(people: &People, actors: &BTreeMap<Email, ActorId>) -> BTreeMap<ActorId, Role> {
    let mut roles = BTreeMap::new();
    for person in &people.person {
        if let Some(actor) = actors.get(&Email::read(&person.email)) {
            roles.entry(*actor).or_insert(person.role);
        }
    }
    roles
}

/// Returns the role (of a person) of `actor` among `roles`, as [`roles`] gives them: a guest's where the policy does not list them.
#[must_use]
pub fn role(roles: &BTreeMap<ActorId, Role>, actor: ActorId) -> Role {
    roles.get(&actor).copied().unwrap_or(Role::Guest)
}
