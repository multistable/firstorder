// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite, each on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds, but for a clause whose doc names another.

use board_ports::suite;
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty};

/// A unit dropped before `finish`, or one that met a failure, writes nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_dropped_or_failed_writes_nothing() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_dropped_or_failed_writes_nothing(&empty).await;
    empty.remove().await.unwrap();
}

/// A call out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_out_of_the_units_order_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_call_out_of_the_units_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A second unit that locks a card that a first unit holds waits until the first ends, then reads the lines that the first kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_on_a_card_waits_for_its_lock_and_reads_the_first_units_lines() {
    let empty = Empty::create().await.unwrap();
    suite::a_second_unit_on_a_card_waits_for_its_lock_and_reads_the_first_units_lines(&empty).await;
    empty.remove().await.unwrap();
}

/// A second unit that locks a board that a first unit holds waits until the first ends, then reads the next number after the first's card.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_on_a_board_waits_for_its_lock_and_reads_its_next_number_anew() {
    let empty = Empty::create().await.unwrap();
    suite::a_second_unit_on_a_board_waits_for_its_lock_and_reads_its_next_number_anew(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit that waits for a lock past the time that the store gives a wait meets `Busy`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_wait_for_a_lock_past_its_time_is_busy() {
    let empty = Empty::create().await.unwrap();
    suite::a_wait_for_a_lock_past_its_time_is_busy(&empty).await;
    empty.remove().await.unwrap();
}

/// A card that no other unit holds is locked at once, read as a lock that waits reads it, and held by its unit until it ends.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_free_card_is_locked_at_once_and_held_until_its_unit_ends() {
    let empty = Empty::create().await.unwrap();
    suite::a_free_card_is_locked_at_once_and_held_until_its_unit_ends(&empty).await;
    empty.remove().await.unwrap();
}

/// A card whose lock another unit holds is skipped at once, with no failure, and the unit that skipped it goes on: to a card of a greater id, never back to the card that it skipped.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_card_that_another_unit_holds_is_skipped_at_once_and_its_unit_goes_on() {
    let empty = Empty::create().await.unwrap();
    suite::a_card_that_another_unit_holds_is_skipped_at_once_and_its_unit_goes_on(&empty).await;
    empty.remove().await.unwrap();
}

/// A card that the store does not hold is no card, at once, and the unit may then create it under its board's lock, as after a lock that waits.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_card_that_the_store_does_not_hold_is_no_card_and_its_unit_may_create_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_card_that_the_store_does_not_hold_is_no_card_and_its_unit_may_create_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit's time is read once, after all of its cards' locks and not when it began or asked for its first, and every line that it writes carries it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_units_time_is_read_once_after_its_locks_and_every_line_carries_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_units_time_is_read_once_after_its_locks_and_every_line_carries_it(&empty).await;
    empty.remove().await.unwrap();
}

/// Lines are numbered on from the head, in the order given, with no gap and no number twice; each card's from its revision, from 1.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn lines_are_numbered_on_from_the_head_and_each_cards_from_its_revision() {
    let empty = Empty::create().await.unwrap();
    suite::lines_are_numbered_on_from_the_head_and_each_cards_from_its_revision(&empty).await;
    empty.remove().await.unwrap();
}

/// A card that holds a line of a kind, or of a shape of its kind, that this program does not know reads as the first such line, through `lock` and `read_card`; a follower is passed the line with its place, and a replay counts the card and leaves it unfolded.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_line_that_a_newer_program_wrote_reads_as_newer_and_a_follower_passes_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_line_that_a_newer_program_wrote_reads_as_newer_and_a_follower_passes_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A line that names no card is kept and read: a follower is passed it with no card, it moves no card's revision, and a replay counts it and folds it into no card.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_line_that_names_no_card_is_fed_and_folds_into_no_card() {
    let empty = Empty::create().await.unwrap();
    suite::a_line_that_names_no_card_is_fed_and_folds_into_no_card(&empty).await;
    empty.remove().await.unwrap();
}

/// A board's next number moves on by the cards that a unit creates on it; a board and a number are one card's, and a card's id is one card's on every board.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_boards_next_number_moves_by_the_cards_that_a_unit_creates() {
    let empty = Empty::create().await.unwrap();
    suite::a_boards_next_number_moves_by_the_cards_that_a_unit_creates(&empty).await;
    empty.remove().await.unwrap();
}

