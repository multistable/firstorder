// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of a token's end before its time and to that of the list of the live ones, each on an empty database of access's shape, as the callers' database role; and the clause that keeps organisations apart a second time as the migrations' database role, which no row rule binds. Then a database that the release before shaped, each of whose tokens is given an id.

use access_domain::{Bearer, TokenEnding};
use access_ports::suite::{self, actor, token};
use access_ports::{Found, Store as _, Tokens as _};
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use firstorder_access_infrastructure::{PostgresStore, bound, migrate};
use pg::{Database, StoreDatabase, TestDatabase};
use uuid::Uuid;
use wire::access::TokenId;

use crate::apart::{id, migrated_before};

/// A token is found by the id that the store drew for it as it kept it, and ended by that id, at the unit's time, and no other is.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_ended_by_its_id_and_no_other_is() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_is_ended_by_its_id_and_no_other_is(&empty).await;
    empty.remove().await.unwrap();
}

/// The tokens that are listed are the organisation's own that have not ended by the unit's time, and, of one actor, theirs alone.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role, which no row rule binds, so that it is the store's own statement that leaves out another organisation's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_live_tokens_are_listed_and_an_actors_own_where_one_is_named() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::the_live_tokens_are_listed_and_an_actors_own_where_one_is_named(&empty).await;
    empty.remove().await.unwrap();
}

/// A token is ended once, and one that ran out, or that the organisation does not keep, is not ended.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_that_has_ended_is_not_ended_again() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_that_has_ended_is_not_ended_again(&empty).await;
    empty.remove().await.unwrap();
}

/// A token looked for by its id, or ended, in a unit that has not locked the tokens is misused, and no token is ended.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_found_or_ended_without_the_tokens_lock_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_found_or_ended_without_the_tokens_lock_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A token of one organisation is neither found by its id nor ended by another's store, as a database role that the row rule binds asks.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_neither_found_nor_ended_by_another_organisation() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_token_is_neither_found_nor_ended_by_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A token of one organisation is neither found by its id nor ended by another's store, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_token_is_neither_found_nor_ended_by_another_organisation_by_the_stores_own_statements() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_token_is_neither_found_nor_ended_by_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A database that the release before this one shaped, and kept tokens in, takes this release's migration: each token that it kept is live still, and has an id of its own, by which it is ended; and a token that the release before keeps in it from then on, which it gives no id, has one too.
///
/// Scenario: access's migrations of the versions before 18 run on an empty database; `acme`, the automation's actor 1 and its tokens 1 and 2, which end in 2999, are kept by hand; access's migrations then all run, and the token 3 is kept as the two were. The store of `acme`, as the callers' database role, ends the token 1 by the id that its row says, and reads the three by their hashes.
///
/// Expected behavior:
/// - the three rows say three ids;
/// - the token 1 has ended, before its time, and the other two are live, the automation's.
#[tokio::test]
async fn a_database_of_the_release_before_gives_each_of_its_tokens_an_id() {
    let made = StoreDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let test = made.test();
    migrated_before(test.database(), 18).await;
    test.kept(
        "INSERT INTO organisations (id, made) VALUES ('acme', now());
        INSERT INTO actors (org, id, kind)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', 'automation')",
    )
    .await
    .unwrap();
    kept_before(test.database(), 1).await;
    kept_before(test.database(), 2).await;
    migrate(test.database(), TestDatabase::ROLES).await.unwrap();
    kept_before(test.database(), 3).await;
    let mut reading = test.database().begin().await.unwrap();
    let mut ids: Vec<Uuid> = Vec::new();
    for n in 1..=3 {
        let named = sqlx::query_scalar("SELECT id FROM tokens WHERE hash = $1")
            .bind(&token(n).hash().bytes()[..])
            .fetch_one(reading.connection())
            .await;
        ids.push(named.unwrap());
    }
    drop(reading);

    let acme = bound(made.as_role(DatabaseRole::Callers), &id("acme"));
    let store = PostgresStore::new(acme.clone());
    let unit = acme.begin().await.unwrap();
    let unit = store.lock_tokens(unit).await.unwrap();
    let first = TokenId::from_uuid(ids[0]);
    let (unit, over) = store.end_token(unit, first).await.unwrap();
    unit.finish().await.unwrap();
    let mut read = Vec::new();
    for n in 1..=3 {
        read.push(store.token(&token(n).hash()).await.unwrap());
    }
    made.remove().await.unwrap();

    assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2]);
    let live = Found::Live(Bearer::Automation(actor(1)));
    let sooner = Found::Ended(TokenEnding::EndedSooner(over.ends));
    assert_eq!(read, [sooner, live.clone(), live]);
}

/// Keeps the token `n` of the automation's actor 1 in `acme`, by hand, as the release before this one keeps a token, which names no id of it; it ends in 2999.
async fn kept_before(database: &Database, n: u8) {
    let mut writing = database.begin().await.unwrap();
    sqlx::query(
        "INSERT INTO tokens (org, hash, actor, kind, made, ends) VALUES (
            'acme', $1, '00000000-0000-0000-0000-000000000001', 'auto',
            now(), timestamptz '2999-01-01 00:00:00+00')",
    )
    .bind(&token(n).hash().bytes()[..])
    .execute(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();
}
