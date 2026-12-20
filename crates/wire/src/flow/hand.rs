// SPDX-License-Identifier: Apache-2.0
//! A card's hand-on: the program gave the card to a person, since its work on it could go no further.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::sample::Sample;

/// The payload of `card.handed_on`: the program handed the card to a person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardHandedOn {
    /// Why, in words.
    pub reason: String,
}

impl Sample for CardHandedOn {
    fn samples() -> Vec<Self> {
        vec![Self {
            reason: "Its turn was lost four times.".to_owned(),
        }]
    }
}
