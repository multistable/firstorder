// SPDX-License-Identifier: Apache-2.0
//! The replay that `doctor --replay` runs, on a test database of its own, in the test's own process: a log that folds as kept, a card changed by hand or whose row is gone, a database whose every transaction only reads, a newer program's history and lines, a database that keeps no history of the board's or one behind it, and one that cannot be reached.

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::Empty;
use board_ports::Store;
use board_ports::suite::{board, card, created};
use pg::TestDatabase;
use serde_json::json;
use wire::Code;
use wire::board::{CardId, Replayed};

use super::replayed;
use crate::handed::address;
use crate::refused::parts;
use crate::unreached::NOWHERE;

/// Makes a database of the board's shape that holds the board `main` and the cards 1 and 2 on it, each created by a unit of its own, one line each, in the organisation that `serve` makes as it starts, whose rows `doctor --replay` reads.
async fn two_cards() -> Empty {
    let empty = Empty::create().await.unwrap();
    empty
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await
        .unwrap();
    let store = PostgresStore::new(crate::database::local(empty.database()).unwrap());
    let main = board("main");
    for (number, id) in [(1, card(1)), (2, card(2))] {
        let unit = store.begin().await.unwrap();
        let (unit, _) = store.lock_board(unit, &main).await.unwrap();
        let (unit, _) = store.lock(unit, id).await.unwrap();
        let (unit, _) = store.now(unit).await.unwrap();
        let (unit, _) = store
            .append(unit, &[created(id, &main, number)])
            .await
            .unwrap();
        store.finish(unit).await.unwrap();
    }
    empty
}

/// A log whose every card folds as kept answers how much it folded, and names no card.
///
/// Scenario: two cards are created on a database of the board's shape, one line each, and the database is replayed.
///
/// Expected behavior:
/// - it answers 2 cards, 2 lines, none newer, and no card that drifted.
#[tokio::test]
async fn a_log_that_folds_as_kept_answers_its_counts() {
    let empty = two_cards().await;

    let found = replayed(&address(&empty), TestDatabase::TIMEOUTS).await;
    empty.remove().await.unwrap();

    assert_eq!(
        found.ok(),
        Some((Replayed::new(2, 2, 0).unwrap(), Vec::<CardId>::new()))
    );
}

/// A card whose revision was changed by hand, beside its lines, is named by its id, and the other is not.
///
/// Scenario: two cards are created, one line each; the revision that the store keeps of the first is set by hand to 5; the database is replayed.
///
/// Expected behavior:
/// - it answers 2 cards and 2 lines, none newer, and names the first card alone as drifted.
#[tokio::test]
async fn a_card_changed_by_hand_is_named_by_its_id() {
    let empty = two_cards().await;
    empty
        .kept("UPDATE cards SET revision = 5 WHERE id = '00000000-0000-0000-0000-000000000001'")
        .await
        .unwrap();

    let found = replayed(&address(&empty), TestDatabase::TIMEOUTS).await;
    empty.remove().await.unwrap();

    assert_eq!(
        found.ok(),
        Some((Replayed::new(2, 2, 0).unwrap(), vec![card(1)]))
    );
}

/// A card whose row the store lost, its lines left, is folded and named by its id.
///
/// Scenario: two cards are created, one line each; what the store keeps of the first is removed by hand, in a transaction that passes the tables' references, and its line is left; the database is replayed.
///
/// Expected behavior:
/// - it answers 2 cards and 2 lines, none newer, and names the first card alone as drifted.
#[tokio::test]
async fn a_card_whose_row_is_gone_and_whose_lines_remain_is_named_by_its_id() {
    let empty = two_cards().await;
    empty
        .kept(
            // This setting lets the test's database lose a row that others refer to. It ends with the transaction, and is not the organisation's.
            // ast-grep-ignore: ORG-003
            "SET LOCAL session_replication_role = replica;
            DELETE FROM cards WHERE id = '00000000-0000-0000-0000-000000000001'",
        )
        .await
        .unwrap();

    let found = replayed(&address(&empty), TestDatabase::TIMEOUTS).await;
    empty.remove().await.unwrap();

    assert_eq!(
        found.ok(),
        Some((Replayed::new(2, 2, 0).unwrap(), vec![card(1)]))
    );
}

