// SPDX-License-Identifier: Apache-2.0
//! A database bound to one key: each of its transactions sets the key first, for itself alone.

use std::num::NonZeroU32;
use std::time::Duration;

use firstorder_pg::{Bound, Failure, Key, Timeouts, Transaction};

use crate::{fresh, marks, session};

/// What a transaction reads of the key: the setting, where it holds one, and none where it holds none or the empty text, as a row rule compares it.
async fn read_key(transaction: &mut Transaction) -> Option<String> {
    sqlx::query_scalar("SELECT nullif(current_setting($1, true), '')")
        .bind(Bound::SETTING)
        .fetch_one(transaction.connection())
        .await
        .unwrap()
}

/// A bound transaction holds its key from its first statement on, and the key goes with it: a later transaction on the same connection, kept or dropped before it, holds no key, or its own.
///
/// Scenario: a test database is connected again through one connection, and bound to `acme` and to `beta`. On that one session, in turn: a transaction bound to `acme` reads the key first and is finished; one of the database bound to none reads it; one bound to `acme` is dropped unfinished; one bound to none reads it again; one bound to `beta` reads it.
///
/// Expected behavior:
/// - every transaction runs on one session;
/// - the transaction bound to `acme` reads `acme` at its first statement, and says that its key is `acme`;
/// - each transaction of the database bound to none reads no key, after the kept one and after the dropped one, and says that it has none;
/// - the transaction bound to `beta` reads `beta`.
#[tokio::test]
async fn a_bound_transaction_holds_its_key_from_its_first_statement_and_no_later_one_does() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let timeouts = Timeouts {
        lock: wait,
        idle: wait,
    };
    let alone = test.connected(NonZeroU32::MIN, timeouts).await.unwrap();
    let acme = Bound::new(alone.clone(), Key::read("acme").unwrap());
    let beta = Bound::new(alone.clone(), Key::read("beta").unwrap());

    let mut kept = acme.begin().await.unwrap();
    let kept_read = read_key(&mut kept).await;
    let kept_key = kept.key().map(|key| key.as_str().to_owned());
    let first = session(&mut kept).await.unwrap();
    kept.finish().await.unwrap();
    let mut after_kept = alone.begin().await.unwrap();
    let after_kept_read = (
        read_key(&mut after_kept).await,
        after_kept.key().is_none(),
        session(&mut after_kept).await.unwrap(),
    );
    drop(after_kept);
    let mut dropped = acme.begin().await.unwrap();
    let dropped_session = session(&mut dropped).await.unwrap();
    drop(dropped);
    let mut after_dropped = alone.begin().await.unwrap();
    let after_dropped_read = (
        read_key(&mut after_dropped).await,
        after_dropped.key().is_none(),
        session(&mut after_dropped).await.unwrap(),
    );
    drop(after_dropped);
    let mut other = beta.begin().await.unwrap();
    let other_read = (
        read_key(&mut other).await,
        session(&mut other).await.unwrap(),
    );
    drop(other);
    drop((acme, beta, alone));
    test.remove().await.unwrap();

    assert_eq!(kept_read.as_deref(), Some("acme"));
    assert_eq!(kept_key.as_deref(), Some("acme"));
    assert_eq!(after_kept_read, (None, true, first));
    assert_eq!(dropped_session, first);
    assert_eq!(after_dropped_read, (None, true, first));
    assert_eq!(other_read, (Some("beta".to_owned()), first));
}

/// Two databases bound to two keys over the same connections each read their own key, at once.
///
/// Scenario: a test database is bound to `acme` and to `beta`; a transaction of each is begun, and both are held while each reads the key.
///
/// Expected behavior:
/// - the transaction bound to `acme` reads `acme`, and the one bound to `beta` reads `beta`;
/// - they run on two sessions.
#[tokio::test]
async fn two_bound_databases_each_read_their_own_key_at_once() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let acme = Bound::new(test.database().clone(), Key::read("acme").unwrap());
    let beta = Bound::new(test.database().clone(), Key::read("beta").unwrap());

    let mut first = acme.begin().await.unwrap();
    let mut second = beta.begin().await.unwrap();
    let reads = (read_key(&mut first).await, read_key(&mut second).await);
    let sessions = (
        session(&mut first).await.unwrap(),
        session(&mut second).await.unwrap(),
    );
    drop((first, second));
    test.remove().await.unwrap();

    assert_eq!(reads, (Some("acme".to_owned()), Some("beta".to_owned())));
    assert_ne!(sessions.0, sessions.1);
}

