// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of a request to sign in of its port's suite, each on an empty database of access's shape, as the callers' database role; and the clauses that keep organisations apart a second time as the migrations' database role, which no row rule binds. Then what only Postgres shows of the rows of a request and of a browser's sign-in: that they hold no state and no secret but their digests, that a database role that the row rule binds reaches them in their organisation's transactions alone, what a row may not say, and one that does not read.

use access_ports::suite::{self, actor, asking, members, requested, signed_in};
use access_ports::{Failure, SignIns};
use firstorder_access_infrastructure::PostgresStore;
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use pg::{Failure as Postgres, TestDatabase};
use sqlx::AssertSqlSafe;

use crate::apart::id;
use crate::sign_in::in_json;

/// Of two returns of one request that come at once, one takes it, and the other finds it used.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_returns_at_once_one_takes_the_request() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::of_two_returns_at_once_one_takes_the_request(&empty).await;
    empty.remove().await.unwrap();
}

/// A return that does not bring the request's own secret takes nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_return_without_the_browsers_secret_leaves_the_request_unused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_return_without_the_browsers_secret_leaves_the_request_unused(&empty).await;
    empty.remove().await.unwrap();
}

/// A request is kept for an organisation that stands, and for no other.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn no_request_is_kept_for_an_organisation_that_was_removed_or_never_was() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::no_request_is_kept_for_an_organisation_that_was_removed_or_never_was(&empty).await;
    empty.remove().await.unwrap();
}

/// A request that has ended goes as its organisation keeps the next.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_ended_request_goes_as_its_organisation_keeps_the_next() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_ended_request_goes_as_its_organisation_keeps_the_next(&empty).await;
    empty.remove().await.unwrap();
}

/// A request that has ended goes as its own organisation keeps the next, and no other's does, by the store's own statement, as the migrations' database role runs it, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_ended_request_of_another_organisation_stays_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_ended_request_goes_as_its_organisation_keeps_the_next(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation that keeps a request takes a hundred of its ended ones away at the most.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_hundred_ended_requests_go_at_the_most_as_the_next_is_kept() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_hundred_ended_requests_go_at_the_most_as_the_next_is_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// Whoever asks to sign in waits for no return of a request that has ended.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn whoever_asks_waits_for_no_return_of_an_ended_request() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::whoever_asks_waits_for_no_return_of_an_ended_request(&empty).await;
    empty.remove().await.unwrap();
}

/// A request of one organisation is not found under another, as a database role that the row rule binds takes it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_request_is_not_found_under_another_organisation() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_request_is_not_found_under_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A request of one organisation is not found under another, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_request_is_not_found_under_another_organisation_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_request_is_not_found_under_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// The store keeps a request's state and its browser's secret, the code that was shown and a sign-in's secret by their digests alone: no column holds one of them, neither its characters, as a text or as their bytes, nor the bytes that they are written from.
///
/// Scenario: a request to sign in to `acme` is kept, its state written from 32 bytes that are each 1 and its secret from 32 that are each 2, with a code shown that is 43 times the letter `i`; and a browser's sign-in of Grace, a member, whose secret is written from 32 bytes that are each 5; every row of the two tables is read back as the text of its JSON.
///
/// Expected behavior:
/// - there are two rows: the request's holds the digests of its state, its secret and the code, and the sign-in's the digest of its own secret;
/// - neither holds any form of the four.
#[tokio::test]
async fn the_store_keeps_no_state_and_no_secret_but_their_digests() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    members(&empty, &id("acme"), &[actor(1)]).await;
    let asked = asking(&id("acme"), 1);
    let kept = requested(&empty, &id("acme"), &asked.request).await;
    let secret = signed_in(&empty, &id("acme"), 0, actor(1), 5).await;
    let mut reading = empty.database().begin().await.unwrap();
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT row_to_json(sign_in_requests)::text FROM sign_in_requests
        UNION ALL SELECT row_to_json(sign_ins)::text FROM sign_ins",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    drop(reading);
    let mut digests = Vec::new();
    for digest in [
        asked.request.state,
        asked.request.secret,
        asked.request.invitation.unwrap(),
        secret.digest(),
    ] {
        digests.push(in_json(&empty, digest.bytes()).await);
    }
    let state = asked.state.written();
    let code = "i".repeat(43);
    let mut clear = Vec::new();
    for text in [
        state,
        state.strip_prefix("acme_").unwrap(),
        asked.secret.written(),
        &code,
        secret.written(),
    ] {
        clear.push(text.to_owned());
        clear.push(in_json(&empty, text.as_bytes()).await);
    }
    for drawn in [1_u8, 2, 5] {
        clear.push(in_json(&empty, &[drawn; 32]).await);
    }
    empty.remove().await.unwrap();

    assert!(kept, "the request is kept");
    assert_eq!(rows.len(), 2, "a row of each is kept");
    let held =
        [(0, 0), (0, 1), (0, 2), (1, 3)].map(|(row, digest)| rows[row].contains(&digests[digest]));
    assert_eq!(held, [true; 4], "each row holds its digests");
    let told: Vec<usize> = (0..clear.len())
        .filter(|&form| rows.iter().any(|row| row.contains(&clear[form])))
        .collect();
    assert_eq!(told, Vec::<usize>::new(), "a row holds one in clear");
}

