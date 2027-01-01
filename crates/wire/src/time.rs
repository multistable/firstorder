// SPDX-License-Identifier: Apache-2.0
//! An instant, as the published language writes it.

use std::fmt::{self, Display, Formatter};

use jiff::tz::Offset;
use jiff::{SignedDuration, Timestamp};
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

    /// Returns the day that holds this instant in UTC, as `2026-12-19`, so that a sentence says a day without naming jiff.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::Time;
    /// use jiff::Timestamp;
    ///
    /// assert_eq!(Time::from(Timestamp::constant(1_797_724_799, 0)).day(), "2026-12-19");
    /// assert_eq!(Time::from(Timestamp::constant(1_797_724_800, 0)).day(), "2026-12-20");
    /// ```
    #[must_use]
    pub fn day(self) -> String {
        Offset::UTC.to_datetime(self.0).date().to_string()
    }

    /// Returns the whole seconds from `earlier` to this instant, less than zero where `earlier` comes after it, so that a rule measures a wait without reading a clock or naming jiff.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::Time;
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

    /// Returns the whole milliseconds from `earlier` to this instant: 0 where `earlier` comes after it, and the greatest number of 32 bits, 49 days, where more passed, so that an answer says how long a step took in a number that every reader holds.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::Time;
    /// use jiff::Timestamp;
    ///
    /// let created = Time::from(Timestamp::constant(1_797_667_200, 0));
    /// let begun = Time::from(Timestamp::constant(1_797_667_201, 250_999_999));
    /// assert_eq!(begun.milliseconds_since(created), 1_250);
    /// assert_eq!(created.milliseconds_since(begun), 0);
    /// assert_eq!(Time::from(Timestamp::MAX).milliseconds_since(created), u32::MAX);
    /// ```
    #[must_use]
    pub fn milliseconds_since(self, earlier: Self) -> u32 {
        let passed = self.0.duration_since(earlier.0).as_millis().max(0);
        u32::try_from(passed).unwrap_or(u32::MAX)
    }

    /// Returns the instant `seconds` whole seconds after this one, or the greatest instant that jiff holds where that one is past it, so that a rule names a time ahead without naming jiff.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::Time;
    /// use jiff::Timestamp;
    ///
    /// let heard = Time::from(Timestamp::constant(1_797_667_200, 0));
    /// assert_eq!(heard.plus_seconds(10).seconds_since(heard), 10);
    /// assert_eq!(Time::from(Timestamp::MAX).plus_seconds(10), Time::from(Timestamp::MAX));
    /// ```
    #[must_use]
    pub fn plus_seconds(self, seconds: u32) -> Self {
        Self(
            self.0
                .checked_add(SignedDuration::from_secs(i64::from(seconds)))
                .unwrap_or(Timestamp::MAX),
        )
    }

    /// Returns the instant `seconds` whole seconds before this one, or the least instant that jiff holds where that one is before it, so that a rule names how long before a time something is due.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::Time;
    /// use jiff::Timestamp;
    ///
    /// let last = Time::from(Timestamp::constant(1_797_667_200, 0));
    /// assert_eq!(last.seconds_since(last.minus_seconds(10)), 10);
    /// assert_eq!(Time::from(Timestamp::MIN).minus_seconds(10), Time::from(Timestamp::MIN));
    /// ```
    #[must_use]
    pub fn minus_seconds(self, seconds: u32) -> Self {
        Self(
            self.0
                .checked_sub(SignedDuration::from_secs(i64::from(seconds)))
                .unwrap_or(Timestamp::MIN),
        )
    }
}

/// The text that its JSON holds, with no quotes, so that a log line writes an instant as an answer does.
impl Display for Time {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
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
