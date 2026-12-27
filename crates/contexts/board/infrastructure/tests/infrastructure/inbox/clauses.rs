// SPDX-License-Identifier: Apache-2.0
//! The inbox on Postgres, held to each clause of its port's suite, each on a fresh database of the board's shape, twice: with arrivals kept as the callers' database role and taken, and read by the cell's side, as the platform's; and with all of it as the migrations' database role, which no row rule binds.

use board_ports::suite;
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty};

/// One thing told twice is one arrival: the first stands as it was kept, and the repeat draws no number.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, and arrivals taken as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_arrival_told_again_is_the_one_kept_first_and_draws_no_number() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_arrival_told_again_is_the_one_kept_first_and_draws_no_number(&empty).await;
    empty.remove().await.unwrap();
}

/// One thing told twice is one arrival: the first stands as it was kept, and the repeat draws no number: by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_arrival_told_again_is_the_one_kept_first_and_draws_no_number_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_arrival_told_again_is_the_one_kept_first_and_draws_no_number(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation's arrivals are numbered from 1 with none left out, and one key may name an arrival in each of two.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, and arrivals taken as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisation_numbers_its_arrivals_from_one_with_none_left_out() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::each_organisation_numbers_its_arrivals_from_one_with_none_left_out(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation's arrivals are numbered from 1 with none left out, and one key may name an arrival in each of two: by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisation_numbers_its_arrivals_from_one_with_none_left_out_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::each_organisation_numbers_its_arrivals_from_one_with_none_left_out(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units at once that keep arrivals of one organisation, the second waits and numbers on from the first.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, and arrivals taken as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_that_keeps_an_arrival_waits_and_numbers_on_from_the_first() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_second_unit_that_keeps_an_arrival_waits_and_numbers_on_from_the_first(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units at once that keep arrivals of one organisation, the second waits and numbers on from the first: by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_that_keeps_an_arrival_waits_and_numbers_on_from_the_first_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_second_unit_that_keeps_an_arrival_waits_and_numbers_on_from_the_first(&empty).await;
    empty.remove().await.unwrap();
}

/// Arrivals are read in the order of their numbers, and each is taken once.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, and arrivals taken as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn arrivals_are_read_in_order_and_each_is_taken_once() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::arrivals_are_read_in_order_and_each_is_taken_once(&empty).await;
    empty.remove().await.unwrap();
}

/// Arrivals are read in the order of their numbers, and each is taken once: by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn arrivals_are_read_in_order_and_each_is_taken_once_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::arrivals_are_read_in_order_and_each_is_taken_once(&empty).await;
    empty.remove().await.unwrap();
}

/// An arrival taken in a unit that was dropped stands whole, and those after it are taken past it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, and arrivals taken as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_arrival_whose_unit_was_dropped_stands_and_the_next_is_taken_past_it() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_arrival_whose_unit_was_dropped_stands_and_the_next_is_taken_past_it(&empty).await;
    empty.remove().await.unwrap();
}

/// An arrival taken in a unit that was dropped stands whole, and those after it are taken past it: by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_arrival_whose_unit_was_dropped_stands_and_the_next_is_taken_past_it_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_arrival_whose_unit_was_dropped_stands_and_the_next_is_taken_past_it(&empty).await;
    empty.remove().await.unwrap();
}

/// The cell's side reads the number of every organisation's newest arrival.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, and arrivals taken as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cells_side_reads_every_organisations_newest_arrival() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::the_cells_side_reads_every_organisations_newest_arrival(&empty).await;
    empty.remove().await.unwrap();
}

/// The cell's side reads the number of every organisation's newest arrival: by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cells_side_reads_every_organisations_newest_arrival_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::the_cells_side_reads_every_organisations_newest_arrival(&empty).await;
    empty.remove().await.unwrap();
}

/// A call of the inbox out of the unit's order is `Misused`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, and arrivals taken as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_inbox_out_of_the_units_order_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_call_of_the_inbox_out_of_the_units_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A call of the inbox out of the unit's order is `Misused`: by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_inbox_out_of_the_units_order_is_misused_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_call_of_the_inbox_out_of_the_units_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A call of the inbox in a unit of another organisation, or of none, is `Misused`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, and arrivals taken as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_inbox_in_another_organisations_unit_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_call_of_the_inbox_in_another_organisations_unit_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A call of the inbox in a unit of another organisation, or of none, is `Misused`: by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_inbox_in_another_organisations_unit_is_misused_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_call_of_the_inbox_in_another_organisations_unit_is_misused(&empty).await;
    empty.remove().await.unwrap();
}
