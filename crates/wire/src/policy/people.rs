// SPDX-License-Identifier: Apache-2.0
//! The file `people.toml`: the install's people, each with their role (of a person), in the order of the round robin; the working week; and when a session that no one touches is reminded of.

use std::num::NonZeroU32;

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
    /// The working week: its days and its time zone.
    pub working: Working,
    /// After how long a session that no one touches is reminded of.
    pub reminders: Reminders,
}

/// One person of the install.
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

/// The working week.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Working {
    /// The days of the week that are worked.
    pub days: Vec<Weekday>,
    /// The time zone in which a working day begins and ends, by its name in the time zone database, as `Europe/London`.
    pub zone: String,
}

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

/// After how long a session that no one touches is reminded of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reminders {
    /// After how many hours that no one has touched it a session is reminded of, once.
    pub unseen_after_hours: NonZeroU32,
}

impl Sample for People {
    /// Returns an owner, an engineer with every identity, and a reporter with none, in a week of five working days.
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
            working: Working {
                days: vec![
                    Weekday::Monday,
                    Weekday::Tuesday,
                    Weekday::Wednesday,
                    Weekday::Thursday,
                    Weekday::Friday,
                ],
                zone: "Europe/London".to_owned(),
            },
            reminders: Reminders {
                unseen_after_hours: NonZeroU32::MIN.saturating_add(23),
            },
        }]
    }
}
