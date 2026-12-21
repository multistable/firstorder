// SPDX-License-Identifier: Apache-2.0
//! What `serve` answers once a signal stops it.

use schemars::JsonSchema;
use serde::Serialize;

use crate::board::PolicyNumber;

/// What `serve` answers once a signal stops it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Served {
    /// The address that it listened on, as a host and a port: the one that it was given, or the port that the system chose where it was given `0`.
    pub listened: String,
    /// The number of the policy that it served under: the one that it took as it started, kept as the next policy where its files differ from the last kept's.
    pub policy: PolicyNumber,
}
