// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the store: its history of migrations; how a shape that is not whole, a value that does not read and a connection gone read as the store's failures; that each read of the whole log reads one snapshot; how a link's address is kept; and how a link of a form that a newer program wrote is kept.

use std::future::Future;
use std::num::NonZeroU16;
use std::str::FromStr;
use std::time::Duration;

use board_ports::suite::{Stores, board, card, created, incompressible};
use board_ports::{Failure, Line, Replay, Store};
use firstorder_board_infrastructure::migrate;
use firstorder_board_infrastructure::testing::TIMEOUTS;
use pg::Timeouts;
use serde_json::json;
use wire::Open;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind, Seq, Target};
use wire::log::Event;

use crate::fresh::Fresh;

/// The board's migrations run once on a database, and a history that does not fit them is `Corrupt`.
///
/// Scenario: a database is brought to the board's shape, and its migrations are run again; then the checksum that its history keeps of the first migration is changed by hand, and they are run once more.
///
/// Expected behavior:
/// - the second run does nothing, and succeeds;
/// - the third is `Corrupt`, saying that the migration 1 has changed since it ran.
#[tokio::test]
async fn the_migrations_run_once_and_a_history_that_does_not_fit_them_is_corrupt() {
    let fresh = Fresh::create().await;

    let again = migrate(fresh.database()).await;
    fresh
        .kept("UPDATE board_migrations SET checksum = '\\x00' WHERE version = 1")
        .await;
    let changed = migrate(fresh.database()).await;
    fresh.remove().await;

    assert_eq!(again, Ok(()));
    assert_eq!(
        changed,
        Err(Failure::Corrupt(
            "The board's history of migrations does not fit its migrations: migration 1 of the history `board_migrations` ran and has since changed.".to_owned()
        ))
    );
}

/// A migration that Postgres fails is `Corrupt`, with Postgres's code, and keeps nothing.
///
/// Scenario: an empty database already holds a table of the name `boards`; the board's migrations run on it.
///
/// Expected behavior:
/// - the run is `Corrupt`, with the code of a table that already exists, `42P07`;
/// - the database keeps no history of the board's migrations.
#[tokio::test]
async fn a_migration_that_postgres_fails_is_corrupt_with_its_code() {
    let fresh = Fresh::unshaped().await;
    fresh.kept("CREATE TABLE boards (id text)").await;

    let failed = migrate(fresh.database()).await;
    let mut reading = fresh.database().begin().await.unwrap();
    let history: Option<String> =
        sqlx::query_scalar("SELECT to_regclass('board_migrations')::text")
            .fetch_one(reading.connection())
            .await
            .unwrap();
    drop(reading);
    fresh.remove().await;

    assert_eq!(
        failed,
        Err(Failure::Corrupt("Postgres failed with `42P07`.".to_owned()))
    );
    assert_eq!(history, None);
}

/// How long a run of the migrations waits for the other's: 3 s, within the 4 s that a test may take.
const TURN: Duration = Duration::from_secs(3);

/// Two runs of the board's migrations at once take turns, and each migration runs once.
///
/// Scenario: on an empty database whose units wait for a lock as long as the test's time allows, so that the run that waits for the other's migrations on a loaded machine still takes its turn, a session holds the lock that a run of the board's migrations takes first, named by the history's table; two runs start, and the session ends once one of them waits for the lock.
///
/// Expected behavior:
/// - a run waits for the lock, which the store's tests see;
/// - both runs end well;
/// - the history holds each migration once, in order.
#[tokio::test]
async fn two_runs_of_the_migrations_at_once_take_turns_and_run_each_migration_once() {
    let fresh = Fresh::unshaped_with(Timeouts {
        lock: TURN,
        idle: TIMEOUTS.idle,
    })
    .await;
    let mut holding = fresh.database().begin().await.unwrap();
    sqlx::query("SELECT FROM pg_advisory_xact_lock(hashtext('board_migrations'))")
        .execute(holding.connection())
        .await
        .unwrap();

    let (first, second, ended) = tokio::join!(
        migrate(fresh.database()),
        migrate(fresh.database()),
        async {
            fresh.waiting().await;
            holding.finish().await
        },
    );
    let versions = history(&fresh).await;
    fresh.remove().await;

    assert_eq!(ended, Ok(()));
    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(versions, [1, 2, 3]);
}

