// SPDX-License-Identifier: Apache-2.0
//! An empty database of its own for each test.

use std::time::Duration;

use firstorder_pg::Database;

use crate::{fresh, kept};

/// Returns the number of tables of `database`, and its name, as the server says them.
async fn tables_and_name(database: &Database) -> (i64, String) {
    let mut transaction = database.begin().await.unwrap();
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM pg_tables WHERE schemaname = 'public'), current_database()::text",
    )
    .fetch_one(transaction.connection())
    .await
    .unwrap()
}

/// Two test databases made at once are empty and apart, and one is gone once it is removed.
///
/// Scenario: two test databases are made at once, and a table is made in the first; the first is removed, and the second asks the server for it.
///
/// Expected behavior:
/// - their names differ, and each is the prefix `firstorder_test_` and 32 hexadecimal digits;
/// - the second holds no table, though the first holds one;
/// - once the first is removed, the server no longer holds it.
#[tokio::test]
async fn two_test_databases_made_at_once_are_empty_and_apart() {
    let wait = Duration::from_secs(1);
    let (first, second) = tokio::join!(fresh(wait, wait), fresh(wait, wait));
    let (first, second) = (first.unwrap(), second.unwrap());
    kept(first.database(), "CREATE TABLE marks (n integer)")
        .await
        .unwrap();
    let (first_tables, first_name) = tables_and_name(first.database()).await;
    let (second_tables, second_name) = tables_and_name(second.database()).await;

    first.remove().await.unwrap();
    let mut asking = second.database().begin().await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_database WHERE datname = $1")
        .bind(&first_name)
        .fetch_one(asking.connection())
        .await
        .unwrap();
    drop(asking);
    second.remove().await.unwrap();

    assert_ne!(first_name, second_name);
    for name in [&first_name, &second_name] {
        let digits = name.strip_prefix("firstorder_test_").unwrap_or_default();
        assert!(
            digits.len() == 32 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "{name}"
        );
    }
    assert_eq!((first_tables, second_tables), (1, 0));
    assert_eq!(left, 0);
}