/// A bound database whose clock a test fixed gives its transactions that time, and its key.
///
/// Scenario: a test database is bound to `acme`, and its handle's time is fixed at one microsecond past the epoch; a transaction of it is begun.
///
/// Expected behavior:
/// - its time is the one fixed;
/// - it reads `acme`.
#[tokio::test]
async fn a_bound_database_with_a_fixed_clock_keeps_its_key() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let acme = Bound::new(test.database().clone(), Key::read("acme").unwrap()).fixed(1);

    let mut transaction = acme.begin().await.unwrap();
    let time = transaction.time().await.unwrap();
    let read = read_key(&mut transaction).await;
    drop(transaction);
    test.remove().await.unwrap();

    assert_eq!(time, 1);
    assert_eq!(read.as_deref(), Some("acme"));
}

/// A transaction of a database bound to none, bound to a key after a statement of its own, reads that key from then on, and keeps what it wrote before; the next transaction on its connection holds no key.
///
/// Scenario: a test database is connected again through one connection; a transaction of it, bound to none, writes a row of `marks`, reads the key, is bound to `acme`, reads the key again, and is finished; a later one reads the key.
///
/// Expected behavior:
/// - it reads no key and says that it has none before it is bound, and reads `acme` and says that its key is `acme` after;
/// - the row is kept;
/// - the later transaction runs on the same session and reads no key.
#[tokio::test]
async fn a_transaction_bound_after_a_statement_reads_its_key_from_then_on() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let timeouts = Timeouts {
        lock: wait,
        idle: wait,
    };
    let alone = test.connected(NonZeroU32::MIN, timeouts).await.unwrap();
    let mut making = alone.begin().await.unwrap();
    sqlx::raw_sql("CREATE TABLE marks (n int); INSERT INTO marks VALUES (1)")
        .execute(making.connection())
        .await
        .unwrap();
    let before = (read_key(&mut making).await, making.key().is_none());

    let mut bound = making.bind_to(Key::read("acme").unwrap()).await.unwrap();
    let after = (
        read_key(&mut bound).await,
        bound.key().map(|key| key.as_str().to_owned()),
    );
    let first = session(&mut bound).await.unwrap();
    bound.finish().await.unwrap();
    let mut later = alone.begin().await.unwrap();
    let later_read = (
        read_key(&mut later).await,
        session(&mut later).await.unwrap(),
    );
    drop(later);
    let kept = marks(&alone).await.unwrap();
    drop(alone);
    test.remove().await.unwrap();

    assert_eq!(before, (None, true));
    assert_eq!(after, (Some("acme".to_owned()), Some("acme".to_owned())));
    assert_eq!(kept, [1]);
    assert_eq!(later_read, (None, first));
}

/// A bound database binds a transaction bound to its own key, by whichever handle on the database it was bound, and no other.
///
/// Scenario: a test database is bound to `acme` and to `beta`. A transaction of `acme`'s is begun; one of the database bound to none; and one of the database bound to none, then bound to `acme` after its first statement.
///
/// Expected behavior:
/// - `acme` binds its own transaction, and the one bound to `acme` after its first statement;
/// - `beta` binds none of the three, and `acme` does not bind the transaction bound to none.
#[tokio::test]
async fn a_bound_database_binds_a_transaction_of_its_own_key_alone() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let acme = Bound::new(test.database().clone(), Key::read("acme").unwrap());
    let beta = Bound::new(test.database().clone(), Key::read("beta").unwrap());

    let own = acme.begin().await.unwrap();
    let none = test.database().begin().await.unwrap();
    let later = test
        .database()
        .begin()
        .await
        .unwrap()
        .bind_to(Key::read("acme").unwrap())
        .await
        .unwrap();
    let by_acme = [acme.binds(&own), acme.binds(&none), acme.binds(&later)];
    let by_beta = [beta.binds(&own), beta.binds(&none), beta.binds(&later)];
    drop((own, none, later, acme, beta));
    test.remove().await.unwrap();

    assert_eq!(by_acme, [true, false, true]);
    assert_eq!(by_beta, [false, false, false]);
}

