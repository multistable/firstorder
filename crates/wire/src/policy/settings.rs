// SPDX-License-Identifier: Apache-2.0
//! An organisation's settings in force: a value of each, whoever gave it; and the program's own, which hold where the organisation wrote none.
//!
//! What an organisation writes of them, in the policy's file `settings.toml` as in the object that the API answers, is [`SettingsSpec`](crate::object::SettingsSpec), which leaves out whatever the organisation leaves to the program. The program's own values stand here alone, so the default policy holds no such file: values written there would read as the organisation's.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::OrganisationId;
use crate::{Code, Refusal};

/// The settings of an organisation, as they are in force.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// The organisation's name, as people read it.
    pub name: String,
    /// The days of the week that are worked.
    pub working_days: WorkingDays,
    /// The time zone in which a working day begins and ends, by its name in the time zone database.
    pub zone: String,
    /// After how many hours an ask that nobody was shown passes to the card's engineer.
    pub unseen_ask_after_hours: NonZeroU32,
}

impl Settings {
    /// Returns the program's own settings for `organisation`, which are in force where it writes none: its id as its name; a week worked from Monday to Friday, in UTC; and an ask that nobody was shown passed on after 24 hours.
    #[must_use]
    pub fn of_the_program(organisation: &OrganisationId) -> Self {
        Self {
            name: organisation.to_string(),
            working_days: WorkingDays(vec![
                Weekday::Monday,
                Weekday::Tuesday,
                Weekday::Wednesday,
                Weekday::Thursday,
                Weekday::Friday,
            ]),
            zone: "UTC".to_owned(),
            unseen_ask_after_hours: NonZeroU32::MIN.saturating_add(23),
        }
    }
}

/// The days of the week that are worked, in the order in which they are written: one at least, and each once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "Vec<Weekday>")]
#[schemars(extend("minItems" = 1, "uniqueItems" = true))]
pub struct WorkingDays(Vec<Weekday>);

impl WorkingDays {
    /// Returns the days, as they are written.
    #[must_use]
    pub fn days(&self) -> &[Weekday] {
        &self.0
    }
}

impl TryFrom<Vec<Weekday>> for WorkingDays {
    type Error = Refusal;

    /// Reads the days, and refuses a list that holds none, or one of them twice.
    fn try_from(days: Vec<Weekday>) -> Result<Self, Refusal> {
        let repeats = days
            .iter()
            .enumerate()
            .any(|(at, day)| days.iter().take(at).any(|before| before == day));
        if days.is_empty() || repeats {
            return Err(Refusal::new(
                Code::BadRef,
                "The working days are one day of the week at least, and each once.",
            ));
        }
        Ok(Self(days))
    }
}

/// A day of the week.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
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