/// The replay needs no write: it answers on a database whose every transaction only reads, as the reading of a history is held to.
///
/// Scenario: two cards are created, one line each; the database is set so that every transaction of a new session only reads, and it is replayed, through new sessions.
///
/// Expected behavior:
/// - it answers 2 cards and 2 lines, none newer, and no card that drifted.
#[tokio::test]
async fn the_replay_answers_where_every_transaction_only_reads() {
    let empty = two_cards().await;
    empty
        .kept(
            "DO $$ BEGIN
            EXECUTE format('ALTER DATABASE %I SET default_transaction_read_only = on', current_database());
            END $$",
        )
        .await
        .unwrap();

    let found = replayed(&address(&empty), TestDatabase::TIMEOUTS).await;
    empty.remove().await.unwrap();

    assert_eq!(
        found.ok(),
        Some((Replayed::new(2, 2, 0).unwrap(), Vec::<CardId>::new()))
    );
}

/// A newer program's history fits, and a card that holds its line is counted newer and refuses nothing.
///
/// Scenario: two cards are created, one line each; a migration one past the board's last is written by hand into its history, as a newer release would run it, and a line of a kind that this program does not know is written by hand on the second card; the database is replayed.
///
/// Expected behavior:
/// - it answers 1 card folded, the 3 lines read, 1 card newer, and no card that drifted.
#[tokio::test]
async fn a_newer_programs_history_and_lines_are_counted_and_refuse_nothing() {
    let empty = two_cards().await;
    empty.keep_a_later_migration().await.unwrap();
    empty
        .kept(
            "WITH head AS (UPDATE head SET seq = seq + 1 RETURNING seq),
            card AS (UPDATE cards SET revision = revision + 1
                WHERE id = '00000000-0000-0000-0000-000000000002' RETURNING id, revision, board)
            INSERT INTO events (seq, card, revision, board, at, actor, via, kind, v, body, policy, cause, prev, digest, salt)
            SELECT head.seq, card.id, card.revision, card.board, now(), card.id, 'engine', 'card.weighed', 1, '{}', 1, NULL,
                decode(repeat('00', 32), 'hex'), decode(repeat('00', 32), 'hex'), decode(repeat('00', 16), 'hex')
            FROM head, card",
        )
        .await
        .unwrap();

    let found = replayed(&address(&empty), TestDatabase::TIMEOUTS).await;
    empty.remove().await.unwrap();

    assert_eq!(
        found.ok(),
        Some((Replayed::new(1, 3, 1).unwrap(), Vec::<CardId>::new()))
    );
}

/// Returns the number of each of the board's migrations, in order, as the history of a database that ran them all lists them: the board's own list, so that a migration that the board adds changes no test here.
async fn the_boards() -> Vec<i64> {
    let empty = Empty::create().await.unwrap();
    let ran = empty.versions().await.unwrap();
    empty.remove().await.unwrap();
    ran
}

