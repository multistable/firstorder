// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite, each on a fresh database of access's shape, as the callers' database role and as the platform's.

use access_ports::suite;

use crate::fresh::{DatabaseRole, Fresh};

/// A token is read by its hash as not kept, ended or live, by the database's clock as it reads it.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock(&fresh).await;
        fresh.remove().await;
    }
}

/// A token is live, by a unit's time, until its kind has lasted from when it was made, and only for its own actor's address.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_live_until_its_kind_has_lasted_by_the_units_time() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::a_token_is_live_until_its_kind_has_lasted_by_the_units_time(&fresh).await;
        fresh.remove().await;
    }
}

/// A token kept in a unit that has not locked the tokens is misused, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_without_the_tokens_lock_is_misused() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::a_token_kept_without_the_tokens_lock_is_misused(&fresh).await;
        fresh.remove().await;
    }
}

/// Of two units that ask at once whether an owner holds a live token, the second waits until the first ends, and finds the token that the first kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live(&fresh)
            .await;
        fresh.remove().await;
    }
}

/// An address keeps the first id given for it, and an id that another address holds is not given again.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_address_keeps_the_first_id_given_for_it() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::an_address_keeps_the_first_id_given_for_it(&fresh).await;
        fresh.remove().await;
    }
}

/// The platform's actor keeps the first id given for it, and the actor of an address is never the platform.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_platform_keeps_the_first_id_given_for_it() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::the_platform_keeps_the_first_id_given_for_it(&fresh).await;
        fresh.remove().await;
    }
}

/// Whether an owner holds a live token is answered for any actor whose address is among the owners asked.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_live_for_any_owner_asked() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::a_token_is_live_for_any_owner_asked(&fresh).await;
        fresh.remove().await;
    }
}

/// A token that the store keeps already is not kept again: it is `Corrupt`.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_twice_is_corrupt() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::a_token_kept_twice_is_corrupt(&fresh).await;
        fresh.remove().await;
    }
}

/// A token kept for an actor that no unit kept is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt(&fresh).await;
        fresh.remove().await;
    }
}

/// The actors of the addresses asked are those that a unit kept, and an address that has none is left out.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_actors_asked_are_those_that_a_unit_kept() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::the_actors_asked_are_those_that_a_unit_kept(&fresh).await;
        fresh.remove().await;
    }
}

/// A token kept for the platform's actor is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of access's shape, with the store run as the callers' database role, then on another as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_for_the_platforms_actor_is_corrupt() {
    for role in DatabaseRole::BOTH {
        let fresh = Fresh::create_as(role).await;
        suite::a_token_kept_for_the_platforms_actor_is_corrupt(&fresh).await;
        fresh.remove().await;
    }
}
