// SPDX-License-Identifier: Apache-2.0
//! The suite that every store is held to, the same for each database: each clause is a function that a store's tests call with what [`Stores`] gives them, and that asserts for them. It drives no runtime and starts no thread: what runs two units at once, and what shows that a unit waits, are the store's tests' own.

mod actors;
mod apart;
mod given;
mod organisations;
mod platform;
mod stores;
mod tokens;

pub use actors::{
    an_address_keeps_the_first_id_given_for_it, the_actors_asked_are_those_that_a_unit_kept,
};
pub use apart::{
    a_store_is_its_own_organisations_alone,
    a_token_is_refused_for_the_platform_of_its_own_organisation,
    a_unit_of_another_organisation_or_of_none_is_misused,
    an_organisations_actors_and_tokens_are_not_found_under_another,
    each_organisation_keeps_a_platform_of_its_own,
    one_organisations_tokens_lock_keeps_no_other_waiting,
};
pub use given::{actor, at, email, token};
pub use organisations::{
    a_removed_organisation_is_never_made_again,
    a_unit_makes_one_organisation_and_keeps_members_in_it_alone,
    an_organisation_is_made_once_in_a_unit_bound_to_it,
    of_two_units_that_make_one_organisation_at_once_the_second_finds_it_kept,
};
pub use platform::{
    a_token_kept_for_the_platforms_actor_is_corrupt, the_platform_keeps_the_first_id_given_for_it,
};
pub use stores::Stores;
pub use tokens::{
    a_token_is_live_for_any_owner_asked,
    a_token_is_live_until_its_type_has_lasted_by_the_units_time,
    a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock,
    a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt, a_token_kept_twice_is_corrupt,
    a_token_kept_without_the_tokens_lock_is_misused,
    of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live,
};
