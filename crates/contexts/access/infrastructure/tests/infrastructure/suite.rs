// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite, each on a fresh database of access's shape, as the database role that will run the clause's calls in production: the platform's for its actor, the migrations' role, which owns the tables, for an organisation's making, and the callers' for the rest. The program does not run as either of access's database roles yet. What the platform's is refused is the shape's test.

use access_ports::suite;

use crate::fresh::{DatabaseRole, Fresh};

/// A token is read by its hash as not kept, ended or live, by the database's clock as it reads it.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock(&fresh).await;
    fresh.remove().await;
}

/// A token is live, by a unit's time, until its type has lasted from when it was made, and only for its own actor's address.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_live_until_its_type_has_lasted_by_the_units_time() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::a_token_is_live_until_its_type_has_lasted_by_the_units_time(&fresh).await;
    fresh.remove().await;
}

/// A token kept in a unit that has not locked the tokens is misused, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_without_the_tokens_lock_is_misused() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::a_token_kept_without_the_tokens_lock_is_misused(&fresh).await;
    fresh.remove().await;
}

/// Of two units that ask at once whether an owner holds a live token, the second waits until the first ends, and finds the token that the first kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live(&fresh).await;
    fresh.remove().await;
}

/// An address keeps the first id given for it, and an id that another address holds is not given again.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_address_keeps_the_first_id_given_for_it() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::an_address_keeps_the_first_id_given_for_it(&fresh).await;
    fresh.remove().await;
}

/// The platform's actor keeps the first id given for it, and the actor of an address is never the platform.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the platform's database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_platform_keeps_the_first_id_given_for_it() {
    let fresh = Fresh::create_as(DatabaseRole::Platform).await;
    suite::the_platform_keeps_the_first_id_given_for_it(&fresh).await;
    fresh.remove().await;
}

/// Whether an owner holds a live token is answered for any actor whose address is among the owners asked.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_live_for_any_owner_asked() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::a_token_is_live_for_any_owner_asked(&fresh).await;
    fresh.remove().await;
}

/// A token that the store keeps already is not kept again: it is `Corrupt`.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_twice_is_corrupt() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::a_token_kept_twice_is_corrupt(&fresh).await;
    fresh.remove().await;
}

/// A token kept for an actor that no unit kept is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt(&fresh).await;
    fresh.remove().await;
}

/// The actors of the addresses asked are those that a unit kept, and an address that has none is left out.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_actors_asked_are_those_that_a_unit_kept() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::the_actors_asked_are_those_that_a_unit_kept(&fresh).await;
    fresh.remove().await;
}

/// A token kept for the platform's actor is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, which will run it in production.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_for_the_platforms_actor_is_corrupt() {
    let fresh = Fresh::create_as(DatabaseRole::Callers).await;
    suite::a_token_kept_for_the_platforms_actor_is_corrupt(&fresh).await;
    fresh.remove().await;
}

/// An organisation is made once, in a unit that is bound to it, and a later unit finds it kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the migrations' role, which makes an organisation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisation_is_made_once_in_a_unit_bound_to_it() {
    let fresh = Fresh::create_as(DatabaseRole::Migrations).await;
    suite::an_organisation_is_made_once_in_a_unit_bound_to_it(&fresh).await;
    fresh.remove().await;
}

/// An organisation that was removed is never made again, and its unit is bound to none.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the migrations' role, which makes an organisation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_removed_organisation_is_never_made_again() {
    let fresh = Fresh::create_as(DatabaseRole::Migrations).await;
    suite::a_removed_organisation_is_never_made_again(&fresh).await;
    fresh.remove().await;
}

/// A unit makes one organisation, and keeps members in that organisation alone.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the migrations' role, which makes an organisation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_makes_one_organisation_and_keeps_members_in_it_alone() {
    let fresh = Fresh::create_as(DatabaseRole::Migrations).await;
    suite::a_unit_makes_one_organisation_and_keeps_members_in_it_alone(&fresh).await;
    fresh.remove().await;
}

/// Of two units that make one organisation at once, the second waits and finds it kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the migrations' role, which makes an organisation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_that_make_one_organisation_at_once_the_second_finds_it_kept() {
    let fresh = Fresh::create_as(DatabaseRole::Migrations).await;
    suite::of_two_units_that_make_one_organisation_at_once_the_second_finds_it_kept(&fresh).await;
    fresh.remove().await;
}