/// A run of the board's migrations that failed keeps no lock, so the next run is not kept waiting.
///
/// Scenario: an empty database already holds a table of the name `boards`, and the board's migrations run on it. A second session takes the run's own lock, which waits until the failed run's transaction has rolled back, in a task of the driver's, and so let it go; it then counts the locks of the advisory kind that other sessions hold. The table is dropped, and the migrations run again. Each outcome is asserted as soon as it is read, so that a lock kept by the failed run fails the test at its count, and not at a later read that the lock left without its table.
///
/// Expected behavior:
/// - the first run is `Corrupt`, with the code of a table that already exists, `42P07`;
/// - once the second session holds the run's lock, no other session holds a lock of the advisory kind on the database;
/// - the second run ends well, and the history holds each migration, in order.
#[tokio::test]
async fn a_run_of_the_migrations_that_failed_keeps_no_lock() {
    let fresh = Fresh::unshaped().await;
    fresh.kept("CREATE TABLE boards (id text)").await;

    let failed = migrate(fresh.database()).await;
    let mut reading = fresh.database().begin().await.unwrap();
    sqlx::query("SELECT FROM pg_advisory_xact_lock(hashtext('board_migrations'))")
        .execute(reading.connection())
        .await
        .unwrap();
    let held: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND pid <> pg_backend_pid()
        AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    drop(reading);
    assert_eq!(
        failed,
        Err(Failure::Corrupt("Postgres failed with `42P07`.".to_owned()))
    );
    assert_eq!(held, 0);

    fresh.kept("DROP TABLE boards").await;
    let again = migrate(fresh.database()).await;
    assert_eq!(again, Ok(()));
    let versions = history(&fresh).await;
    fresh.remove().await;

    assert_eq!(versions, [1, 2, 3]);
}

/// A row that the store must find and does not is `Corrupt`: the log's head, or a line that creates a card that the store keeps; and a replay names such a card as drifted.
///
/// Scenario: a card is created on `main`; its lines are deleted by hand, and it is locked, read and replayed; then the head is deleted by hand, a unit creates a second card, and the log is followed.
///
/// Expected behavior:
/// - the card with no line is `Corrupt` through `lock` and `read_card`, saying so of its id;
/// - the replay folds no card and reads no line, and names that card drifted;
/// - the second card's append, and the follower, are `Corrupt`, saying that the head is missing.
#[tokio::test]
async fn a_row_that_the_store_must_find_and_does_not_is_corrupt() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await;
    appended(&store, card(1), 1).await.unwrap();
    fresh.kept("DELETE FROM events").await;

    let unit = store.begin().await.unwrap();
    let lineless = store.lock(unit, card(1)).await.err();
    let unread = store.read_card(card(1)).await.err();
    let replayed = store.replay().await;
    fresh.kept("DELETE FROM head").await;
    let headless = appended(&store, card(2), 2).await.err();
    let unfollowed = store.follow(None, NonZeroU16::MAX).await.err();
    fresh.remove().await;

    let no_line = Failure::Corrupt(
        "The card `00000000-0000-0000-0000-000000000001` is kept, and no line of the log creates it.".to_owned()
    );
    let no_head = Failure::Corrupt("The log's head is missing.".to_owned());
    assert_eq!((lineless, unread), (Some(no_line.clone()), Some(no_line)));
    assert_eq!(
        replayed,
        Ok(Replay {
            cards: 0,
            newer: 0,
            lines: 0,
            drifted: vec![card(1)]
        })
    );
    assert_eq!(
        (headless, unfollowed),
        (Some(no_head.clone()), Some(no_head))
    );
}

/// A value that does not read as its type is `Corrupt`: a line's body that is not of its kind's shape, said by the store, or a null in a column that the query's description says holds none, said by the driver with no code.
///
/// Scenario: a card is created on `main`, and the body of its line is set by hand to an empty object; it is locked. Then `main`'s next number is set by hand to null, and `main` is locked.
///
/// Expected behavior:
/// - the card's lock is `Corrupt`, naming the line 1 and its kind `card.created`;
/// - the board's lock is `Corrupt`, saying that the driver failed and Postgres gave no code.
#[tokio::test]
async fn a_value_that_does_not_read_as_its_type_is_corrupt() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await;
    appended(&store, card(1), 1).await.unwrap();
    fresh.kept("UPDATE events SET body = '{}'").await;

    let unit = store.begin().await.unwrap();
    let body = store.lock(unit, card(1)).await.err();
    fresh
        .kept(
            "ALTER TABLE boards ALTER COLUMN next_number DROP NOT NULL;
            UPDATE boards SET next_number = NULL",
        )
        .await;
    let unit = store.begin().await.unwrap();
    let column = store.lock_board(unit, &board("main")).await.err();
    fresh.remove().await;

    assert_eq!(
        body,
        Some(Failure::Corrupt(
            "The line 1 of the log does not read as a line of `card.created`.".to_owned()
        ))
    );
    assert_eq!(
        column,
        Some(Failure::Corrupt(
            "The driver failed, and Postgres gave no code.".to_owned()
        ))
    );
}

