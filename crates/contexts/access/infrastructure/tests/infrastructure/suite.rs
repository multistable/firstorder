// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite, each on an empty database of access's shape, as the database role that runs the clause's calls: the platform's for its actor, the migrations' database role, which owns the tables, for an organisation's making, and the callers' for the rest. What the platform's is refused is the shape's test. The clauses of a token's end before its time are in `ended`.

mod ended;

use access_ports::suite;
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};

/// A token is read by its hash as not kept, ended or live, by the database's clock as it reads it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_is_read_as_not_kept_ended_or_live_by_the_databases_clock(&empty).await;
    empty.remove().await.unwrap();
}

/// A token of an organisation that was removed is not kept, live or ended, as a database role that the row rule binds reads it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_removed_organisations_tokens_are_not_kept() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_removed_organisations_tokens_are_not_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// A token of an organisation that was removed is not kept, live or ended, by the store's own statements, as the migrations' database role reads them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_removed_organisations_tokens_are_not_kept_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_removed_organisations_tokens_are_not_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// A token is live, by a unit's time, until its type has lasted from when it was made, and only for its own actor's address.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_live_until_its_type_has_lasted_by_the_units_time() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_is_live_until_its_type_has_lasted_by_the_units_time(&empty).await;
    empty.remove().await.unwrap();
}

/// A pool's token is read as its pool's, by the database's clock, and is no person's.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_pools_token_is_its_pools_until_it_ends_and_no_persons() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_pools_token_is_its_pools_until_it_ends_and_no_persons(&empty).await;
    empty.remove().await.unwrap();
}

/// A token kept in a unit that has not locked the tokens is misused, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_without_the_tokens_lock_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_kept_without_the_tokens_lock_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units that ask at once whether an owner holds a live token, the second waits until the first ends, and finds the token that the first kept.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::of_two_units_that_ask_at_once_the_second_waits_and_finds_the_token_live(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units that lock the tokens at once, the second waits until the first ends, and then finds what it kept.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_that_lock_the_tokens_at_once_the_second_waits() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::of_two_units_that_lock_the_tokens_at_once_the_second_waits(&empty).await;
    empty.remove().await.unwrap();
}

/// An address keeps the first id given for it, and an id that another address holds is not given again.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_address_keeps_the_first_id_given_for_it() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_address_keeps_the_first_id_given_for_it(&empty).await;
    empty.remove().await.unwrap();
}

/// The platform's actor keeps the first id given for it, and the actor of an address is never the platform.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_platform_keeps_the_first_id_given_for_it() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::the_platform_keeps_the_first_id_given_for_it(&empty).await;
    empty.remove().await.unwrap();
}

/// The agents of each kind (of session) have an actor of their own, which keeps the first id given for it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_kind_of_agent_keeps_the_first_id_given_for_it() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::each_kind_of_agent_keeps_the_first_id_given_for_it(&empty).await;
    empty.remove().await.unwrap();
}

/// Whether an owner holds a live token is answered for any actor whose address is among the owners asked.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_live_for_any_owner_asked() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_is_live_for_any_owner_asked(&empty).await;
    empty.remove().await.unwrap();
}

/// A token that the store keeps already is not kept again: it is `Corrupt`.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_twice_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_kept_twice_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// A token kept for an actor that no unit kept is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_kept_for_an_actor_that_no_unit_kept_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// The actors of the addresses asked are those that a unit kept, and an address that has none is left out.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_actors_asked_are_those_that_a_unit_kept() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::the_actors_asked_are_those_that_a_unit_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// A token kept for an actor of the program's own, the platform's or an agent's, is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_kept_for_an_actor_of_the_programs_own_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_kept_for_an_actor_of_the_programs_own_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation is made once, in a unit that is bound to it, and a later unit finds it kept.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role, which makes an organisation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisation_is_made_once_in_a_unit_bound_to_it() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_organisation_is_made_once_in_a_unit_bound_to_it(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation that was removed is never made again, and its unit is bound to none.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role, which makes an organisation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_removed_organisation_is_never_made_again() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_removed_organisation_is_never_made_again(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit makes one organisation, and keeps members in that organisation alone.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role, which makes an organisation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_makes_one_organisation_and_keeps_members_in_it_alone() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_unit_makes_one_organisation_and_keeps_members_in_it_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units that make one organisation at once, the second waits and finds it kept.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role, which makes an organisation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_that_make_one_organisation_at_once_the_second_finds_it_kept() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::of_two_units_that_make_one_organisation_at_once_the_second_finds_it_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of a unit, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_another_organisation_or_of_none_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_unit_of_another_organisation_or_of_none_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of a unit, and keeps nothing, by the store's own statements, as the migrations' database role reads them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_another_organisation_or_of_none_is_misused_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_unit_of_another_organisation_or_of_none_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation's actors and tokens are not found under another's, as a database role that the row rule binds reads them.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_actors_and_tokens_are_not_found_under_another() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_organisations_actors_and_tokens_are_not_found_under_another(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation's actors and tokens are not found under another's, by the store's own statements, as the migrations' database role reads them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_actors_and_tokens_are_not_found_under_another_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_organisations_actors_and_tokens_are_not_found_under_another(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation keeps a platform's actor of its own.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisation_keeps_a_platform_of_its_own() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::each_organisation_keeps_a_platform_of_its_own(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation keeps a platform's actor of its own, by the store's own statements, as the migrations' database role reads them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisation_keeps_a_platform_of_its_own_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::each_organisation_keeps_a_platform_of_its_own(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation keeps an actor of its own for the agents of one kind (of session).
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisation_keeps_agents_of_its_own() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::each_organisation_keeps_agents_of_its_own(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation keeps an actor of its own for the agents of one kind (of session), by the store's own statements, as the migrations' database role reads them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_organisation_keeps_agents_of_its_own_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::each_organisation_keeps_agents_of_its_own(&empty).await;
    empty.remove().await.unwrap();
}

/// A token is refused for an organisation's platform by that organisation's own actor alone.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_refused_for_the_platform_of_its_own_organisation() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_is_refused_for_the_platform_of_its_own_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A token is refused for an organisation's platform by that organisation's own actor alone, by the store's own statements, as the migrations' database role reads them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_refused_for_the_platform_of_its_own_organisation_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_token_is_refused_for_the_platform_of_its_own_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A store is the one organisation's whose store it is, and no other's.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_store_is_its_own_organisations_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_store_is_its_own_organisations_alone(&empty);
    empty.remove().await.unwrap();
}

/// One organisation's tokens' lock keeps no unit of another waiting.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_organisations_tokens_lock_keeps_no_other_waiting() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::one_organisations_tokens_lock_keeps_no_other_waiting(&empty).await;
    empty.remove().await.unwrap();
}

/// A token is kept for an actor of the kind that its type is for, and for one of any other kind it is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_kept_for_an_actor_of_its_own_kind() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_is_kept_for_an_actor_of_its_own_kind(&empty).await;
    empty.remove().await.unwrap();
}
