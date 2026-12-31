// SPDX-License-Identifier: Apache-2.0
//! The cell's side of the store on Postgres, held to the clause of its port's suite as the platform's database role and as the migrations' database role, and to what only Postgres shows of it: the callers' database role reads no head by it, the platform's writes none where it is bound to no organisation, and a row that does not read as its type is corrupt.

use board_ports::suite::{self, Stores};
use board_ports::{Cell, Failure};
use firstorder_board_infrastructure::PostgresCell;
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty};
use pg::{Failure as Postgres, TestDatabase};
use sqlx::AssertSqlSafe;

/// The cell's side reads the head of every organisation's log, by the organisations' ids, of what units kept alone, while each organisation's own store reads its own alone.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the cell's side run as the platform's database role, which reaches every organisation's head by the row rule's read across organisations, and each organisation's store as the callers', which a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cells_side_reads_every_organisations_head() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::the_cells_side_reads_every_organisations_head(&empty).await;
    empty.remove().await.unwrap();
}

/// The cell's side reads the head of every organisation's log, by the store's own statement, as the migrations' database role runs it, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the cell's side and each organisation's store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cells_side_reads_every_organisations_head_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::the_cells_side_reads_every_organisations_head(&empty).await;
    empty.remove().await.unwrap();
}

/// The cell's side reads every organisation's head as the platform's database role alone: as the callers', which holds the same right to read the table, it reads none, since no row rule gives that role a read across organisations. It gives an organisation whose log holds no line with no head, where a head of 0 is kept for it.
///
/// Scenario: on an empty database of the board's shape, which keeps the head of `local` at 0 as the board's first migration made it, `acme`'s head is kept by hand at 4; the cell's side reads the heads as each of the board's two database roles.
///
/// Expected behavior:
/// - as the platform's, `acme`'s head is 4 and `local`'s is none;
/// - as the callers', no organisation is read.
#[tokio::test]
async fn the_platforms_database_role_alone_reads_every_organisations_head() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept("INSERT INTO head (org, seq) VALUES ('acme', 4)")
        .await
        .unwrap();
    let mut read = Vec::new();
    for role in [DatabaseRole::Platform, DatabaseRole::Callers] {
        let cell = PostgresCell::new(empty.as_role(role));
        read.push(numbers(&cell).await);
    }
    empty.remove().await.unwrap();

    let every = vec![("acme".to_owned(), Some(4)), ("local".to_owned(), None)];
    assert_eq!(read, [Ok(every), Ok(vec![])]);
}

/// The cell's side runs as the platform's database role beside a store that the row rule binds, and as the migrations' beside a store that runs as it.
///
/// Scenario: an empty database of the board's shape is made with no database role named, one with the callers' named and one with the migrations'; on each, the platform's database role is refused the reading of the heads, by hand; the cell's side then reads them.
///
/// Expected behavior:
/// - with none named, and with the callers' named, the read is `Corrupt`, with the code of a right not held, `42501`;
/// - with the migrations' named, it reads `local`'s head as none.
#[tokio::test]
async fn the_cells_side_runs_as_the_platforms_database_role_beside_a_store_that_the_rule_binds() {
    let mut read = Vec::new();
    for made in [
        Empty::create().await,
        Empty::create_as(DatabaseRole::Callers).await,
        Empty::create_as(DatabaseRole::Migrations).await,
    ] {
        let empty = made.unwrap();
        empty
            .kept("REVOKE SELECT ON head FROM firstorder_test_platform")
            .await
            .unwrap();
        read.push(numbers(&empty.cell()).await);
        empty.remove().await.unwrap();
    }

    let not_held = Err(Failure::Corrupt("Postgres failed with `42501`.".to_owned()));
    let local = Ok(vec![("local".to_owned(), None)]);
    assert_eq!(read, [not_held.clone(), not_held, local]);
}

/// The platform's read of every organisation's head is a read alone: bound to no organisation, that database role moves no head, and makes none.
///
/// Scenario: on an empty database of the board's shape, which keeps the head of `local` at 0, the platform's database role, in a transaction bound to no organisation, moves every head to 9; then, in another, it keeps a head of `acme`.
///
/// Expected behavior:
/// - the move reaches no row;
/// - the keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn the_platforms_database_role_bound_to_none_writes_no_head() {
    let empty = Empty::create().await.unwrap();
    let database = empty.as_role(DatabaseRole::Platform);
    let mut wrote = Vec::new();
    for statement in [
        "UPDATE head SET seq = 9",
        "INSERT INTO head (org, seq) VALUES ('acme', 9)",
    ] {
        let mut unit = database.begin().await.unwrap();
        let ran = sqlx::query(statement).execute(unit.connection()).await;
        wrote.push(
            ran.map(|done| done.rows_affected())
                .map_err(|error| TestDatabase::code(&Postgres::of(&error))),
        );
    }
    empty.remove().await.unwrap();

    assert_eq!(wrote, [Ok(0), Err("42501".to_owned())]);
}

/// A row of the heads that does not read as its type is corrupt, whichever organisation's it is, and the read answers no other's: a head below 0, and an organisation whose id is none.
///
/// Scenario: for each of the two, on an empty database of the board's shape, `acme`'s head is kept by hand at 4 and the row beside it; the cell's side reads the heads.
///
/// Expected behavior:
/// - each read is `Corrupt`, and says what does not read, and of the head below 0 that it is `beta`'s.
#[tokio::test]
async fn a_head_that_does_not_read_as_its_type_is_corrupt() {
    let mut read = Vec::new();
    for row in ["('beta', -1)", "('No Id', 1)"] {
        let empty = Empty::create().await.unwrap();
        let mut unit = empty.database().begin().await.unwrap();
        let rows = format!("INSERT INTO head (org, seq) VALUES ('acme', 4), {row}");
        sqlx::query(AssertSqlSafe(rows))
            .execute(unit.connection())
            .await
            .unwrap();
        unit.finish().await.unwrap();
        read.push(numbers(&empty.cell()).await);
        empty.remove().await.unwrap();
    }

    let corrupt = [
        "The head of the organisation `beta`, -1, is no line's number.",
        "`No Id` is no organisation's id: an id is a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens.",
    ];
    assert_eq!(
        read,
        corrupt.map(|sentence| Err(Failure::Corrupt(sentence.to_owned())))
    );
}

/// Returns each organisation that `cell` reads, by its id, with its head's number, in the read's order.
async fn numbers(cell: &PostgresCell) -> Result<Vec<(String, Option<u64>)>, Failure> {
    let heads = cell.heads().await?;
    Ok(heads
        .into_iter()
        .map(|(id, head)| (id.to_string(), head.map(|head| head.get().get())))
        .collect())
}
