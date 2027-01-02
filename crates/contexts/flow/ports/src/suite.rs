// SPDX-License-Identifier: Apache-2.0
//! The suite that every store is held to, the same for each database: each clause is a function that a store's tests call with what [`Stores`] gives them, and that asserts for them. It drives no runtime and starts no thread: what runs two units at once, and what shows that a unit waits, are the store's tests' own.

mod apart;
mod attempts;
mod attempts_apart;
mod cell;
mod claims;
mod due;
mod failing;
mod given;
mod lease;
mod order;
mod pools;
mod pools_apart;
mod stores;
mod taken;
mod waits;

pub use apart::{
    a_place_made_before_any_line_is_none_until_its_first_move,
    a_unit_of_another_organisation_or_of_none_is_misused,
    one_cards_id_is_due_in_each_of_two_organisations_at_its_own_time,
    the_engine_has_a_place_of_its_own_in_each_organisation,
};
pub use attempts::heard::{
    a_call_of_its_pool_tells_nothing_of_what_an_attempt_reported,
    a_report_is_told_as_heard_until_its_claim_lapses,
    an_attempt_that_was_asked_to_go_before_it_was_heard_is_never_told_as_heard,
    what_a_turn_does_is_told_since_its_reports_say_it_in_the_same_words,
};
pub use attempts::marked::{
    a_mark_out_of_its_organisation_or_of_the_units_order_is_misused,
    an_attempt_marked_as_stopped_stays_stopped_since_the_first_mark,
};
pub use attempts::reported::{
    a_report_is_kept_in_its_own_organisation_alone,
    a_report_is_kept_on_its_attempt_beside_those_before_it,
    a_report_out_of_the_units_order_is_misused,
    a_unit_that_locks_an_attempt_alone_waits_for_each_that_holds_it,
    what_an_attempt_reported_is_read_with_its_claim,
};
pub use attempts::shared::{
    a_call_of_the_turn_hosts_out_of_order_is_misused,
    a_unit_shares_an_attempt_of_its_own_organisation_alone,
    an_attempt_that_a_unit_shares_is_read_as_it_stands,
    units_that_share_an_attempt_wait_for_a_change_of_it_alone,
};
pub use attempts::unlogged::{
    what_has_yet_to_stop_is_what_a_pool_claimed,
    what_no_line_says_of_a_card_is_read_as_the_store_keeps_it,
    what_no_line_says_of_a_card_is_read_in_its_own_organisation_alone,
};
pub use attempts::{
    a_second_unit_waits_for_the_lock_of_a_cards_attempts,
    a_stopped_attempt_stands_and_says_since_when, a_turn_has_one_attempt_at_a_time,
    an_attempt_whose_claim_lapsed_stands_and_is_stopped_at_no_time,
    an_offer_goes_to_the_first_pool_made_unless_the_organisation_is_paused,
    an_offer_is_found_once_its_engine_signed_it, an_order_written_anew_has_no_signature,
    the_cards_of_the_offers_that_no_engine_signed_are_read_once_by_their_ids,
};
pub use attempts_apart::{
    a_call_of_the_attempts_out_of_order_is_misused,
    a_unit_that_is_not_the_attempts_organisations_is_misused,
    one_turn_has_an_attempt_in_each_of_two_organisations_apart,
};
pub use cell::the_cells_side_reads_every_organisations_place_and_which_hold_cards_due;
pub use claims::{
    a_call_of_the_claims_out_of_order_is_misused,
    a_pool_claims_the_offers_of_each_kind_in_the_order_that_it_is_given,
    a_pool_could_claim_an_offer_that_it_has_a_free_slot_for,
    every_kind_of_session_has_its_slots_and_its_offers,
    one_turns_attempt_is_claimed_in_each_of_two_organisations_apart,
    units_that_share_the_organisations_row_wait_for_a_pause_alone,
};
pub use due::{
    a_call_of_the_effects_out_of_order_is_misused,
    a_card_made_due_keeps_its_earliest_due_time_and_the_place_moves_with_it,
    a_card_that_a_pause_kept_back_is_made_due_once_and_no_other_is,
    a_card_that_found_no_pool_is_due_once_its_organisation_has_one,
    a_consents_effect_is_due_while_the_forge_rests,
    a_consents_effect_is_kept_apart_from_a_cards_of_the_same_id,
    a_due_time_is_kept_to_the_microsecond_up_to_the_greatest_time,
    a_second_unit_waits_for_an_effect_and_reads_what_the_first_kept,
    a_unit_that_is_not_the_effects_organisations_is_misused,
    an_effect_is_kept_as_its_tries_leave_it_until_it_is_removed,
    each_card_that_has_an_attempt_is_made_due_and_no_other_is,
    one_card_owes_an_effect_in_each_of_two_organisations_apart,
    the_cards_due_by_a_time_are_read_earliest_first_within_the_limit,
    the_cells_side_finds_an_organisation_that_owes_an_effect_alone,
    the_effects_due_by_a_time_are_read_as_their_next_try_may_begin,
};
pub use failing::{
    a_card_keeps_since_when_it_failed_beside_when_it_is_due,
    a_due_time_kept_clears_since_when_the_card_failed,
};
pub use given::{ORGANISATION, at, by_token, card, found, lease, queued, runner, signed};
pub use lease::{
    a_lease_given_back_is_claimed_at_once_under_a_greater_number,
    a_lease_is_claimed_only_once_the_last_has_run_out_and_renewed_only_before,
    a_leases_number_is_never_given_twice,
    a_unit_of_an_engine_whose_lease_another_claimed_keeps_nothing,
    giving_back_a_lease_that_another_claimed_since_or_that_ran_out_changes_nothing,
    of_two_claims_at_once_the_second_waits_and_finds_the_lease_claimed,
};
pub use order::a_call_out_of_the_units_order_is_misused;
pub use pools::proof::a_pools_proof_is_read_by_itself_with_the_time;
pub use pools::queue::{
    the_priority_of_an_offer_changes_while_no_pool_claimed_it,
    what_orders_an_offer_is_kept_with_it_and_read_as_its_queue,
};
pub use pools::{
    a_pause_is_kept_whole_until_it_is_resumed, a_pool_is_kept_once_by_its_id,
    a_pool_kept_with_none_active_has_none_until_one_is_kept,
    a_second_unit_waits_for_the_pools_locks, the_runner_kept_last_is_its_pools_active_one,
};
pub use pools_apart::{
    a_call_of_the_pools_out_of_order_is_misused,
    a_unit_that_is_not_the_pools_organisations_is_misused,
    an_organisation_has_a_pool_once_one_is_kept_in_it,
    one_pools_id_is_kept_in_each_of_two_organisations_apart,
};
pub use stores::Stores;
pub use taken::{
    an_attempt_that_is_gone_is_removed_by_its_number,
    the_failures_of_one_arrival_are_counted_until_another_fails,
    what_the_engine_has_taken_moves_only_forward_beside_what_it_followed,
};
pub use waits::{
    a_place_at_none_holds_no_lock_and_a_later_move_goes_only_past_another_writers,
    a_second_fence_waits_for_the_first_and_reads_what_it_kept,
    a_wait_for_the_fleet_past_its_time_is_busy,
};
