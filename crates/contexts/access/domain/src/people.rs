// SPDX-License-Identifier: Apache-2.0
//! A person as access knows them from the policy: their email address, its ASCII case folded; the owners, in the order that `people.toml` lists them; and the role of each actor, a guest's where the policy does not list them.

use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};

use wire::access::Role;
use wire::board::ActorId;
use wire::policy::{self, People};

/// What a `Debug` writes in place of a value that an issuer may have given of a person, so that no line of a log and no error tells it.
pub(crate) struct Hidden;

impl Debug for Hidden {
    /// Writes that there is something, and never what.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("…")
    }
}

/// A person's email address as access keeps it: the policy's, its capitals `A` to `Z` in lower case, so that an address that two files, or two policies, write in two cases is one person. The policy's own type folds it, by [`policy::Email::folded`], as it does to refuse a policy that lists one address twice, and a store keeps it as this type writes it.
///
/// An address that differs only by the case of a letter outside ASCII is another. Nothing is taken off either: a text with white space, or with a control character, is no address, and the policy's own type refuses it where it is read, so only case is left to fold.
///
/// Its `Debug` writes the type alone, since an address may be what an issuer says of a person; the policy's own type writes its own whole, since that is what the policy says.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Email(String);

impl Email {
    /// Returns the address that the policy writes as `email`, its capitals `A` to `Z` in lower case.
    #[must_use]
    pub fn read(email: &policy::Email) -> Self {
        Self(email.folded())
    }

    /// Returns the address as it is kept.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Debug for Email {
    /// Writes the type, and never the address.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Email").field(&Hidden).finish()
    }
}

/// Returns the addresses of the owners of `people`, in the order that `people.toml` lists them. A first token can be kept for the first of them, and no command asks for that: `org create` has one kept for the first admin of the organisation that it makes, and `up` for the person who runs it. Empty where the policy names no owner.
#[must_use]
pub fn owners(people: &People) -> Vec<Email> {
    people
        .person
        .iter()
        .filter(|person| person.role == Role::Owner)
        .map(|person| Email::read(&person.email))
        .collect()
}

/// Returns the role (of a person) that `people` gives each actor of `actors`, which holds the actor of each address that has one: the role that `people.toml` gives the person at the address, in any case. A person that the policy lists and that has no actor yet holds no role here, since no token is theirs.
#[must_use]
pub fn roles(people: &People, actors: &BTreeMap<Email, ActorId>) -> BTreeMap<ActorId, Role> {
    people
        .person
        .iter()
        .filter_map(|person| {
            let actor = actors.get(&Email::read(&person.email))?;
            Some((*actor, person.role))
        })
        .collect()
}

/// Returns the role (of a person) of `actor` among `roles`, as [`roles`] gives them: a guest's where the policy does not list them.
#[must_use]
pub fn role(roles: &BTreeMap<ActorId, Role>, actor: ActorId) -> Role {
    roles.get(&actor).copied().unwrap_or(Role::Guest)
}
