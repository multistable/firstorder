// SPDX-License-Identifier: Apache-2.0
//! The program's migrations where no run of the built program can show them refused: a lock that another program holds past a wait that the test chooses, and a log that an earlier release kept without digests.

use std::num::NonZeroU32;
use std::time::Duration;

use board_infrastructure::DIGESTS;
use board_infrastructure::testing::Empty;
use cli::MIGRATE;
use pg::{Address, DatabaseRoles, TestDatabase, Timeouts};
use serde_json::json;
use wire::Code;

use super::migrated;
use crate::handed::address;
use crate::refused::parts;

/// Returns the roles that a test tells the migrations: `role`, which it connects as, for the callers' and the platform's alike.
pub(crate) const fn both(role: &str) -> DatabaseRoles<'_> {
    DatabaseRoles {
        callers: role,
        platform: role,
    }
}

/// Makes a database whose log an earlier release kept without digests: the board's migrations before the one that keeps each line with its digest are run on it, and a line about the organisation `local` is kept by hand, as such a release keeps one.
pub(crate) async fn undigested() -> Empty {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(DIGESTS).await.unwrap();
    empty
        .kept(
            "INSERT INTO events (org, seq, at, actor, via, kind, v, body, policy)
            VALUES ('local', 1, now(), '00000000-0000-0000-0000-000000000009', 'engine', 'org.unknown', 1, '{}', 1)",
        )
        .await
        .unwrap();
    empty
}

/// A lock of the board's migrations that another program holds past the wait is `busy`, which may pass once run again, and neither `away` nor a `bug`.
///
/// Scenario: a test holds the lock that a run of the board's migrations takes first, on a test database whose own connections wait 10 s; the migrations are run for `migrate` on a connection to it that waits 200 ms for a lock.
///
/// Expected behavior:
/// - the refusal is `busy`: its message says that another program holds the lock, and its fix says to run `migrate` again;
/// - its details give the database by its host and its name, under `database`.
#[tokio::test]
async fn a_lock_of_the_migrations_held_past_its_wait_is_busy() {
    let idle = Duration::from_secs(10);
    let test = TestDatabase::create(Timeouts { lock: idle, idle })
        .await
        .unwrap();
    // The board's history names the lock that a run of its migrations takes first.
    let holding = test.hold(board_infrastructure::HISTORY).await.unwrap();
    let name = test.name().to_owned();
    let at = Address::read(&address(&test)).unwrap();
    let lock = Duration::from_millis(200);
    let apart = test
        .connected(NonZeroU32::MIN, Timeouts { lock, idle })
        .await
        .unwrap();

    let ended = migrated(&apart, both(&apart.role()), &at, MIGRATE.words).await;
    holding.finish().await.unwrap();
    drop(apart);
    test.remove().await.unwrap();

    let refused = ended.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Busy, "{message}");
    assert!(message.contains("another program holds"), "{message}");
    assert!(fix.contains("Run `migrate` again"), "{fix}");
    let database = details["database"].as_str().unwrap();
    assert!(database.ends_with(&format!("/{name}")), "{details}");
}

/// A database whose log holds a line kept without a digest is refused as the wrong database, with why and what to do, before any context's migrations run on it.
///
/// Scenario: on an empty database, the board's migrations before the one that keeps each line with its digest are run, as an earlier release ran them, and a line about the organisation `local` is kept by hand, as such a release keeps one; the names of its tables and its history are listed. The migrations are run on it for `migrate`, and both are listed again.
///
/// Expected behavior:
/// - the refusal is `usage`: its message says that the log holds lines kept without a digest, and why they are given none;
/// - its fix says to name a new, empty database, where, and to begin the log again there, and that the release that kept this log still serves it;
/// - its details give the database by its host and its name;
/// - the database holds the tables that it held, none of access's or the flow's among them, and its history the migrations that it held.
#[tokio::test]
async fn a_log_kept_without_digests_is_refused_with_what_to_do_and_nothing_is_made() {
    let empty = undigested().await;
    let before = (
        empty.tables().await.unwrap(),
        empty.versions().await.unwrap(),
    );
    let at = Address::read(&address(&empty)).unwrap();

    let database = empty.database();
    let ended = migrated(database, both(&database.role()), &at, MIGRATE.words).await;
    let after = (
        empty.tables().await.unwrap(),
        empty.versions().await.unwrap(),
    );
    empty.remove().await.unwrap();

    let (code, message, fix, details) = parts(&ended.err().unwrap());
    assert_eq!(code, Code::Usage, "{message} {fix}");
    let database = details["database"].as_str().unwrap();
    assert_eq!(
        message,
        format!(
            "The database at `{database}` was not brought to this program's tables. Its log holds lines that were kept without a digest, and a digest given to them now would vouch for nothing."
        )
    );
    assert_eq!(
        fix,
        "Name a new, empty database, in `--database` or `FIRSTORDER_DATABASE`, and begin the log again there: `migrate` brings it to this program's tables. The release that kept this log still serves it."
    );
    assert_eq!(details, json!({ "database": database }));
    assert_eq!(after, before);
}
