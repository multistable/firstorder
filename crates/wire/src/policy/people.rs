// SPDX-License-Identifier: Apache-2.0
//! The file `people.toml`: the organisation's people, each with their role (of a person), in the order of the round robin.

use serde::Deserialize;

use crate::access::Role;
use crate::board::name;
use crate::sample::Sample;

name!(
    /// A person's email address, by which the policy names them.
    Email,
    "person's email address"
);
name!(
    /// A person's name in an outside place: their login, member id or user id there.
    Identity,
    "person's identity"
);

/// The file `people.toml`. It owns the people's roles and their order; the time each is away and the identities that a person links later are the command `person`'s.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct People {
    /// The people, as `[[person]]` lists them: the round robin gives cards to the engineers among them in this order.
    pub person: Vec<Person>,
}

/// One person of the organisation.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    /// Their email address, by which the rest of the policy names them.
    pub email: Email,
    /// Their name, as people read it.
    pub name: String,
    /// What they may do.
    pub role: Role,
    /// Their login on GitHub. Absent where they have none there.
    pub github: Option<Identity>,
    /// Their member id in Slack. Absent where they have none there.
    pub slack: Option<Identity>,
    /// Their user id in Linear. Absent where they have none there.
    pub linear: Option<Identity>,
}

impl Sample for People {
    /// Returns an owner, an engineer with every identity, and a reporter with none.
    fn samples() -> Vec<Self> {
        let person = |email: &str, name: &str, role| Person {
            email: Email::named(email),
            name: name.to_owned(),
            role,
            github: None,
            slack: None,
            linear: None,
        };
        let engineer = Person {
            github: Some(Identity::named("ada-l")),
            slack: Some(Identity::named("U0ADA")),
            linear: Some(Identity::named("ada-in-linear")),
            ..person("ada@example.com", "Ada", Role::Engineer)
        };
        vec![Self {
            person: vec![
                person("grace@example.com", "Grace", Role::Owner),
                engineer,
                person("alan@example.com", "Alan", Role::Reporter),
            ],
        }]
    }
}
