// SPDX-License-Identifier: Apache-2.0
//! The suite that every store is held to, the same for each database: each clause is a function that a store's tests call with what [`Stores`] gives them, and that asserts for them. It drives no runtime and starts no thread: what runs two units at once, and what shows that a unit waits, are the store's tests' own.

mod given;
mod numbers;
mod order;
mod policies;
mod stores;
mod time;
mod units;
mod waits;

pub use given::{board, card, created};
pub use numbers::{
    a_boards_next_number_moves_by_the_cards_that_a_unit_creates,
    a_number_past_its_bound_is_corrupt_and_writes_nothing,
    lines_are_numbered_on_from_the_head_and_each_cards_from_its_revision,
};
pub use order::a_call_out_of_the_units_order_is_misused;
pub use policies::policies_are_numbered_from_one_and_a_board_is_kept_once;
pub use stores::{ByHand, Stores};
pub use time::a_units_time_is_read_once_after_its_locks_and_every_line_carries_it;
pub use units::{
    a_line_that_a_newer_program_wrote_is_read_by_lock_as_newer,
    a_unit_dropped_or_failed_writes_nothing,
};
pub use waits::{
    a_second_unit_on_a_board_waits_for_its_lock_and_reads_its_next_number_anew,
    a_second_unit_on_a_card_waits_for_its_lock_and_reads_the_first_units_lines,
    a_wait_for_a_lock_past_its_time_is_busy,
};
