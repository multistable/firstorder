// SPDX-License-Identifier: Apache-2.0
//! The event of an effect, an act that the program owes outside for a card, whose tries keep failing.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::sample::Sample;
use crate::{Grows, Open, Time};

/// What an effect, an act that the program owes outside for a card, does there, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum OwedAct {
    /// It reads the card's pulls from the forge.
    ReadPulls,
}

impl Grows for OwedAct {}

/// The payload of `effect.failed`: an act that the program owes outside for the card has failed for an hour, with no try that did what it was to do. The program goes on trying, and nothing of the card has changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EffectFailed {
    /// What the act does.
    pub effect: Open<OwedAct>,
    /// The time from which its tries fail. The card's log says this once for each such time: an act that did what it was to do, and fails again, fails from another.
    pub since: Time,
}

impl Sample for EffectFailed {
    fn samples() -> Vec<Self> {
        vec![Self {
            effect: OwedAct::ReadPulls.into(),
            since: Time::sample(),
        }]
    }
}
