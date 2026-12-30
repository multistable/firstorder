// SPDX-License-Identifier: Apache-2.0
//! An organisation's settings as an object: the spec that the organisation writes of them, and the settings in force, with each value that the spec leaves out and where it comes from.
//!
//! One shape is read wherever the spec is written: from the policy's file `settings.toml`, and from the object. It is flat, so that each field that is wrong, and each value that is left out, is told by its name alone. The program's own value of each is what [`Settings::of_the_program`](crate::policy::Settings::of_the_program) gives.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Open;
use crate::access::OrganisationId;
use crate::object::{Etag, Generation, Id, InForce, Object, Source};
use crate::policy::{Settings, Weekday, WorkingDays};
use crate::sample::Sample;

/// What an organisation writes of its settings: each field that it gives, and none that it leaves out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsSpec {
    /// The organisation's name, as people read it. Absent where it is the organisation's id.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub name: Option<String>,
    /// The days of the week that are worked, one at least and each once. Absent where the program's own hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub working_days: Option<WorkingDays>,
    /// The time zone in which a working day begins and ends, by its name in the time zone database, as `Europe/London`. Absent where it is `UTC`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub zone: Option<String>,
    /// After how many hours an ask that nobody was shown passes to the card's engineer. Absent where the program's own number holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub unseen_ask_after_hours: Option<NonZeroU32>,
}

impl SettingsSpec {
    /// The collection of an organisation's settings, as an address names it. It holds one object, whose id is the same word.
    pub const COLLECTION: &'static str = "settings";

    /// Returns the id of the one object of the collection.
    #[must_use]
    pub fn id() -> Id {
        Id::named(Self::COLLECTION)
    }

    /// Returns the text of `settings.toml` that says this spec, each field on a line of its own, and empty where the spec gives none: read as the policy's file, it is this spec again. None where TOML has no text for it, which no settings meet, since each value is a text, a list of names or a whole number.
    #[must_use]
    pub fn text(&self) -> Option<String> {
        toml::to_string(self).ok()
    }

    /// Returns the settings in force of the organisation whose spec this is, where `default` is what the program gives it, and each value that the spec leaves out, by its field's name, with where it comes from.
    ///
    /// A value that the spec gives is in force as it is, and is no default, though it be the program's own.
    #[must_use]
    pub fn in_force(&self, default: &Settings) -> (Settings, BTreeMap<String, InForce>) {
        // Taken apart whole, so that a field that the spec gains is told as a default too.
        let Self {
            name,
            working_days,
            zone,
            unseen_ask_after_hours,
        } = self.clone();
        let mut defaults = BTreeMap::new();
        let mut taken = |name: &str, value: Value| {
            defaults.insert(
                name.to_owned(),
                InForce {
                    value: Some(value),
                    from: Open::Known(Source::Binary),
                },
            );
        };
        let name = name.unwrap_or_else(|| {
            taken("name", Value::from(default.name.as_str()));
            default.name.clone()
        });
        let working_days = working_days.unwrap_or_else(|| {
            // Days are names, which are always written; the default is never taken.
            let days = serde_json::to_value(&default.working_days).unwrap_or_default();
            taken("working_days", days);
            default.working_days.clone()
        });
        let zone = zone.unwrap_or_else(|| {
            taken("zone", Value::from(default.zone.as_str()));
            default.zone.clone()
        });
        let unseen_ask_after_hours = unseen_ask_after_hours.unwrap_or_else(|| {
            let hours = default.unseen_ask_after_hours;
            taken("unseen_ask_after_hours", Value::from(hours.get()));
            hours
        });
        let settings = Settings {
            name,
            working_days,
            zone,
            unseen_ask_after_hours,
        };
        (settings, defaults)
    }
}

impl Sample for SettingsSpec {
    /// Returns the spec of an organisation that wrote nothing; one that says that it works on Monday and Tuesday and that an ask is passed on after 4 hours; and one that says all four, and works every day.
    fn samples() -> Vec<Self> {
        let working_days = WorkingDays::try_from(vec![Weekday::Monday, Weekday::Tuesday]).ok();
        let every_day = WorkingDays::try_from(vec![
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
            Weekday::Sunday,
        ])
        .ok();
        vec![
            Self::default(),
            Self {
                working_days,
                unseen_ask_after_hours: Some(NonZeroU32::MIN.saturating_add(3)),
                ..Self::default()
            },
            Self {
                name: Some("Acme".to_owned()),
                working_days: every_day,
                zone: Some("Europe/London".to_owned()),
                unseen_ask_after_hours: Some(NonZeroU32::MIN.saturating_add(5)),
            },
        ]
    }
}

impl Sample for Object<SettingsSpec> {
    /// Returns the settings of the organisation `acme` for each sample of their spec, each written by hand, at its first generation.
    fn samples() -> Vec<Self> {
        let program = OrganisationId::named("acme");
        let program = Settings::of_the_program(&program);
        SettingsSpec::samples()
            .into_iter()
            .zip(["5c3e90", "e8b217", "a90d4f"])
            .map(|(spec, etag)| {
                let (_, defaults) = spec.in_force(&program);
                Self::new(
                    SettingsSpec::id(),
                    Etag::new(etag),
                    Generation::FIRST,
                    None,
                    spec,
                    defaults,
                )
            })
            .collect()
    }
}
