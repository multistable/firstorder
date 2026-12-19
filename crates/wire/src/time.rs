// SPDX-License-Identifier: Apache-2.0
//! An instant, as the published language writes it.

use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An instant, written in RFC 3339 and in UTC.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct Time(#[schemars(with = "String", extend("format" = "date-time"))] Timestamp);

impl Time {
    /// Returns an instant of 19 December 2026, for the samples.
    pub(crate) const fn sample() -> Self {
        Self(Timestamp::constant(1_797_667_200, 0))
    }
}

impl From<Timestamp> for Time {
    fn from(at: Timestamp) -> Self {
        Self(at)
    }
}

impl From<Time> for Timestamp {
    fn from(at: Time) -> Self {
        at.0
    }
}
