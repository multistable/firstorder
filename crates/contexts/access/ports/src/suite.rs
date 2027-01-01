// SPDX-License-Identifier: Apache-2.0
//! The suite that every store is held to, the same for each database: each clause is a function that a store's tests call with what [`Stores`] gives them, and that asserts for them. It drives no runtime and starts no thread: what runs two units at once, and what shows that a unit waits, are the store's tests' own.
//!
//! Beside it, the suite that every issuer is held to: the clauses that its tests call with what [`Issuers`] gives them; and the suite of the issuers of workloads, with what [`Vouching`] gives.

mod actors;
mod apart;
mod automations;
mod browsers;
mod callers;
mod given;
mod grants;
mod installations;
mod issuer;
mod organisations;
mod platform;
mod requests;
mod sign_in;
mod stores;
mod tokens;

pub use actors::{
    an_address_keeps_the_first_id_given_for_it, the_actors_asked_are_those_that_a_unit_kept,
};
pub use apart::{
    a_grant_that_another_organisation_keeps_is_not_revoked, a_store_is_its_own_organisations_alone,
    a_token_is_refused_for_the_platform_of_its_own_organisation,
    a_unit_of_another_organisation_or_of_none_is_misused,
    an_organisations_actors_and_tokens_are_not_found_under_another,
    an_organisations_grants_are_not_found_under_another,
    each_organisation_keeps_a_platform_of_its_own, each_organisation_keeps_agents_of_its_own,
    one_organisations_grants_lock_keeps_no_other_waiting,
    one_organisations_tokens_lock_keeps_no_other_waiting,
};
pub use automations::{
    an_automation_is_kept_once_by_its_id_in_each_organisation,
    an_automation_kept_without_the_tokens_lock_is_misused,
    an_automation_of_an_actor_that_is_kept_already_is_corrupt,
    no_automation_is_kept_in_an_organisation_that_is_not_there,
};
pub use browsers::{
    a_removed_organisations_sign_ins_are_not_found,
    a_sign_in_ends_when_it_is_signed_out_of_and_no_other_does,
    a_sign_in_is_not_found_under_another_organisation,
    a_sign_in_kept_or_every_one_ended_without_the_tokens_lock_is_misused,
    a_sign_in_of_whoever_is_no_member_is_corrupt, a_sign_in_unused_for_twelve_hours_is_not_found,
    each_sign_in_of_a_member_ends_at_once, known_as, signed_in,
};
pub use callers::{
    a_sign_in_gives_its_own_members_address_and_its_own_end,
    a_token_gives_its_own_actors_address_and_its_own_end,
    nothing_is_told_by_a_credential_that_is_not_the_organisations,
};
pub use given::{
    LONG_AGO, actor, address_of, at, at_board, email, keep_automations_token, keep_persons_token,
    keep_pools_token, members, token,
};
pub use grants::{
    a_grant_given_or_revoked_by_an_actor_that_no_unit_kept_is_corrupt,
    a_grant_is_kept_and_read_until_it_is_revoked,
    a_grant_kept_or_revoked_without_the_grants_lock_is_misused, a_grant_kept_twice_is_corrupt,
    a_grant_to_an_actor_who_is_no_member_is_corrupt,
    a_grant_to_whom_or_at_a_place_not_known_is_corrupt, a_grants_lock_not_given_in_time_is_busy,
    a_revoked_grant_is_kept_and_read_as_revoked, an_actor_who_is_no_member_has_no_grants,
    of_two_units_that_lock_the_grants_at_once_the_second_waits,
    the_live_grants_are_every_members_that_are_not_revoked,
};
pub use installations::{
    a_binding_whose_unit_is_dropped_leaves_nothing, a_code_goes_with_the_outcome,
    a_consent_is_bound_or_ended_under_its_own_lock_alone,
    a_consent_is_kept_once_and_for_a_member_alone,
    a_consent_is_not_found_under_another_organisation, a_consent_that_has_ended_binds_nothing,
    a_removed_organisations_installation_is_refused_alike,
    a_route_that_stands_is_ours_or_anothers_and_never_whose, bound_by, consent, installed,
    of_two_organisations_that_bind_one_installation_at_once_one_has_it,
    of_two_units_that_lock_one_consent_at_once_the_second_finds_its_outcome,
};
pub use issuer::workload::{
    Vouches, Vouching, an_issuer_away_and_a_workloads_token_not_believed_are_told_apart,
    an_issuers_token_says_which_workload_shows_it, claimed,
    nobody_is_asked_for_a_token_of_another_issuer_or_of_one_not_named,
};
pub use issuer::{
    Issuers, Scripts, a_browser_is_sent_with_what_the_issuer_is_to_have_alone,
    a_code_is_exchanged_once_with_its_verifier,
    a_refusal_an_absence_and_a_token_not_believed_are_told_apart, asked, code,
};
pub use organisations::{
    a_removed_organisation_is_never_made_again,
    a_unit_makes_one_organisation_and_keeps_members_in_it_alone,
    an_organisation_is_made_once_in_a_unit_bound_to_it,
    of_two_units_that_make_one_organisation_at_once_the_second_finds_it_kept,
};
pub use platform::{
    a_token_kept_for_an_actor_of_the_programs_own_is_corrupt,
    each_kind_of_agent_keeps_the_first_id_given_for_it,
    the_platform_keeps_the_first_id_given_for_it,
};
pub use requests::{
    a_hundred_ended_requests_go_at_the_most_as_the_next_is_kept,
    a_request_is_not_found_under_another_organisation,
    a_return_without_the_browsers_secret_leaves_the_request_unused,
    an_ended_request_goes_as_its_organisation_keeps_the_next, asking,
    no_request_is_kept_for_an_organisation_that_was_removed_or_never_was,
    of_two_returns_at_once_one_takes_the_request, requested,
    whoever_asks_waits_for_no_return_of_an_ended_request,
};
pub use sign_in::{
    a_binding_is_not_found_under_another_organisation,
    a_binding_of_whoever_is_no_member_is_corrupt,
    a_binding_read_or_kept_without_the_tokens_lock_is_misused,
    a_binding_takes_the_place_of_the_invitation,
    a_later_invitation_takes_the_place_of_the_one_before,
    a_member_is_found_by_their_identity_and_by_their_address,
    a_member_kept_as_uninvited_is_misused, a_removed_organisations_members_are_not_found,
    a_unit_says_its_one_time, an_identity_is_bound_to_one_member_alone,
    an_organisation_is_there_until_it_is_removed, bound, identity, invitation, invited,
    whoever_is_no_person_is_neither_invited_nor_bound,
};
pub use stores::Stores;
pub use tokens::{
    a_pools_token_is_its_pools_until_it_ends_and_no_persons,
    a_removed_organisations_tokens_are_not_kept,
    a_token_found_or_ended_without_the_tokens_lock_is_misused,
    a_token_is_ended_by_its_id_and_no_other_is, a_token_is_kept_for_an_actor_of_its_own_kind,
    a_token_is_live_for_any_owner_asked,
    a_token_is_live_until_its_type_has_lasted_by_the_units_time,
    a_token_is_neither_found_nor_ended_by_another_organisation,
    a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock,
    a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt, a_token_kept_twice_is_corrupt,
    a_token_kept_without_the_tokens_lock_is_misused, a_token_that_has_ended_is_not_ended_again,
    of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live,
    of_two_units_that_lock_the_tokens_at_once_the_second_waits,
    the_live_tokens_are_listed_and_an_actors_own_where_one_is_named,
};