/// Policies are numbered from 1 with no gap, `policy` gives the last, a board is kept once, and of two units that keep a policy at once the later meets `Raced`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn policies_are_numbered_from_one_and_a_board_is_kept_once() {
    let empty = Empty::create().await.unwrap();
    suite::policies_are_numbered_from_one_and_a_board_is_kept_once(&empty).await;
    empty.remove().await.unwrap();
}

/// A `seq`, a revision or a board's next number that a unit would take past its bound is `Corrupt`, and the unit writes nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_number_past_its_bound_is_corrupt_and_writes_nothing() {
    let empty = Empty::create().await.unwrap();
    suite::a_number_past_its_bound_is_corrupt_and_writes_nothing(&empty).await;
    empty.remove().await.unwrap();
}

/// A store whose clock is fixed gives each of its units that time, and every line that they write carries it, as `append` returns it and as the log holds it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_store_whose_clock_is_fixed_gives_each_unit_that_time() {
    let empty = Empty::create().await.unwrap();
    suite::a_store_whose_clock_is_fixed_gives_each_unit_that_time(&empty).await;
    empty.remove().await.unwrap();
}

/// A follower reads the kept lines after its place, in `seq` order and no more than it asked for, with the head; a line whose unit is not kept yet is not read, and the follower reads it from the same place once it is.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_follower_reads_the_kept_lines_after_its_place_within_its_limit() {
    let empty = Empty::create().await.unwrap();
    suite::a_follower_reads_the_kept_lines_after_its_place_within_its_limit(&empty).await;
    empty.remove().await.unwrap();
}

/// A follower beside two writers reads every line once, in `seq` order, however their units and its reads fall.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_follower_beside_writers_reads_every_line_once_in_seq_order() {
    let empty = Empty::create().await.unwrap();
    suite::a_follower_beside_writers_reads_every_line_once_in_seq_order(&empty).await;
    empty.remove().await.unwrap();
}

/// The log holds each line as `append` returned it, each card reads as the fold of the lines that `append` returned for it, and a replay finds no drift until a card as kept is moved off its lines.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role: the clause writes a line of every kind, and the callers' may write none of an engine's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_log_holds_what_append_returned_and_rebuilds_each_card() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::the_log_holds_what_append_returned_and_rebuilds_each_card(&empty).await;
    empty.remove().await.unwrap();
}

/// A replay folds every card that the log holds lines of, and finds one whose row the store lost as drifted.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_replay_folds_every_card_that_the_log_holds_and_finds_one_whose_row_is_gone() {
    let empty = Empty::create().await.unwrap();
    suite::a_replay_folds_every_card_that_the_log_holds_and_finds_one_whose_row_is_gone(&empty)
        .await;
    empty.remove().await.unwrap();
}

/// A capped tag's count is the cards that a create brought on the board on the UTC day of the unit's time with the tag among the tags that it gave: a tag removed since still counts, and neither a tag added since nor a split's pieces do.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_capped_tags_count_is_the_cards_that_a_create_brought_that_day_with_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_capped_tags_count_is_the_cards_that_a_create_brought_that_day_with_it(&empty).await;
    empty.remove().await.unwrap();
}

/// The facts give the reporter of the card that a new card grows out of, and the `seq` of the line that last wrote the cited words, on the card that the command acts on.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_facts_give_the_reporter_grown_out_of_and_the_line_of_the_cited_words() {
    let empty = Empty::create().await.unwrap();
    suite::the_facts_give_the_reporter_grown_out_of_and_the_line_of_the_cited_words(&empty).await;
    empty.remove().await.unwrap();
}

/// A receipt kept under a key is read by a later unit of that actor's key, and of no other; a unit dropped before it finishes keeps none.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_receipt_is_read_under_its_actors_key_alone_and_a_dropped_unit_keeps_none() {
    let empty = Empty::create().await.unwrap();
    suite::a_receipt_is_read_under_its_actors_key_alone_and_a_dropped_unit_keeps_none(&empty).await;
    empty.remove().await.unwrap();
}

/// A second unit that locks a key that a first unit holds waits for it: past the time that the store gives a wait it is `Busy`, and once the first ends it reads what the first kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_of_a_key_waits_for_its_lock_and_reads_the_first_units_receipt() {
    let empty = Empty::create().await.unwrap();
    suite::a_second_unit_of_a_key_waits_for_its_lock_and_reads_the_first_units_receipt(&empty)
        .await;
    empty.remove().await.unwrap();
}

