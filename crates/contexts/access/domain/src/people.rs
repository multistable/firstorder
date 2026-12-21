// SPDX-License-Identifier: Apache-2.0
//! A person as access knows them from the policy: their email address, its case folded, and the owners, in the order that `people.toml` lists them.

use wire::access::Role;
use wire::policy::{self, People};

/// A person's email address as access keeps it: the policy's, in lower case, so that an address that two files, or two lines, write in two cases is one person. It is folded here and nowhere else, and a store keeps it as this type writes it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Email(String);

impl Email {
    /// Returns the address that the policy writes as `email`, in lower case.
    #[must_use]
    pub fn read(email: &policy::Email) -> Self {
        Self(email.as_str().to_lowercase())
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
