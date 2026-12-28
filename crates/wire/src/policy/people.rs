// SPDX-License-Identifier: Apache-2.0
//! The file `people.toml`: the organisation's people, each with their role (of a person), in the order of the round robin.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use schemars::{JsonSchema, Schema};
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::access::Role;
use crate::board::name;
use crate::sample::Sample;
use crate::{Code, Refusal};

/// A person's email address, by which the policy names them: something, one `@` and something, with no white space, and its case as it is written. It asks no dot of the place, so that `ada@localhost` is one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
#[schemars(
    description = "A person's email address, by which the policy names them.",
    transform = Email::not_empty
)]
pub struct Email(#[schemars(length(min = 1))] String);

impl Email {
    /// Gives the address's schema its least length, 1, which a schema of the address as it is read takes from `String` without, since it is read through `try_from`. The schema says no more of the rule.
    fn not_empty(schema: &mut Schema) {
        schema.insert("minLength".to_owned(), 1.into());
    }

    /// Returns the address `text`, for the samples.
    pub(crate) fn named(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// Returns the address as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Email {
    type Error = Refusal;

    /// Reads an address, and refuses a text that is none, without saying the text again: a secret may stand in its place.
    fn try_from(text: String) -> Result<Self, Refusal> {
        let parted = text.split_once('@').is_some_and(|(name, place)| {
            !name.is_empty() && !place.is_empty() && !place.contains('@')
        });
        if !parted || text.contains(char::is_whitespace) {
            return Err(Refusal::new(
                Code::BadRef,
                "A person's email address is a name, one `@` and a place, with no white space, as `name@example.com`.",
            ));
        }
        Ok(Self(text))
    }
}

impl FromStr for Email {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        Self::try_from(text.to_owned())
    }
}

impl Display for Email {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

name!(
    /// A person's name in an outside place: their login, member id or user id there.
    Identity,
    "person's identity"
);

/// The file `people.toml`. It owns the people's roles and their order; the time each is away and the identities that a person links later are the command `person`'s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct People {
    /// The people, as `[[person]]` lists them: the round robin gives cards to the engineers among them in this order.
    pub person: Vec<Person>,
}

/// What a file is told that still holds the table `[working]`, whose place is in `settings.toml`.
const WORKING: &str = "The table `[working]` is not read here: write its `days` in `settings.toml` as `working_days`, and its `zone` there as `zone`.";

/// What a file is told that still holds the table `[reminders]`, whose one key has another meaning in `settings.toml`.
const REMINDERS: &str = "The table `[reminders]` is not read here: `settings.toml` has `unseen_ask_after_hours` in the place of its `unseen_after_hours`, and counts other hours by it, those after which an ask that nobody was shown passes to its card's engineer.";

impl<'de> Deserialize<'de> for People {
    /// Reads the people. A key that is none of the file's refuses it, and one of the two tables that the file held once is told where to write what it says: whoever only took it out would lose that in silence.
    fn deserialize<D: Deserializer<'de>>(written: D) -> Result<Self, D::Error> {
        written.deserialize_map(File)
    }
}

/// Reads the people from the file's keys.
struct File;

impl<'de> Visitor<'de> for File {
    type Value = People;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("the people, each under `[[person]]`")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut file: A) -> Result<People, A::Error> {
        let mut person = None;
        while let Some(Key) = file.next_key()? {
            person = Some(file.next_value()?);
        }
        person
            .map(|person| People { person })
            .ok_or_else(|| Error::missing_field("person"))
    }
}

/// The file's one key, `person`.
struct Key;

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(written: D) -> Result<Self, D::Error> {
        match String::deserialize(written)?.as_str() {
            "person" => Ok(Self),
            "working" => Err(Error::custom(WORKING)),
            "reminders" => Err(Error::custom(REMINDERS)),
            other => Err(Error::unknown_field(other, &["person"])),
        }
    }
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
