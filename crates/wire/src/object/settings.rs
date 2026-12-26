// SPDX-License-Identifier: Apache-2.0
//! What an organisation writes of its settings, which the policy's file `settings.toml` holds.
//!
//! It is flat, so that each field that is wrong, and each value that is left out, is told by its name alone.

use std::num::NonZeroU32;

use serde::Deserialize;

use crate::policy::{Weekday, WorkingDays};
use crate::sample::Sample;

/// What an organisation writes of its settings: each field that it gives, and none that it leaves out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsSpec {
    /// The organisation's name, as people read it. Absent where it is the organisation's id.
    pub name: Option<String>,
    /// The days of the week that are worked, one at least and each once. Absent where the program's own hold.
    pub working_days: Option<WorkingDays>,
    /// The time zone in which a working day begins and ends, by its name in the time zone database, as `Europe/London`. Absent where it is `UTC`.
    pub zone: Option<String>,
    /// After how many hours an ask that nobody was shown passes to the card's engineer. Absent where the program's own number holds.
    pub unseen_ask_after_hours: Option<NonZeroU32>,
}

impl Sample for SettingsSpec {
    /// Returns the spec of an organisation that wrote nothing, and one that says that it works on Monday and Tuesday and that an ask is passed on after 4 hours.
    fn samples() -> Vec<Self> {
        let working_days = WorkingDays::try_from(vec![Weekday::Monday, Weekday::Tuesday]).ok();
        vec![
            Self::default(),
            Self {
                working_days,
                unseen_ask_after_hours: Some(NonZeroU32::MIN.saturating_add(3)),
                ..Self::default()
            },
        ]
    }
}