/// A unit whose connection the server ended is `Lost`.
///
/// Scenario: a unit begins; another session of the database ends the unit's connection; the unit locks `main`.
///
/// Expected behavior:
/// - the lock is `Lost`.
#[tokio::test]
async fn a_unit_whose_connection_went_is_lost() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    let mut unit = store.begin().await.unwrap();
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(unit.connection())
        .await
        .unwrap();
    let mut ending = fresh.database().begin().await.unwrap();
    let ended: bool = sqlx::query_scalar("SELECT pg_terminate_backend($1)")
        .bind(pid)
        .fetch_one(ending.connection())
        .await
        .unwrap();
    ending.finish().await.unwrap();

    let lost = store.lock_board(unit, &board("main")).await.err();
    fresh.remove().await;

    assert!(ended);
    assert_eq!(lost, Some(Failure::Lost));
}

/// A follower reads the head and the lines after its place in one snapshot, so that no line that it is given passes the head that it is told.
///
/// Scenario: the card 1 is created on `main`, in the log's one line. A second session locks the table of lines whole, and the log is followed from its start: the follower reads the head, then waits for the lines. Once it waits, the session keeps a second line of the card, as a unit would, with the card's revision and the head, and lets the table go.
///
/// Expected behavior:
/// - the follower is given the one line and the head 1, as they stood when it began to read.
#[tokio::test]
async fn a_follower_reads_the_head_and_its_lines_in_one_snapshot() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await;
    appended(&store, card(1), 1).await.unwrap();

    let followed = beside_a_kept_line(&fresh, store.follow(None, NonZeroU16::MAX))
        .await
        .unwrap();
    fresh.remove().await;

    assert_eq!((followed.lines.len(), followed.head), (1, Seq::new(1)));
}

/// A replay reads the cards as kept and their lines in one snapshot, so that a unit kept while it reads makes no card drift.
///
/// Scenario: the card 1 is created on `main`, in the log's one line. A second session locks the table of lines whole, and the log is replayed: the replay reads the cards, then waits for the lines. Once it waits, the session keeps a second line of the card, as a unit would, with the card's revision and the head, and lets the table go.
///
/// Expected behavior:
/// - the replay folds the one card from its one line, as they stood when it began to read, and finds no drift.
#[tokio::test]
async fn a_replay_reads_the_cards_and_their_lines_in_one_snapshot() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await;
    appended(&store, card(1), 1).await.unwrap();

    let replayed = beside_a_kept_line(&fresh, store.replay()).await;
    fresh.remove().await;

    assert_eq!(
        replayed,
        Ok(Replay {
            cards: 1,
            newer: 0,
            lines: 1,
            drifted: Vec::new()
        })
    );
}

/// Runs `read` while a second session holds the table of lines whole and, once `read` waits for it, keeps a second line of the card 1 as a unit would: a copy of its first line, the card's revision and the head.
async fn beside_a_kept_line<F: Future>(fresh: &Fresh, read: F) -> F::Output {
    let mut holding = fresh.database().begin().await.unwrap();
    sqlx::raw_sql("LOCK TABLE events IN ACCESS EXCLUSIVE MODE")
        .execute(holding.connection())
        .await
        .unwrap();
    let keep = async move {
        fresh.waiting().await;
        sqlx::raw_sql(
            "INSERT INTO events (seq, card, revision, at, actor, via, kind, v, body, policy, cause)
            SELECT 2, card, 2, at, actor, via, kind, v, body, policy, cause FROM events WHERE seq = 1;
            UPDATE cards SET revision = 2;
            UPDATE head SET seq = 2;",
        )
        .execute(holding.connection())
        .await
        .unwrap();
        holding.finish().await.unwrap();
    };
    let (read, ()) = tokio::join!(read, keep);
    read
}

