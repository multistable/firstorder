// SPDX-License-Identifier: Apache-2.0
//! The suite that every store is held to, the same for each database: each clause is a function that a store's tests call with what [`Stores`] gives them, and that asserts for them. Beside it, [`Twisted`] wraps a store and twists one of its calls, for the tests of a store's callers. It drives no runtime and starts no thread: what runs two units at once, and what shows that a unit waits, are the store's tests' own.

mod apart;
mod facts;
mod follow;
mod given;
mod inbox;
mod lines;
mod lookups;
mod numbers;
mod policies;
mod rebuild;
mod receipts;
mod stores;
mod time;
mod units;
mod waits;

pub use apart::{
    a_commands_key_is_its_organisations_alone,
    a_commands_key_waits_for_its_own_organisations_units_alone,
    a_link_removed_in_one_organisation_stays_in_the_other,
    a_lock_that_does_not_wait_finds_its_organisations_card_alone,
    a_unit_of_another_organisation_is_misused, an_organisations_lines_wait_for_its_own_head_alone,
    an_organisations_policy_and_objects_wait_for_its_own_lock_alone,
    each_organisations_policy_facts_and_revisions_are_its_own,
    one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers,
};
pub use facts::{
    a_capped_tags_count_goes_past_a_line_that_does_not_read,
    a_capped_tags_count_is_the_cards_that_a_create_brought_that_day_with_it,
    the_facts_give_the_reporter_of_the_card_grown_out_of,
};
pub use follow::{
    a_follower_beside_writers_reads_every_line_once_in_seq_order,
    a_follower_reads_the_kept_lines_after_its_place_within_its_limit,
    a_line_without_a_number_fails_the_read,
    a_page_gives_each_line_with_its_board_or_one_cards_lines_alone,
    the_cells_side_reads_every_organisations_head,
};
pub use given::{board, card, created, created_on, incompressible, organisation};
pub use inbox::{
    a_call_of_the_inbox_in_another_organisations_unit_is_misused,
    a_call_of_the_inbox_out_of_the_units_order_is_misused,
    a_second_unit_that_keeps_an_arrival_waits_and_numbers_on_from_the_first,
    an_arrival_told_again_is_the_one_kept_first_and_draws_no_number,
    an_arrival_whose_unit_was_dropped_stands_and_the_next_is_taken_past_it,
    arrivals_are_read_in_order_and_each_is_taken_once,
    each_organisation_numbers_its_arrivals_from_one_with_none_left_out,
    the_cells_side_reads_every_organisations_newest_arrival,
};
pub use lines::{
    a_line_changed_or_taken_out_by_hand_is_found_at_its_place,
    a_line_taken_from_the_logs_end_shows_against_its_head,
    a_line_with_no_canonical_text_is_misused_and_nothing_is_kept,
    a_row_that_is_no_line_is_reported_broken_with_its_number,
    a_unit_reads_every_line_of_a_card_that_it_locked_its_own_among_them,
    each_line_is_kept_with_its_digest_and_that_of_the_line_before_it,
    each_organisations_lines_are_a_chain_of_their_own,
    of_two_units_at_once_the_second_carries_on_from_the_firsts_line,
};
pub use lookups::{
    a_card_is_read_by_its_board_and_its_number, a_cards_asks_are_listed_whomever_they_wait_for,
    a_list_read_while_cards_are_written_tells_none_twice,
    a_list_tells_what_a_cards_lines_fold_into_whatever_text_they_hold,
    a_person_is_listed_the_asks_that_wait_for_them_and_no_other,
    a_reader_is_listed_and_counted_the_open_cards_that_they_read_and_no_other,
    a_replay_finds_a_card_whose_kept_links_are_all_gone,
    a_replay_finds_a_link_kept_off_its_cards_lines,
    a_turn_was_begun_where_its_organisations_log_holds_a_start,
    a_unit_begun_on_a_card_reads_it_and_its_lines_at_one_moment,
    an_address_is_kept_and_found_whatever_its_length_and_its_characters,
    asks_are_listed_by_when_each_was_put_a_page_at_a_time,
    each_filter_narrows_a_list_and_its_counts_but_the_role_its_page_alone,
    the_cards_that_hold_a_link_to_an_address_are_found_each_once,
};
pub use numbers::{
    a_boards_next_number_moves_by_the_cards_that_a_unit_creates,
    a_number_past_its_bound_is_corrupt_and_writes_nothing,
    lines_are_numbered_on_from_the_head_and_each_cards_from_its_revision,
};
pub use policies::{
    a_policy_and_an_object_are_read_at_one_moment, a_policy_is_read_with_one_collections_objects,
    a_second_unit_that_locks_the_policy_waits_and_keeps_its_own_after_the_firsts,
    an_object_is_read_as_the_last_unit_kept_it_with_the_last_policy,
    policies_are_numbered_from_one_and_a_board_is_kept_once,
};
pub use rebuild::{
    a_replay_folds_every_card_that_the_log_holds_and_finds_one_whose_row_is_gone,
    the_log_holds_what_append_returned_and_rebuilds_each_card,
};
pub use receipts::{
    a_kept_command_of_a_known_name_that_does_not_read_is_unknown,
    a_kept_command_of_a_newer_name_reads_as_unknown,
    a_kept_refusal_of_a_newer_class_is_read_and_written_back_with_it,
    a_kept_refusal_of_a_newer_code_is_read_and_written_back_with_it,
    a_key_of_255_characters_is_kept_and_read_back, a_keys_call_out_of_the_units_order_is_misused,
    a_receipt_is_read_under_its_actors_key_alone_and_a_dropped_unit_keeps_none,
    a_second_unit_of_a_key_waits_for_its_lock_and_reads_the_first_units_receipt,
    what_a_key_holds_out_of_the_published_form_is_corrupt,
};
pub use stores::{ByHand, Stores, Twist, Twisted};
pub use time::{
    a_store_whose_clock_is_fixed_gives_each_unit_that_time,
    a_units_time_is_read_once_after_its_locks_and_every_line_carries_it,
};
pub use units::{
    a_call_out_of_the_units_order_is_misused,
    a_line_that_a_newer_program_wrote_reads_as_newer_and_a_follower_passes_it,
    a_line_that_names_no_card_is_appended_and_moves_no_revision,
    a_line_that_names_no_card_is_fed_and_folds_into_no_card,
    a_unit_dropped_or_failed_writes_nothing,
};
pub use waits::{
    a_card_that_another_unit_holds_is_skipped_at_once_and_its_unit_goes_on,
    a_card_that_the_store_does_not_hold_is_no_card_and_its_unit_may_create_it,
    a_free_card_is_locked_at_once_and_held_until_its_unit_ends,
    a_second_unit_on_a_board_waits_for_its_lock_and_reads_its_next_number_anew,
    a_second_unit_on_a_card_waits_for_its_lock_and_reads_the_first_units_lines,
    a_wait_for_a_lock_past_its_time_is_busy,
};
