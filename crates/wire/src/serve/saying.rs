// SPDX-License-Identifier: Apache-2.0
//! What `serve` says before its answer.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Sample;

/// A line that `serve` says before its answer, one whole JSON object on a line of its own, sorted by what it says, which is written under the key `said`, from a set that may grow.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "said", rename_all = "snake_case")]
pub enum Saying {
    /// It listens at `address` and serves there, from this line until it answers.
    Listening {
        /// The address that it listens on, as a host and a port, in the form that `--listen` takes: the one that it was given, or the port that the system chose where it was given `0`.
        address: String,
    },
}

impl Sample for Saying {
    /// Returns one line of each case: that it listens on a port of the loopback.
    fn samples() -> Vec<Self> {
        vec![Self::Listening {
            address: "127.0.0.1:54321".to_owned(),
        }]
    }
}