/// The rows of a request and of a browser's sign-in are read, written, changed and taken away, by a database role that the row rule binds, in their organisation's transactions alone: a transaction bound to another organisation, or to none, reaches none of them.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`, and a request and a sign-in of theirs are kept in each; the callers' database role reads every row of the two tables by hand, in a transaction bound to `acme`, in one bound to `beta` and in one bound to none, and there counts a return of each request of `beta`, renews each sign-in of `beta`, and takes each of the two away; then, in one bound to `acme`, it keeps a row of `beta` in either table.
///
/// Expected behavior:
/// - bound to an organisation, it reads that one's two rows alone; bound to none, no row;
/// - it changes one row of each table, and takes one of each away, bound to `beta`, and none otherwise;
/// - each keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_requests_and_a_sign_ins_rows_are_reached_in_their_organisations_transactions_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    for organisation in ["acme", "beta"].map(id) {
        members(&empty, &organisation, &[actor(1)]).await;
        let request = asking(&organisation, 1).request;
        assert!(requested(&empty, &organisation, &request).await);
        signed_in(&empty, &organisation, 0, actor(1), 1).await;
    }
    let callers = empty.as_role(DatabaseRole::Callers);
    let mut met = Vec::new();
    for bound in [Some("acme"), Some("beta"), None] {
        let mut asking = match bound {
            Some(key) => empty.bound(&id(key)).begin().await.unwrap(),
            None => callers.begin().await.unwrap(),
        };
        let read: Vec<String> = sqlx::query_scalar(
            "SELECT 'request of ' || org FROM sign_in_requests
            UNION ALL SELECT 'sign-in of ' || org FROM sign_ins ORDER BY 1",
        )
        .fetch_all(asking.connection())
        .await
        .unwrap();
        let mut changed = Vec::new();
        for change in [
            "UPDATE sign_in_requests SET returns = 1 WHERE org = 'beta'",
            "UPDATE sign_ins SET used = clock_timestamp() WHERE org = 'beta'",
            "DELETE FROM sign_in_requests WHERE org = 'beta'",
            "DELETE FROM sign_ins WHERE org = 'beta'",
        ] {
            let done = sqlx::query(change).execute(asking.connection()).await;
            changed.push(done.unwrap().rows_affected());
        }
        met.push((read, changed));
    }
    let mut kept = Vec::new();
    for keeping in [
        "INSERT INTO sign_in_requests (org, state, secret, nonce, verifier, asked)
        VALUES ('beta', sha256('s'), sha256('t'), 'n', 'v', now())",
        "INSERT INTO sign_ins (org, secret, member, made, used)
        VALUES ('beta', sha256('s'), '00000000-0000-0000-0000-000000000001', now(), now())",
    ] {
        let mut writing = empty.bound(&id("acme")).begin().await.unwrap();
        let refused = sqlx::query(keeping).execute(writing.connection()).await;
        kept.push(TestDatabase::code(&Postgres::of(&refused.unwrap_err())));
    }
    empty.remove().await.unwrap();

    let own =
        |organisation: &str| ["request", "sign-in"].map(|row| format!("{row} of {organisation}"));
    assert_eq!(
        met,
        [
            (own("acme").to_vec(), vec![0; 4]),
            (own("beta").to_vec(), vec![1; 4]),
            (vec![], vec![0; 4]),
        ]
    );
    assert_eq!(kept, ["42501", "42501"]);
}

