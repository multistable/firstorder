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

    /// Returns the whole seconds from `earlier` to this instant, less than zero where `earlier` comes after it, so that a rule measures a wait without reading a clock or naming jiff.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::board::Time;
    /// use jiff::Timestamp;
    ///
    /// let closed = Time::from(Timestamp::constant(1_797_667_200, 0));
    /// let now = Time::from(Timestamp::constant(1_797_667_200 + 86_400, 500_000_000));
    /// assert_eq!(now.seconds_since(closed), 86_400);
    /// assert_eq!(closed.seconds_since(now), -86_400);
    /// ```
    #[must_use]
    pub fn seconds_since(self, earlier: Self) -> i64 {
        self.0.duration_since(earlier.0).as_secs()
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
