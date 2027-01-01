// SPDX-License-Identifier: Apache-2.0
//! A delivery (of the forge), where the program takes one in: the body of the arrival that keeps it in an organisation's inbox, until the engine takes it, and what the forge is answered of it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::EventName;
use crate::sample::Sample;

/// The body of an arrival of the kind `delivery`: a delivery that the forge sent the program, of its event and its body alone. Who takes one acts on it for the organisation whose inbox holds it, and asks nothing of who sent it. So who keeps one proves first that the forge signed the bytes that `body` holds, and finds the organisation from what they name; and its id is in the arrival's key alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DeliveryArrival {
    /// The name of its event, which the forge says beside its body, and never in it.
    pub event: EventName,
    /// Its body, the text that the forge sent, character by character: the forge's own words, of which this contract says nothing.
    pub body: String,
}

/// What the forge is answered of a delivery that it signed and that the program took: what became of it, and nothing of what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DeliveryAnswer {
    /// What became of the delivery.
    pub outcome: DeliveryOutcome,
}

/// What became of a delivery (of the forge) that the program took. Sent again as it is, none would come out better, so the forge is told of each that it was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryOutcome {
    /// It names a pull, and its organisation's inbox holds it: it was put there now, or when it was sent before.
    Kept,
    /// Nothing of it is kept, since nothing would act on it: it says nothing of a pull, or it is for no installation of the program's app.
    NoPull,
    /// Nothing of it is kept, since its body does not read: it is no JSON object, or lacks a field that what it says needs, or holds one in another form.
    Unreadable,
}

impl Sample for DeliveryArrival {
    fn samples() -> Vec<Self> {
        vec![Self {
            event: EventName::named("pull_request"),
            body: r#"{"action":"opened"}"#.to_owned(),
        }]
    }
}

impl Sample for DeliveryAnswer {
    /// Returns the answer of each of the three.
    fn samples() -> Vec<Self> {
        [
            DeliveryOutcome::Kept,
            DeliveryOutcome::NoPull,
            DeliveryOutcome::Unreadable,
        ]
        .map(|outcome| Self { outcome })
        .to_vec()
    }
}
