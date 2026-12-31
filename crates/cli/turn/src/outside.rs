// SPDX-License-Identifier: Apache-2.0
//! What stands outside a scripted turn, as one value: the clocks, the request to end, what carries its calls, and the place of its token.

use std::io;
use std::time::Duration;

use client::Transport;
use wire::Time;
use wire::flow::AttemptToken;

/// What a scripted turn asks of the machine that it runs on.
pub trait Outside {
    /// What carries the turn's calls to the server.
    type Transport: Transport;

    /// Returns the moment that it is, by both clocks of the machine.
    fn now(&self) -> Moment;

    /// Waits for `long`, and less where the turn is asked to end meanwhile, or was since the last wait: a wait of no time says only whether it was.
    fn wait(&self, long: Duration) -> Waited;

    /// Returns what carries each call to the server with `token`.
    fn calling_with(&self, token: &AttemptToken) -> Self::Transport;

    /// Puts `token` in the place of the one that the attempt was started with, so that no file holds the older one.
    ///
    /// # Errors
    ///
    /// Returns why it could not be written: the older one stands there still.
    fn keep(&self, token: &AttemptToken) -> io::Result<()>;
}

/// A moment, as both clocks of a machine tell it: each misses what the other counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    /// By the machine's clock, which counts the time that the machine slept, and which can be set.
    pub time: Time,
    /// By the clock that cannot be set, and that may stand still as the machine sleeps: how long it ran.
    pub ran: Duration,
}

impl Moment {
    /// Returns how long it is since `earlier`, by the clock that says more: so a clock that is set back holds no wait open, and neither does a machine that slept.
    pub(crate) fn since(self, earlier: Self) -> Duration {
        let told = self.time.seconds_since(earlier.time);
        let told = Duration::from_secs(told.try_into().unwrap_or_default());
        told.max(self.ran.saturating_sub(earlier.ran))
    }
}

/// How a wait was over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waited {
    /// Its time passed.
    Through,
    /// The turn was asked to end.
    AskedToEnd,
}
