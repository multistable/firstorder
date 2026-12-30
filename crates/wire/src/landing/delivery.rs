// SPDX-License-Identifier: Apache-2.0
//! The body of an arrival that keeps a delivery (of the forge) in an organisation's inbox, until the engine takes it.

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

impl Sample for DeliveryArrival {
    fn samples() -> Vec<Self> {
        vec![Self {
            event: EventName::named("pull_request"),
            body: r#"{"action":"opened"}"#.to_owned(),
        }]
    }
}
