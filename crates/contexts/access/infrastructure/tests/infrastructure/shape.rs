// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows: the store keeps a token by its hash alone, an actor kept as the release before keeps one is a person, and the store reads a database dropped since it opened as a connection gone.

use std::fmt::Write;
use std::slice;

use access_domain::TokenKind;
use access_ports::suite::{Stores, actor, at, email, token};
use access_ports::{Failure, Store};

use crate::fresh::Fresh;

/// The store keeps a token by its hash alone: no column of its row, nor of its actor's, holds the token's text.
///
/// Scenario: an owner's token is kept in a unit, and every row of the tables `tokens` and `actors` is read back as the text of its JSON, its bytes in hexadecimal.
///
/// Expected behavior:
/// - the token's row holds its hash;
/// - no row holds the token's text, nor its 43 characters.
#[tokio::test]
async fn the_store_keeps_no_token_but_its_hash() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    let owner = email("grace@example.com");
    let unit = fresh.begin(at(0, 0)).await;
    let (unit, _) = store.live(unit, slice::from_ref(&owner)).await.unwrap();
    let (unit, kept) = store.actor(unit, &owner, actor(1)).await.unwrap();
    let unit = store
        .keep_token(unit, &token(1).hash(), kept, TokenKind::Laptop)
        .await
        .unwrap();
    fresh.finish(unit).await;
    let mut reading = fresh.database().begin().await.unwrap();
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT row_to_json(tokens)::text FROM tokens
        UNION ALL SELECT row_to_json(actors)::text FROM actors",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    reading.finish().await.unwrap();
    fresh.remove().await;
    let written = token(1).written().to_owned();
    let characters = written.trim_start_matches("fo_laptop_");
    let hash = hexadecimal(token(1).hash().bytes());

    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows.iter().any(|row| row.contains(&hash)), "{rows:?}");
    assert!(rows.iter().all(|row| !row.contains(characters)), "{rows:?}");
}

/// Returns `bytes` in hexadecimal, two digits to a byte.
fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}

/// An actor kept as the release before this one keeps it, by its id and address alone and naming no kind, is a person, so that that release still keeps an actor on a database that this one migrated.
///
/// Scenario: on a database of this release's tables, an actor is inserted by its id and its address, as the release before inserts one.
///
/// Expected behavior:
/// - the insert keeps it, of the kind `person`.
#[tokio::test]
async fn an_actor_kept_with_no_kind_is_a_person() {
    let fresh = Fresh::create().await;
    let mut writing = fresh.database().begin().await.unwrap();
    let kind: String = sqlx::query_scalar(
        "INSERT INTO actors (id, email)
        VALUES ('00000000-0000-0000-0000-000000000001', 'grace@example.com')
        RETURNING kind",
    )
    .fetch_one(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();
    fresh.remove().await;

    assert_eq!(kind, "person");
}

/// A database dropped since the store opened it reads as a connection gone.
///
/// Scenario: the store's database is dropped, and a token is then read.
///
/// Expected behavior:
/// - the read is `Lost`.
#[tokio::test]
async fn a_database_dropped_since_the_store_opened_is_lost() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh.remove().await;

    let read = store.token(&token(1).hash()).await.err();

    assert_eq!(read, Some(Failure::Lost));
}