/// A link of a form that a newer program wrote is kept as it was written, its locator's JSON as its text, as every locator is, and a replay finds its card as its lines fold it.
///
/// Scenario: the board `main` is kept by hand, the card 1 is created on it, and a unit keeps a line that links it to a target of the form `page`, which this program does not know, whose locator is an object. The table of links is read, the log is replayed, and the cards linked to the address that is the locator's JSON as text are found.
///
/// Expected behavior:
/// - the target reads as a case that this program does not know;
/// - the table holds the link with the form `page` and the locator's JSON as text;
/// - the replay folds the card from its two lines and finds no drift;
/// - no card is linked to that address, since the link is of another form.
#[tokio::test]
async fn a_link_of_a_form_that_a_newer_program_wrote_is_kept_as_written() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await;
    appended(&store, card(1), 1).await.unwrap();
    let written = json!({ "form": "page", "locator": { "path": "/notes" } });
    let target: Open<Target> = serde_json::from_value(written.clone()).unwrap();
    let mut linking = created(card(1), &board("main"), 1);
    linking.event = Event::LinkAdded(LinkAdded {
        link: LinkId::from_str("00000000-0000-0000-0000-000000000001").unwrap(),
        kind: LinkKind::try_from("related".to_owned()).unwrap(),
        target: target.clone(),
    });
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &[linking]).await.unwrap();
    store.finish(unit).await.unwrap();
    let mut reading = fresh.database().begin().await.unwrap();
    let kept: Vec<(String, String)> = sqlx::query_as("SELECT form, locator FROM links")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    drop(reading);
    let replayed = store.replay().await;
    let found = store.linked(r#"{"path":"/notes"}"#).await;
    fresh.remove().await;

    assert_eq!(target, Open::Unknown(written));
    assert_eq!(
        kept,
        [("page".to_owned(), r#"{"path":"/notes"}"#.to_owned())]
    );
    assert_eq!(
        replayed,
        Ok(Replay {
            cards: 1,
            newer: 0,
            lines: 2,
            drifted: Vec::new()
        })
    );
    assert_eq!(found, Ok(Vec::new()));
}

/// An address is kept in the table of links as the text of its JSON, so that a null character, which a text of Postgres cannot hold, is kept as its escape, and no index bounds its length.
///
/// Scenario: the board `main` is kept by hand, the card 1 is created on it, and a unit links it to the address `a`, a null character and `b`, and to an address of a megabyte that does not compress. The table's locators are read, and the cards linked to the long address are found.
///
/// Expected behavior:
/// - the table holds the first address as `"a\u0000b"`, its quotes and its escape as JSON writes them, and the long one as its JSON, two characters longer than it;
/// - the long address finds the card 1.
#[tokio::test]
async fn an_address_is_kept_as_the_text_of_its_json_whatever_its_length() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await;
    appended(&store, card(1), 1).await.unwrap();
    let long = incompressible(1 << 20);
    let links: Vec<Line> = [(1, "a\u{0}b".to_owned()), (2, long.clone())]
        .into_iter()
        .map(|(n, address)| {
            let mut linking = created(card(1), &board("main"), 1);
            linking.event = Event::LinkAdded(LinkAdded {
                link: LinkId::from_str(&format!("00000000-0000-0000-0000-{n:012}")).unwrap(),
                kind: LinkKind::try_from("related".to_owned()).unwrap(),
                target: Target::Address(address).into(),
            });
            linking
        })
        .collect();
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &links).await.unwrap();
    store.finish(unit).await.unwrap();
    let mut reading = fresh.database().begin().await.unwrap();
    let kept: Vec<(String, i32)> =
        sqlx::query_as("SELECT left(locator, 10), length(locator) FROM links ORDER BY link")
            .fetch_all(reading.connection())
            .await
            .unwrap();
    drop(reading);
    let found = store.linked(&long).await;
    fresh.remove().await;

    assert_eq!(
        kept,
        [
            (r#""a\u0000b""#.to_owned(), 10),
            (
                r#""https://e"#.to_owned(),
                i32::try_from(long.len() + 2).unwrap()
            )
        ]
    );
    assert_eq!(found, Ok(vec![card(1)]));
}

/// Creates `card` on `main`, numbered `number`, in a unit of its own, and keeps it.
async fn appended<S: Store>(store: &S, card: CardId, number: u32) -> Result<(), Failure> {
    let main = board("main");
    let unit = store.begin().await?;
    let (unit, _) = store.lock_board(unit, &main).await?;
    let (unit, _) = store.lock(unit, card).await?;
    let (unit, _) = store.now(unit).await?;
    let (unit, _) = store.append(unit, &[created(card, &main, number)]).await?;
    store.finish(unit).await
}

/// Returns the versions of the board's migrations that `fresh`'s history holds, in order.
async fn history(fresh: &Fresh) -> Vec<i64> {
    let mut reading = fresh.database().begin().await.unwrap();
    sqlx::query_scalar("SELECT version FROM board_migrations ORDER BY version")
        .fetch_all(reading.connection())
        .await
        .unwrap()
}
