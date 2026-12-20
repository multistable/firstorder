// SPDX-License-Identifier: Apache-2.0
//! What every connection is set to: how long it waits for a lock, and how long one of its transactions may sit idle.

use std::time::Duration;

/// How long a connection waits for a lock, and how long one of its transactions may sit idle, as its caller gives them. Each is written to Postgres in whole milliseconds, rounded up from its nanoseconds, and Postgres reads zero alone as no limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timeouts {
    /// How long a statement waits for a lock before it fails as [`Failure::Busy`](crate::Failure::Busy).
    pub lock: Duration,
    /// How long a transaction may sit idle before the server ends it, and its connection with it, so that a writer that froze holds nobody up.
    pub idle: Duration,
}

impl Timeouts {
    /// Returns the settings that each connection starts with, by their names in Postgres.
    pub(crate) fn settings(self) -> [(&'static str, String); 2] {
        [
            ("lock_timeout", milliseconds(self.lock)),
            (
                "idle_in_transaction_session_timeout",
                milliseconds(self.idle),
            ),
        ]
    }
}

/// Returns `duration` in whole milliseconds, rounded up from its nanoseconds, so that no time above zero becomes zero, which Postgres reads as no limit.
fn milliseconds(duration: Duration) -> String {
    format!("{}ms", duration.as_nanos().div_ceil(1_000_000))
}

#[cfg(test)]
mod tests;
