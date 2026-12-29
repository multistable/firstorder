// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite that keeps two organisations on one database apart, each on a fresh database of the board's shape, twice: with the store run as the callers' database role, one that a row rule binds, and as the migrations' database role, which owns the tables and which no row rule binds, so that the store's own statements, which name their organisation, are held where no rule keeps the rows apart; and shown to run as the database role that a test makes it as.

use board_ports::Store;
use board_ports::suite::{self, Stores, organisation};
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty};
use pg::TestDatabase;

/// The store runs as the database role that a test makes it as, and as the callers' where the test names none.
///
/// Scenario: an empty database of the board's shape is made with no database role named, one with the platform's named and one with the migrations'; a unit of the store on each, one of another organisation's store, and one bound to no organisation, read the role that they run as.
///
/// Expected behavior:
/// - with none named, the three run as the callers' database role; with one named, as that one.
#[tokio::test]
async fn the_store_runs_as_the_database_role_that_it_is_made_as() {
    let made = tokio::join!(
        Empty::create(),
        Empty::create_as(DatabaseRole::Platform),
        Empty::create_as(DatabaseRole::Migrations),
    );
    let mut ran = Vec::new();
    for made in <[_; 3]>::from(made) {
        let empty = made.unwrap();
        for mut unit in [
            empty.store().begin().await.unwrap(),
            empty.store_of(&organisation("beta")).begin().await.unwrap(),
            empty.unbound().await,
        ] {
            let role: String = sqlx::query_scalar("SELECT current_user::text")
                .fetch_one(unit.connection())
                .await
                .unwrap();
            ran.push(role);
        }
        empty.remove().await.unwrap();
    }

    assert_eq!(ran[..3], [TestDatabase::ROLES.callers; 3]);
    assert_eq!(ran[3..6], [TestDatabase::ROLES.platform; 3]);
    assert_eq!(ran[6..], ["firstorder_test_owner"; 3]);
}

/// One card's id lives in two organisations, each with its own head, its own numbers of lines, cards and policies, and its own links.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers(&empty).await;
    empty.remove().await.unwrap();
}

/// One card's id lives in two organisations, each with its own head and numbers, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers(&empty).await;
    empty.remove().await.unwrap();
}

/// A link removed in one organisation stays in another that holds a link of the same id on a card of the same id.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_link_removed_in_one_organisation_stays_in_the_other() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_link_removed_in_one_organisation_stays_in_the_other(&empty).await;
    empty.remove().await.unwrap();
}

/// A link removed in one organisation stays in the other, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_link_removed_in_one_organisation_stays_in_the_other_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_link_removed_in_one_organisation_stays_in_the_other(&empty).await;
    empty.remove().await.unwrap();
}

/// A command's key is its organisation's: one actor's key in one organisation holds nothing of the same actor's same key in another, and each keeps its own receipt under it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_commands_key_is_its_organisations_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_commands_key_is_its_organisations_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A command's key is its organisation's alone, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_commands_key_is_its_organisations_alone_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_commands_key_is_its_organisations_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A command's key waits for its own organisation's units alone: a unit of one organisation that holds an actor's key keeps no unit of another from locking the same actor's same key, and from keeping its receipt under it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_commands_key_waits_for_its_own_organisations_units_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_commands_key_waits_for_its_own_organisations_units_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A command's key waits for its own organisation's units alone, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_commands_key_waits_for_its_own_organisations_units_alone_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_commands_key_waits_for_its_own_organisations_units_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit of another organisation's store, or of a database bound to none, is `Misused` by the store, at every call that takes a unit, and writes nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_another_organisation_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_unit_of_another_organisation_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit of another organisation's store, or of a database bound to none, is `Misused` by the store's own checks, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_another_organisation_is_misused_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_unit_of_another_organisation_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation's lines wait for its own head alone: a unit of one organisation that holds its head keeps no unit of another from numbering and keeping its lines.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_lines_wait_for_its_own_head_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_organisations_lines_wait_for_its_own_head_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation's lines wait for its own head alone, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_lines_wait_for_its_own_head_alone_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_organisations_lines_wait_for_its_own_head_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// The lock that waits for no other unit finds its own organisation's card alone: another organisation's lock of a card of the same id neither has it skipped nor makes it free, and another organisation's card is no card.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_lock_that_does_not_wait_finds_its_organisations_card_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_lock_that_does_not_wait_finds_its_organisations_card_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// The lock that waits for no other unit finds its own organisation's card alone, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_lock_that_does_not_wait_finds_its_organisations_card_alone_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_lock_that_does_not_wait_finds_its_organisations_card_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation's unit reads its own policy in force, its own card with its lines, its own facts of a command and its own card's revision, where another organisation holds a board of the same name and a card of the same id.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisations_policy_facts_and_revisions_are_its_own() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::each_organisations_policy_facts_and_revisions_are_its_own(&empty).await;
    empty.remove().await.unwrap();
}

/// A page gives the lines after its place, each with the board of its card, of the whole log or of one card alone, and none of another organisation's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_page_gives_each_line_with_its_board_or_one_cards_lines_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_page_gives_each_line_with_its_board_or_one_cards_lines_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A page gives none of another organisation's lines, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_page_gives_each_line_with_its_board_or_one_cards_lines_alone_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_page_gives_each_line_with_its_board_or_one_cards_lines_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation's unit reads its own policy in force, card, facts of a command and card's revision, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisations_policy_facts_and_revisions_are_its_own_as_the_migrations_database_role()
{
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::each_organisations_policy_facts_and_revisions_are_its_own(&empty).await;
    empty.remove().await.unwrap();
}
