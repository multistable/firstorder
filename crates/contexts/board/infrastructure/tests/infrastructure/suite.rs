// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite, each on a fresh database of the board's shape.

use board_ports::suite;

use crate::fresh::Fresh;

/// A unit dropped before `finish`, or one that met a failure, writes nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_dropped_or_failed_writes_nothing() {
    let fresh = Fresh::create().await;
    suite::a_unit_dropped_or_failed_writes_nothing(&fresh).await;
    fresh.remove().await;
}

/// A call out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_out_of_the_units_order_is_misused() {
    let fresh = Fresh::create().await;
    suite::a_call_out_of_the_units_order_is_misused(&fresh).await;
    fresh.remove().await;
}

/// A second unit that locks a card that a first unit holds waits until the first ends, then reads the lines that the first kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_on_a_card_waits_for_its_lock_and_reads_the_first_units_lines() {
    let fresh = Fresh::create().await;
    suite::a_second_unit_on_a_card_waits_for_its_lock_and_reads_the_first_units_lines(&fresh).await;
    fresh.remove().await;
}

/// A second unit that locks a board that a first unit holds waits until the first ends, then reads the next number after the first's card.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_on_a_board_waits_for_its_lock_and_reads_its_next_number_anew() {
    let fresh = Fresh::create().await;
    suite::a_second_unit_on_a_board_waits_for_its_lock_and_reads_its_next_number_anew(&fresh).await;
    fresh.remove().await;
}

/// A unit that waits for a lock past the time that the store gives a wait meets `Busy`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_wait_for_a_lock_past_its_time_is_busy() {
    let fresh = Fresh::create().await;
    suite::a_wait_for_a_lock_past_its_time_is_busy(&fresh).await;
    fresh.remove().await;
}

/// A unit's time is read once, after all of its locks and not when it began or asked for its first, and every line that it writes carries it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_units_time_is_read_once_after_its_locks_and_every_line_carries_it() {
    let fresh = Fresh::create().await;
    suite::a_units_time_is_read_once_after_its_locks_and_every_line_carries_it(&fresh).await;
    fresh.remove().await;
}

/// Lines are numbered on from the head, in the order given, with no gap and no number twice; each card's from its revision, from 1.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn lines_are_numbered_on_from_the_head_and_each_cards_from_its_revision() {
    let fresh = Fresh::create().await;
    suite::lines_are_numbered_on_from_the_head_and_each_cards_from_its_revision(&fresh).await;
    fresh.remove().await;
}

/// `lock` reads a card that holds a line of a kind, or of a shape of its kind, that this program does not know as the first such line.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_line_that_a_newer_program_wrote_is_read_by_lock_as_newer() {
    let fresh = Fresh::create().await;
    suite::a_line_that_a_newer_program_wrote_is_read_by_lock_as_newer(&fresh).await;
    fresh.remove().await;
}

/// A board's next number moves on by the cards that a unit creates on it; a board and a number are one card's, and a card's id is one card's on every board.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_boards_next_number_moves_by_the_cards_that_a_unit_creates() {
    let fresh = Fresh::create().await;
    suite::a_boards_next_number_moves_by_the_cards_that_a_unit_creates(&fresh).await;
    fresh.remove().await;
}

/// Policies are numbered from 1 with no gap, `policy` gives the last, a board is kept once, and of two units that keep a policy at once the later meets `Raced`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn policies_are_numbered_from_one_and_a_board_is_kept_once() {
    let fresh = Fresh::create().await;
    suite::policies_are_numbered_from_one_and_a_board_is_kept_once(&fresh).await;
    fresh.remove().await;
}

/// A `seq`, a revision or a board's next number that a unit would take past its bound is `Corrupt`, and the unit writes nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_number_past_its_bound_is_corrupt_and_writes_nothing() {
    let fresh = Fresh::create().await;
    suite::a_number_past_its_bound_is_corrupt_and_writes_nothing(&fresh).await;
    fresh.remove().await;
}
