// SPDX-License-Identifier: Apache-2.0
//! How long a connection waits for a lock, and how long one of its transactions may sit idle: each role's own settings, or what a connection is opened with over them.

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
    /// The setting of Postgres that bounds how long a statement waits for a lock.
    pub const LOCK: &str = "lock_timeout";

    /// The setting of Postgres that bounds how long a transaction may sit idle.
    pub const IDLE: &str = "idle_in_transaction_session_timeout";

    /// Returns the two settings, by their names in Postgres.
    pub(crate) fn settings(self) -> [(&'static str, String); 2] {
        [
            (Self::LOCK, milliseconds(self.lock)),
            (Self::IDLE, milliseconds(self.idle)),
        ]
    }
}

/// Returns `duration` in whole milliseconds, rounded up from its nanoseconds, so that no time above zero becomes zero, which Postgres reads as no limit.
pub(crate) fn milliseconds(duration: Duration) -> String {
    format!("{}ms", duration.as_nanos().div_ceil(1_000_000))
}