/// A key's calls out of the unit's order are `Misused`, and the order that the port states, the key first and its receipt last, is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_keys_call_out_of_the_units_order_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_keys_call_out_of_the_units_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit reads every line of a card that it locked, in the card's order, its own among them, and reads none of a card that it did not lock or that holds a line that a newer program wrote.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_reads_every_line_of_a_card_that_it_locked_its_own_among_them() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_reads_every_line_of_a_card_that_it_locked_its_own_among_them(&empty).await;
    empty.remove().await.unwrap();
}

/// A card is read by its board and its number, as `read_card` reads it, and none is read where the store holds no card of that number on that board.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_card_is_read_by_its_board_and_its_number() {
    let empty = Empty::create().await.unwrap();
    suite::a_card_is_read_by_its_board_and_its_number(&empty).await;
    empty.remove().await.unwrap();
}

/// The cards that hold a link to an address are found, each once and in the order of their ids: a link counts from the unit that adds it until the unit that removes it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cards_that_hold_a_link_to_an_address_are_found_each_once() {
    let empty = Empty::create().await.unwrap();
    suite::the_cards_that_hold_a_link_to_an_address_are_found_each_once(&empty).await;
    empty.remove().await.unwrap();
}

/// A replay compares each card's links, as its lines fold them, with what the store keeps of them, and finds a card whose kept link was moved off its lines.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_replay_finds_a_link_kept_off_its_cards_lines() {
    let empty = Empty::create().await.unwrap();
    suite::a_replay_finds_a_link_kept_off_its_cards_lines(&empty).await;
    empty.remove().await.unwrap();
}

/// A replay names a card whose lines hold links and whose kept links are all gone, as a program that keeps no table of links leaves it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_replay_finds_a_card_whose_kept_links_are_all_gone() {
    let empty = Empty::create().await.unwrap();
    suite::a_replay_finds_a_card_whose_kept_links_are_all_gone(&empty).await;
    empty.remove().await.unwrap();
}

/// An address is kept whatever its length and its characters: one that holds a null character, and one of several thousand characters that do not compress, are each found by `linked` and by no other address, and a replay finds no drift.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_address_is_kept_and_found_whatever_its_length_and_its_characters() {
    let empty = Empty::create().await.unwrap();
    suite::an_address_is_kept_and_found_whatever_its_length_and_its_characters(&empty).await;
    empty.remove().await.unwrap();
}

/// A refusal of a code that a newer program wrote is read from the key that holds it, and written back under another key with that code, its class and whether to retry as they were written.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_kept_refusal_of_a_newer_code_is_read_and_written_back_with_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_kept_refusal_of_a_newer_code_is_read_and_written_back_with_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A refusal of a code and a class that a newer program wrote is read, and written back with both as they were written.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_kept_refusal_of_a_newer_class_is_read_and_written_back_with_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_kept_refusal_of_a_newer_class_is_read_and_written_back_with_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A command of a name that a newer program wrote is read from the key that holds it as a command that this program does not know, with its receipt.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_kept_command_of_a_newer_name_reads_as_unknown() {
    let empty = Empty::create().await.unwrap();
    suite::a_kept_command_of_a_newer_name_reads_as_unknown(&empty).await;
    empty.remove().await.unwrap();
}

/// A command of a name that this program knows, which it does not read, is read from the key that holds it as a command that this program does not know, as it came.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_kept_command_of_a_known_name_that_does_not_read_is_unknown() {
    let empty = Empty::create().await.unwrap();
    suite::a_kept_command_of_a_known_name_that_does_not_read_is_unknown(&empty).await;
    empty.remove().await.unwrap();
}

/// What a key holds that is not in the published form of a command and its receipt is `Corrupt`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_a_key_holds_out_of_the_published_form_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    suite::what_a_key_holds_out_of_the_published_form_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// A key of 255 characters, the longest, is kept and read back whole.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_key_of_255_characters_is_kept_and_read_back() {
    let empty = Empty::create().await.unwrap();
    suite::a_key_of_255_characters_is_kept_and_read_back(&empty).await;
    empty.remove().await.unwrap();
}
