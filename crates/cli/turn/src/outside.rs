// SPDX-License-Identifier: Apache-2.0
//! What stands outside a scripted turn, as one value: the clock, the request to end, what carries its calls, and the place of its token.

use std::io;
use std::time::Duration;

use client::Transport;
use wire::Time;
use wire::flow::AttemptToken;

/// What a scripted turn asks of the machine that it runs on.
pub trait Outside {
    /// What carries the turn's calls to the server.
    type Transport: Transport;

    /// Returns the time.
    fn now(&self) -> Time;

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

/// How a wait was over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waited {
    /// Its time passed.
    Through,
    /// The turn was asked to end.
    AskedToEnd,
}
