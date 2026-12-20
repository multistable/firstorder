// SPDX-License-Identifier: Apache-2.0
//! What every connection is set to.

use std::time::Duration;

use firstorder_pg::TestDatabase;

use crate::fresh;

/// Every connection waits for a lock and lets a transaction sit idle as its timeouts say, in whole milliseconds rounded up from the nanoseconds and zero as no limit, and is in UTC.
///
/// Scenario: two test databases each open two connections at once, and each connection shows its settings. The first's wait for a lock is a nanosecond and its idle time zero; the second's wait is a millisecond and a nanosecond and its idle time 2001 ms. Each time under a few milliseconds is a wait for a lock, since a transaction let sit idle that briefly is ended before it can be asked.
///
/// Expected behavior:
/// - the first's connections each wait `1ms` for a lock, since a nanosecond rounds up and no time above zero is written as zero, and let a transaction sit idle with no limit, `0`, which zero is written as;
/// - the second's each wait `2ms`, since the nanosecond rounds up, and let a transaction sit idle for `2001ms`, a whole count that rounds to itself;
/// - each is in the time zone `UTC`.
#[tokio::test]
async fn every_connection_is_set_as_its_timeouts_say_and_in_utc() {
    let briefest = fresh(Duration::from_nanos(1), Duration::ZERO)
        .await
        .unwrap();
    let rounded = fresh(Duration::from_nanos(1_000_001), Duration::from_millis(2001))
        .await
        .unwrap();

    let settings = [shown(&briefest).await, shown(&rounded).await];
    briefest.remove().await.unwrap();
    rounded.remove().await.unwrap();

    assert_eq!(
        settings,
        [
            ["1ms 0 UTC", "1ms 0 UTC"],
            ["2ms 2001ms UTC", "2ms 2001ms UTC"]
        ]
    );
}

/// Returns the settings that two connections of `test`, open at once, each show: the wait for a lock, the idle time and the time zone.
async fn shown(test: &TestDatabase) -> [String; 2] {
    let shown = "SELECT current_setting('lock_timeout') || ' ' || current_setting('idle_in_transaction_session_timeout') || ' ' || current_setting('TimeZone')";
    let mut both = (
        test.database().begin().await.unwrap(),
        test.database().begin().await.unwrap(),
    );
    [
        sqlx::query_scalar(shown)
            .fetch_one(both.0.connection())
            .await
            .unwrap(),
        sqlx::query_scalar(shown)
            .fetch_one(both.1.connection())
            .await
            .unwrap(),
    ]
}
