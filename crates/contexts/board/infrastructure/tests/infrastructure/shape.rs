// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the store: its history of migrations; how a shape that is not whole, a value that does not read and a connection gone read as the store's failures; that each read of the whole log reads one snapshot; how a link's address is kept; and how a link of a form that a newer program wrote is kept.

use std::future::Future;
use std::num::NonZeroU16;
use std::str::FromStr;
use std::time::Duration;

use board_ports::suite::{Stores, board, card, created, incompressible};
use board_ports::{Failure, Line, Replay, Store};
use firstorder_board_infrastructure::testing::Empty;
use firstorder_board_infrastructure::{PostgresStore, migrate};
use pg::{TestDatabase, Timeouts, Transaction};
use serde_json::json;
use wire::Open;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind, Seq, Target};
use wire::log::Event;

/// The board's migrations run once on a database, and a history that does not fit them is `Corrupt`.
///
/// Scenario: a database is brought to the board's shape, and its migrations are run again; then the checksum that its history keeps of the first migration is changed by hand, and they are run once more.
///
/// Expected behavior:
/// - the second run does nothing, and succeeds;
/// - the third is `Corrupt`, saying that the migration 1 has changed since it ran.
#[tokio::test]
async fn the_migrations_run_once_and_a_history_that_does_not_fit_them_is_corrupt() {
    let empty = Empty::create().await.unwrap();

    let again = migrate(empty.database()).await;
    empty
        .kept("UPDATE board_migrations SET checksum = '\\x00' WHERE version = 1")
        .await
        .unwrap();
    let changed = migrate(empty.database()).await;
    empty.remove().await.unwrap();

    assert_eq!(again, Ok(()));
    assert_eq!(
        changed,
        Err(Failure::Corrupt(
            "A history of migrations does not fit them: migration 1 of the history `board_migrations` ran and has since changed.".to_owned()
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
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.kept("CREATE TABLE boards (id text)").await.unwrap();

    let failed = migrate(empty.database()).await;
    let mut reading = empty.database().begin().await.unwrap();
    let history: Option<String> =
        sqlx::query_scalar("SELECT to_regclass('board_migrations')::text")
            .fetch_one(reading.connection())
            .await
            .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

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
/// - a run waits for the lock that the session holds, which the server shows, so that lock is the run's own;
/// - both runs end well;
/// - the history holds each migration once, in order.
#[tokio::test]
async fn two_runs_of_the_migrations_at_once_take_turns_and_run_each_migration_once() {
    let empty = Empty::unshaped(Timeouts {
        lock: TURN,
        idle: TestDatabase::TIMEOUTS.idle,
    })
    .await
    .unwrap();
    let holding = empty.hold_migrations().await.unwrap();

    let (first, second, ended) = tokio::join!(
        migrate(empty.database()),
        migrate(empty.database()),
        let_go_once_waited_for(&empty, holding),
    );
    let versions = history(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!(ended, (true, Ok(())));
    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(versions, [1, 2, 3]);
}

/// A run of the board's migrations that failed keeps no lock, so the next run is not kept waiting.
///
/// Scenario: an empty database already holds a table of the name `boards`, and the board's migrations run on it. A second session takes the run's own lock, which waits until the failed run's transaction has rolled back, in a task of the driver's, and so let it go; it then counts the locks of the advisory kind that other sessions hold. The table is dropped, and the migrations run again while the second session still holds the lock, which it lets go once the run waits for it. Each outcome is asserted as soon as it is read, so that a lock kept by the failed run fails the test at its count, and not at a later read that the lock left without its table.
///
/// Expected behavior:
/// - the first run is `Corrupt`, with the code of a table that already exists, `42P07`;
/// - once the second session holds the run's lock, no other session holds a lock of the advisory kind on the database;
/// - the second run waits for the lock that the second session holds, which the server shows, so that lock is the run's own;
/// - the second run ends well, and the history holds each migration, in order.
#[tokio::test]
async fn a_run_of_the_migrations_that_failed_keeps_no_lock() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.kept("CREATE TABLE boards (id text)").await.unwrap();

    let failed = migrate(empty.database()).await;
    let mut reading = empty.hold_migrations().await.unwrap();
    let held: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND pid <> pg_backend_pid()
        AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    assert_eq!(
        failed,
        Err(Failure::Corrupt("Postgres failed with `42P07`.".to_owned()))
    );
    assert_eq!(held, 0);

    empty.kept("DROP TABLE boards").await.unwrap();
    let (again, waited) = tokio::join!(
        migrate(empty.database()),
        let_go_once_waited_for(&empty, reading),
    );
    assert_eq!(waited, (true, Ok(())));
    assert_eq!(again, Ok(()));
    let versions = history(&empty).await;
    empty.remove().await.unwrap();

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
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    seeded(&empty, &store).await;
    empty.kept("DELETE FROM events").await.unwrap();

    let unit = store.begin().await.unwrap();
    let lineless = store.lock(unit, card(1)).await.err();
    let unread = store.read_card(card(1)).await.err();
    let replayed = store.replay().await;
    empty.kept("DELETE FROM head").await.unwrap();
    let headless = appended(&store, card(2), 2).await.err();
    let unfollowed = store.follow(None, NonZeroU16::MAX).await.err();
    empty.remove().await.unwrap();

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
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    seeded(&empty, &store).await;
    empty.kept("UPDATE events SET body = '{}'").await.unwrap();

    let unit = store.begin().await.unwrap();
    let body = store.lock(unit, card(1)).await.err();
    empty
        .kept(
            "ALTER TABLE boards ALTER COLUMN next_number DROP NOT NULL;
            UPDATE boards SET next_number = NULL",
        )
        .await
        .unwrap();
    let unit = store.begin().await.unwrap();
    let column = store.lock_board(unit, &board("main")).await.err();
    empty.remove().await.unwrap();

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
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let mut unit = store.begin().await.unwrap();
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(unit.connection())
        .await
        .unwrap();
    let mut ending = empty.database().begin().await.unwrap();
    let ended: bool = sqlx::query_scalar("SELECT pg_terminate_backend($1)")
        .bind(pid)
        .fetch_one(ending.connection())
        .await
        .unwrap();
    ending.finish().await.unwrap();

    let lost = store.lock_board(unit, &board("main")).await.err();
    empty.remove().await.unwrap();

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
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    seeded(&empty, &store).await;

    let followed = beside_a_kept_line(&empty, store.follow(None, NonZeroU16::MAX))
        .await
        .unwrap();
    empty.remove().await.unwrap();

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
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    seeded(&empty, &store).await;

    let replayed = beside_a_kept_line(&empty, store.replay()).await;
    empty.remove().await.unwrap();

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
async fn beside_a_kept_line<F: Future>(empty: &Empty, read: F) -> F::Output {
    let mut holding = empty.database().begin().await.unwrap();
    sqlx::raw_sql("LOCK TABLE events IN ACCESS EXCLUSIVE MODE")
        .execute(holding.connection())
        .await
        .unwrap();
    let keep = async move {
        empty.waiting().await;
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
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    seeded(&empty, &store).await;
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
    let mut reading = empty.database().begin().await.unwrap();
    let kept: Vec<(String, String)> = sqlx::query_as("SELECT form, locator FROM links")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    drop(reading);
    let replayed = store.replay().await;
    let found = store.linked(r#"{"path":"/notes"}"#).await;
    empty.remove().await.unwrap();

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
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    seeded(&empty, &store).await;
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
    let mut reading = empty.database().begin().await.unwrap();
    let kept: Vec<(String, i32)> =
        sqlx::query_as("SELECT left(locator, 10), length(locator) FROM links ORDER BY link")
            .fetch_all(reading.connection())
            .await
            .unwrap();
    drop(reading);
    let found = store.linked(&long).await;
    empty.remove().await.unwrap();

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

/// Keeps the board `main` by hand, and creates the card 1 on it through `store`, numbered 1, in a unit of its own.
async fn seeded(empty: &Empty, store: &PostgresStore) {
    empty
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await
        .unwrap();
    appended(store, card(1), 1).await.unwrap();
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

/// Returns the versions of the board's migrations that `empty`'s history holds, in order.
async fn history(empty: &Empty) -> Vec<i64> {
    let mut reading = empty.database().begin().await.unwrap();
    sqlx::query_scalar("SELECT version FROM board_migrations ORDER BY version")
        .fetch_all(reading.connection())
        .await
        .unwrap()
}

/// Lets `holding` go once a session of `empty`'s database waits for a lock, and returns whether a session waited for a lock that `holding` holds, as the server shows it before the lock is let go, with how it was let go: a run of the migrations waits so only where `holding` holds the lock that the run takes first.
async fn let_go_once_waited_for(
    empty: &Empty,
    mut holding: Transaction,
) -> (bool, Result<(), pg::Failure>) {
    empty.waiting().await;
    let waited = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM pg_stat_activity WHERE pg_backend_pid() = ANY (pg_blocking_pids(pid)))",
    )
    .fetch_one(holding.connection())
    .await
    .unwrap();
    (waited, holding.finish().await)
}
