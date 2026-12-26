// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite that keeps two organisations on one database apart, each on a fresh database of the board's shape.

use board_ports::suite;
use firstorder_board_infrastructure::testing::Empty;

/// One card's id lives in two organisations, each with its own head, its own numbers of lines, cards and policies, and its own links.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers() {
    let empty = Empty::create().await.unwrap();
    suite::one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers(&empty).await;
    empty.remove().await.unwrap();
}

/// A link removed in one organisation stays in another that holds a link of the same id on a card of the same id.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_link_removed_in_one_organisation_stays_in_the_other() {
    let empty = Empty::create().await.unwrap();
    suite::a_link_removed_in_one_organisation_stays_in_the_other(&empty).await;
    empty.remove().await.unwrap();
}

/// A command's key is its organisation's: one actor's key in one organisation holds nothing of the same actor's same key in another, and each keeps its own receipt under it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_commands_key_is_its_organisations_alone() {
    let empty = Empty::create().await.unwrap();
    suite::a_commands_key_is_its_organisations_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit of another organisation's store, or of a database bound to none, is `Misused` by the store, at every call that takes a unit, and writes nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_another_organisation_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_of_another_organisation_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation's lines wait for its own head alone: a unit of one organisation that holds its head keeps no unit of another from numbering and keeping its lines.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_lines_wait_for_its_own_head_alone() {
    let empty = Empty::create().await.unwrap();
    suite::an_organisations_lines_wait_for_its_own_head_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// The lock that waits for no other unit finds its own organisation's card alone: another organisation's lock of a card of the same id neither has it skipped nor makes it free, and another organisation's card is no card.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_lock_that_does_not_wait_finds_its_organisations_card_alone() {
    let empty = Empty::create().await.unwrap();
    suite::a_lock_that_does_not_wait_finds_its_organisations_card_alone(&empty).await;
    empty.remove().await.unwrap();
}
