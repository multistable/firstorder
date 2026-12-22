// SPDX-License-Identifier: Apache-2.0
//! The ticks of the runtime's interval that `serve` hands the loop, on the runtime's paused clock.

use std::time::Duration;

use firstorder_flow_processes::{Every, Ticks as _};
use tokio::time::{Instant, advance};

/// The ticks' period in the test.
const PERIOD: Duration = Duration::from_secs(10);

/// The first tick comes at once, the next a period after it; one that falls due while a beat runs late comes at once once the beat ends, and the next a period after that one, none caught up in a burst.
///
/// Scenario: on the runtime's paused clock, ticks of a 10-second period are made, and three ticks are awaited at once; then a beat runs 25 seconds, and two ticks are awaited after it.
///
/// Expected behavior:
/// - the ticks come at 0, 10, 20 seconds; then, after the beat that ended at 45 seconds, at 45 and at 55.
#[tokio::test(start_paused = true)]
async fn each_tick_comes_a_period_after_the_one_before_and_a_late_one_at_once() {
    let start = Instant::now();
    let mut ticks = Every::new(PERIOD);
    let mut came = Vec::new();

    for _ in 0..3 {
        ticks.tick().await;
        came.push(start.elapsed().as_secs());
    }
    advance(Duration::from_secs(25)).await;
    for _ in 0..2 {
        ticks.tick().await;
        came.push(start.elapsed().as_secs());
    }

    assert_eq!(came, [0, 10, 20, 45, 55]);
}