/// A row holds a digest, whole, wherever it holds one, and no sign-in is used before it was made.
///
/// Scenario: Grace is a member of `acme`; rows are inserted by hand, each in a transaction of its own that is dropped: a request whose state, then whose secret, then whose code is 31 bytes long, and one with each of 32; a sign-in whose secret is 31 bytes long, one used a second before it was made, and one used as it was made.
///
/// Expected behavior:
/// - each of the first three, and the first two of the sign-ins, is refused by the check that is named for what is wrong, with the code of a check that a row breaks, `23514`;
/// - the fourth request and the last sign-in are taken.
#[tokio::test]
async fn a_row_holds_whole_digests_and_no_use_before_it_was_made() {
    let empty = Empty::create().await.unwrap();
    members(&empty, &id("acme"), &[actor(1)]).await;
    let request = |state: u8, secret: u8, code: u8| {
        format!(
            "INSERT INTO sign_in_requests (org, state, secret, nonce, verifier, invitation, asked)
            VALUES ('acme', substr(sha256('a'), 1, {state}), substr(sha256('b'), 1, {secret}),
                'n', 'v', substr(sha256('c'), 1, {code}), now())"
        )
    };
    let sign_in = |secret: u8, before: u8| {
        format!(
            "INSERT INTO sign_ins (org, secret, member, made, used)
            VALUES ('acme', substr(sha256('a'), 1, {secret}),
                '00000000-0000-0000-0000-000000000001',
                now(), now() - {before} * interval '1 second')"
        )
    };
    let mut met = Vec::new();
    for statement in [
        request(31, 32, 32),
        request(32, 31, 32),
        request(32, 32, 31),
        request(32, 32, 32),
        sign_in(31, 0),
        sign_in(32, 1),
        sign_in(32, 0),
    ] {
        let mut writing = empty.database().begin().await.unwrap();
        let error = sqlx::query(AssertSqlSafe(statement))
            .execute(writing.connection())
            .await
            .err();
        met.push(error.map(|error| {
            let error = error.into_database_error().unwrap();
            let constraint = error.constraint().unwrap_or_default();
            format!("{} {constraint}", error.code().unwrap_or_default())
        }));
    }
    empty.remove().await.unwrap();

    let refused = |check: &str| Some(format!("23514 {check}"));
    assert_eq!(
        met,
        [
            refused("sign_in_requests_state_check"),
            refused("sign_in_requests_secret_check"),
            refused("sign_in_requests_invitation_check"),
            None,
            refused("sign_ins_secret_check"),
            refused("sign_ins_used_once_made"),
            None,
        ]
    );
}

/// A request whose row does not read, as only a hand writes one, is `Corrupt`, with a sentence that holds nothing of the row.
///
/// Scenario: a request to sign in to `acme` is kept, and its nonce is written over by hand with a text that is no nonce; its own return then takes it.
///
/// Expected behavior:
/// - the taking is `Corrupt`, by a sentence that says that it does not read.
#[tokio::test]
async fn a_requests_row_that_does_not_read_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    members(&empty, &id("acme"), &[]).await;
    let request = asking(&id("acme"), 1).request;
    let kept = requested(&empty, &id("acme"), &request).await;
    let mut writing = empty.database().begin().await.unwrap();
    sqlx::query("UPDATE sign_in_requests SET nonce = 'a nonce of no form'")
        .execute(writing.connection())
        .await
        .unwrap();
    writing.finish().await.unwrap();

    let unit = empty.begin_now(&id("acme")).await.unwrap();
    let read = PostgresStore::new(empty.bound(&id("acme")))
        .take_request(unit, request.state, Some(request.secret))
        .await
        .err();
    empty.remove().await.unwrap();

    assert!(kept, "the request is kept");
    assert_eq!(
        read,
        Some(Failure::Corrupt(
            "What is kept of a request to sign in does not read as one.".to_owned()
        ))
    );
}
