// SPDX-License-Identifier: Apache-2.0
//! The days that an organisation works, as its settings give them.
//!
//! What an organisation writes of its settings, in the policy's file `settings.toml`, is [`SettingsSpec`](crate::object::SettingsSpec), which leaves out whatever the organisation leaves to the program. The default policy holds no such file: values written there would read as the organisation's.

use serde::Deserialize;

use crate::{Code, Refusal};

/// The days of the week that are worked, in the order in which they are written: one at least, and each once.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Vec<Weekday>")]
pub struct WorkingDays(Vec<Weekday>);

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