/// A bound database binds no transaction of a key that its own key begins, or that begins its own: a key is the whole of it, and never a part.
///
/// Scenario: a test database is bound to `acme` and to `acme-x`, whose key begins with `acme`. A transaction of each is begun, and each database is asked whether it binds each of the two.
///
/// Expected behavior:
/// - `acme` binds its own transaction and not `acme-x`'s;
/// - `acme-x` binds its own transaction and not `acme`'s.
#[tokio::test]
async fn a_bound_database_binds_no_transaction_of_a_key_that_its_own_begins_or_that_begins_its_own()
{
    let (by_acme, by_longer) = bound_each("acme", "acme-x").await;

    assert_eq!(by_acme, [true, false]);
    assert_eq!(by_longer, [true, false]);
}

/// A bound database binds no transaction of a key that its own key ends, or that ends its own: a key is the whole of it, and never a part.
///
/// Scenario: a test database is bound to `acme` and to `x-acme`, whose key ends with `acme`. A transaction of each is begun, and each database is asked whether it binds each of the two.
///
/// Expected behavior:
/// - `acme` binds its own transaction and not `x-acme`'s;
/// - `x-acme` binds its own transaction and not `acme`'s.
#[tokio::test]
async fn a_bound_database_binds_no_transaction_of_a_key_that_its_own_ends_or_that_ends_its_own() {
    let (by_acme, by_longer) = bound_each("acme", "x-acme").await;

    assert_eq!(by_acme, [true, false]);
    assert_eq!(by_longer, [true, false]);
}

/// Binds a test database to `first` and to `longer`, begins a transaction of each, and returns whether the first binds its own and the other's, and whether the second binds its own and the other's.
async fn bound_each(first: &str, longer: &str) -> ([bool; 2], [bool; 2]) {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let first = Bound::new(test.database().clone(), Key::read(first).unwrap());
    let longer = Bound::new(test.database().clone(), Key::read(longer).unwrap());

    let of_first = first.begin().await.unwrap();
    let of_longer = longer.begin().await.unwrap();
    let by_first = [first.binds(&of_first), first.binds(&of_longer)];
    let by_longer = [longer.binds(&of_longer), longer.binds(&of_first)];
    drop((of_first, of_longer, first, longer));
    test.remove().await.unwrap();
    (by_first, by_longer)
}

/// A transaction bound to a key already is refused a second key, its own or another, before the server is asked anything.
///
/// Scenario: a test database is bound to `acme`. A transaction of it is asked to be bound to `beta`; another, to `acme` again; a transaction of the database bound to none, bound to `acme` after its first statement, is asked to be bound to `beta`; and a transaction bound to `acme` whose statement Postgres failed is asked to be bound to `beta`.
///
/// Expected behavior:
/// - each ask fails as `Failure::BoundAgain`;
/// - the last does too, and not as `25P02`, which Postgres answers every statement of a transaction after one that it failed.
#[tokio::test]
async fn a_bound_transaction_asked_for_a_second_key_is_refused_before_the_server_is_asked() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let acme = Bound::new(test.database().clone(), Key::read("acme").unwrap());
    let beta = || Key::read("beta").unwrap();

    let other = acme.begin().await.unwrap().bind_to(beta()).await.err();
    let same = acme
        .begin()
        .await
        .unwrap()
        .bind_to(acme.key().clone())
        .await
        .err();
    let later = test
        .database()
        .begin()
        .await
        .unwrap()
        .bind_to(Key::read("acme").unwrap())
        .await
        .unwrap()
        .bind_to(beta())
        .await
        .err();
    let mut failed = acme.begin().await.unwrap();
    let divided = sqlx::raw_sql("SELECT 1 / 0")
        .execute(failed.connection())
        .await
        .is_err();
    let after_failure = failed.bind_to(beta()).await.err();
    drop(acme);
    test.remove().await.unwrap();

    assert_eq!(other, Some(Failure::BoundAgain));
    assert_eq!(same, Some(Failure::BoundAgain));
    assert_eq!(later, Some(Failure::BoundAgain));
    assert!(divided);
    assert_eq!(after_failure, Some(Failure::BoundAgain));
}
