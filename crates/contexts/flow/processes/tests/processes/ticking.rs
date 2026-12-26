// SPDX-License-Identifier: Apache-2.0
//! A stand-in for the loop's ticks, with the stop that comes once they run out.

use std::future::{Future, poll_fn};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::Poll;

use firstorder_flow_processes::Ticks;

/// A stand-in for the loop's ticks: each comes at once, without end or as many as given; past them, a tick that never comes, whose wait the stand-in's stop then ends.
pub(crate) struct Ticking {
    /// How many ticks are left to come, or none where they come without end.
    left: Option<usize>,
    /// Whether the loop has waited for a tick past the last.
    waited: Arc<AtomicBool>,
}

impl Ticking {
    /// Returns ticks that come at once, without end.
    pub(crate) fn always() -> Self {
        Self {
            left: None,
            waited: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Returns `count` ticks that come at once, then one that never comes.
    pub(crate) fn only(count: usize) -> Self {
        Self {
            left: Some(count),
            waited: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Returns a stop that comes once the loop waits for a tick past the last.
    pub(crate) fn stop(&self) -> impl Future<Output = ()> + use<> {
        let waited = Arc::clone(&self.waited);
        poll_fn(move |_| {
            if waited.load(Ordering::SeqCst) {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })
    }
}

impl Ticks for Ticking {
    fn tick(&mut self) -> impl Future<Output = ()> + Send {
        let comes = match &mut self.left {
            None => true,
            Some(0) => false,
            Some(left) => {
                *left -= 1;
                true
            }
        };
        let waited = Arc::clone(&self.waited);
        poll_fn(move |context| {
            if comes {
                return Poll::Ready(());
            }
            // The first look wakes the loop once, so that it looks at its stop again; it never comes.
            if !waited.swap(true, Ordering::SeqCst) {
                context.waker().wake_by_ref();
            }
            Poll::Pending
        })
    }
}