/// A database that keeps none of the board's history is most likely another than the program's: it is refused `usage`, naming each migration, with a fix that sends the caller to the database that `serve` serves on, and nothing is made.
///
/// Scenario: a database of no shape is replayed; then whether it holds any table is asked. The board's migrations are listed from a second database, which ran them all.
///
/// Expected behavior:
/// - the refusal is `usage`, whose message says that the database keeps none of the board's history and that each of the board's migrations has not run, by its number, the last after an `and`, and whose details name the database and those numbers;
/// - its fix says to name the database that `serve` serves on, that `serve` brings a database to the program's tables as it starts, and that `doctor --replay` writes nothing;
/// - the database holds no table after it.
#[tokio::test]
async fn a_database_that_keeps_no_history_of_the_boards_is_refused_and_nothing_is_made() {
    let migrations = the_boards().await;
    let (last, first) = migrations.split_last().unwrap();
    let first: Vec<String> = first.iter().map(i64::to_string).collect();
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();

    let found = replayed(&address(&empty), TestDatabase::TIMEOUTS).await;
    let untouched = empty
        .kept(
            "DO $$ BEGIN
            IF EXISTS (SELECT FROM pg_tables WHERE schemaname = current_schema()) THEN
                RAISE 'a table was made';
            END IF;
            END $$",
        )
        .await;
    empty.remove().await.unwrap();

    let refused = found.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert!(
        message.ends_with(&format!(
            "keeps none of the board's history, so it is not of this program's tables: the board's migrations {} and {last} have not run on it.",
            first.join(", ")
        )),
        "{message}"
    );
    assert_eq!(details["migrations"], json!(migrations));
    assert!(details["database"].is_string(), "{details}");
    assert_eq!(
        fix,
        "Name the database that `serve` serves on: `serve` brings a database to the program's tables as it starts, and `doctor --replay` writes nothing."
    );
    assert_eq!(untouched, Ok(()));
}

/// A database whose history lacks a migration of the board's is the program's, which an earlier program brought where it is: it is refused `usage`, naming the migration, with a fix that says that `serve` brings it to the program's tables unless it refuses it, and that `doctor --replay` writes nothing, and it is left as it was.
///
/// Scenario: two cards are created on a database of the board's shape, and its history is listed; the history's row of the migration 3 is taken out by hand, and the database is replayed; then its history is listed again.
///
/// Expected behavior:
/// - the refusal is `usage`, whose message says that the database is behind this program's tables and that the board's migration 3 has not run, and whose details name the database and the migrations `[3]`;
/// - its fix says that this program's `serve` brings the database to the program's tables as it starts, unless it refuses it, that its refusal then says what to do, and that `doctor --replay` writes nothing, and names no other database;
/// - the history still lists every migration that it listed but the 3.
#[tokio::test]
async fn a_database_whose_history_lacks_a_migration_is_the_programs_and_is_refused() {
    let empty = two_cards().await;
    let mut held = empty.versions().await.unwrap();
    held.retain(|version| *version != 3);
    empty.take_out_the_migration(3).await.unwrap();

    let found = replayed(&address(&empty), TestDatabase::TIMEOUTS).await;
    let after = empty.versions().await.unwrap();
    empty.remove().await.unwrap();

    let refused = found.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert!(
        message.ends_with(
            "is behind this program's tables: the board's migration 3 has not run on it."
        ),
        "{message}"
    );
    assert_eq!(details["migrations"], json!([3]));
    assert!(details["database"].is_string(), "{details}");
    assert_eq!(
        fix,
        "This program's `serve` brings the database to the program's tables as it starts, unless it refuses the database, and its refusal then says what to do. `doctor --replay` writes nothing: run `doctor --replay` again once `serve` has started on the database."
    );
    assert_eq!(after, held);
}

/// A database that cannot be reached is `away`, and its fix says to run `doctor --replay` again.
///
/// Scenario: a database whose socket's folder does not exist is replayed.
///
/// Expected behavior:
/// - the refusal is `away`, whose fix names `doctor --replay`, and whose details name the database by its socket's folder and its name.
#[tokio::test]
async fn a_replay_whose_database_cannot_be_reached_is_away_and_offered_again() {
    let refused = replayed(NOWHERE, TestDatabase::TIMEOUTS)
        .await
        .err()
        .unwrap();

    let (code, _, fix, details) = parts(&refused);
    assert_eq!(code, Code::Away);
    assert!(fix.contains("run `doctor --replay` again"), "{fix}");
    assert_eq!(
        details,
        json!({"database": "/firstorder-no-such-folder/firstorder"})
    );
}
