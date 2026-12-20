// SPDX-License-Identifier: Apache-2.0
//! What every connection is set to.

use std::time::Duration;

use crate::fresh;

/// Every connection waits for a lock and lets a transaction sit idle as its timeouts say, in whole milliseconds rounded up, and is in UTC.
///
/// Scenario: a test database whose wait for a lock is 250 ms and whose idle time is 2000.5 ms opens two connections at once, and each shows its settings.
///
/// Expected behavior:
/// - each waits `250ms` for a lock, lets a transaction sit idle for `2001ms`, and is in the time zone `UTC`.
#[tokio::test]
async fn every_connection_is_set_as_its_timeouts_say_and_in_utc() {
    let test = fresh(Duration::from_millis(250), Duration::from_micros(2_000_500))
        .await
        .unwrap();
    let shown = "SELECT current_setting('lock_timeout') || ' ' || current_setting('idle_in_transaction_session_timeout') || ' ' || current_setting('TimeZone')";

    let mut both = (
        test.database().begin().await.unwrap(),
        test.database().begin().await.unwrap(),
    );
    let settings: [String; 2] = [
        sqlx::query_scalar(shown)
            .fetch_one(both.0.connection())
            .await
            .unwrap(),
        sqlx::query_scalar(shown)
            .fetch_one(both.1.connection())
            .await
            .unwrap(),
    ];
    drop(both);
    test.remove().await.unwrap();

    assert_eq!(settings, ["250ms 2001ms UTC", "250ms 2001ms UTC"]);
}
