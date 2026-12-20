// SPDX-License-Identifier: Apache-2.0
//! The rounding of a time, held here since no caller can show it: a connection set to let a transaction sit idle for a millisecond or two is ended before a test can ask it what it was set to.

use std::time::Duration;

use super::milliseconds;

/// A time is written in whole milliseconds, rounded up from its nanoseconds, so that only zero is no limit.
///
/// Scenario: no time, a nanosecond, a millisecond, and a millisecond and a nanosecond are written as Postgres reads a time.
///
/// Expected behavior:
/// - they are `0ms`, `1ms`, `1ms` and `2ms`.
#[test]
fn a_time_is_rounded_up_from_its_nanoseconds() {
    let times = [
        Duration::ZERO,
        Duration::from_nanos(1),
        Duration::from_millis(1),
        Duration::from_nanos(1_000_001),
    ];

    let written = times.map(milliseconds);

    assert_eq!(written, ["0ms", "1ms", "1ms", "2ms"]);
}
