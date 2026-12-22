// SPDX-License-Identifier: Apache-2.0
//! What the loop waits on between two beats, an event handed to it, and the one that `serve` hands it: the tick of the runtime's interval.

use std::future::Future;
use std::time::Duration;

use tokio::time::{Interval, MissedTickBehavior, interval};

/// An event that the loop awaits before each beat: its next beat is due once it comes. The loop awaits the first whatever its stop, so a ticker's first tick comes at once.
pub trait Ticks: Send {
    /// Comes once the next beat is due.
    fn tick(&mut self) -> impl Future<Output = ()> + Send;
}

/// The ticks of the runtime's interval of a period: the first at once, then each a period after the one before, counted from when it came, and so from when the beat that it began began. A tick that falls due while a beat runs late comes at once once the beat ends, and the next a period after it: none is caught up in a burst.
pub struct Every(Interval);

impl Every {
    /// Returns the ticks a `period` apart, the first at once.
    #[must_use]
    pub fn new(period: Duration) -> Self {
        let mut ticks = interval(period);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Self(ticks)
    }
}

impl Ticks for Every {
    async fn tick(&mut self) {
        self.0.tick().await;
    }
}
