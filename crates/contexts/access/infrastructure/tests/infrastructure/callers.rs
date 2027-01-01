// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite of what a caller is told of themselves, as the callers' database role, and the one that keeps organisations apart a second time as the migrations' database role, which no row rule binds. Then what only a row set by hand shows: the end of a sign-in that is used for thirty days.

use access_ports::suite::{self, Stores, actor, address_of, members, signed_in};
use access_ports::{CallerFacts, Callers};
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use jiff::Timestamp;

use crate::apart::id;

/// What is found by a token is its own actor's address and its own end.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_gives_its_own_actors_address_and_its_own_end() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_gives_its_own_actors_address_and_its_own_end(&empty).await;
    empty.remove().await.unwrap();
}

/// What is found by a browser's sign-in is its own member's address and its own end, and to ask is no use of it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_sign_in_gives_its_own_members_address_and_its_own_end() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_sign_in_gives_its_own_members_address_and_its_own_end(&empty).await;
    empty.remove().await.unwrap();
}

/// Nothing is found by a credential of another organisation, nor by a sign-in that was signed out of, as a database role that the row rule binds asks.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn nothing_is_told_by_a_credential_that_is_not_the_organisations() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::nothing_is_told_by_a_credential_that_is_not_the_organisations(&empty).await;
    empty.remove().await.unwrap();
}

/// Nothing is found by a credential of another organisation, nor by a sign-in that was signed out of, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn nothing_is_told_by_a_credential_that_is_not_the_organisations_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::nothing_is_told_by_a_credential_that_is_not_the_organisations(&empty).await;
    empty.remove().await.unwrap();
}

/// A sign-in that is used until its thirty days are nearly over ends thirty days after it was made, and not twelve hours after that use.
///
/// Scenario: Grace, a member, signed in from a browser; its row is set by hand to have been made on 1 March 2026, 08:00:00 UTC, and last used on 31 March, 06:00:00 UTC.
///
/// Expected behavior:
/// - what is found is her address, and an end on 31 March, 08:00:00 UTC.
#[tokio::test]
async fn a_sign_in_that_is_used_to_the_last_ends_thirty_days_after_it_was_made() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let acme = id("acme");
    members(&empty, &acme, &[actor(1)]).await;
    let secret = signed_in(&empty, &acme, 0, actor(1), 1).await;
    let mut writing = empty.database().begin().await.unwrap();
    sqlx::query(
        "UPDATE sign_ins SET made = '2026-03-01T08:00:00Z', used = '2026-03-31T06:00:00Z'
        WHERE secret = $1",
    )
    .bind(&secret.digest().bytes()[..])
    .execute(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();

    let found = empty.store_of(&acme).of_sign_in(secret.digest()).await;
    empty.remove().await.unwrap();

    let ends: Timestamp = "2026-03-31T08:00:00Z".parse().unwrap();
    assert_eq!(
        found.unwrap(),
        Some(CallerFacts {
            address: Some(address_of(actor(1)).as_str().parse().unwrap()),
            ends: ends.into(),
        })
    );
}
