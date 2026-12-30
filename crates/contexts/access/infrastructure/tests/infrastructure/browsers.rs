// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of a browser's sign-in of its port's suite, each on an empty database of access's shape, as the callers' database role; and the clause that keeps organisations apart a second time as the migrations' database role, which no row rule binds. Then what only a row shows, by the database's own clock: when a read writes the last use, that none brings back a sign-in that ended, that one ends thirty days after it was made, and a database that the release before shaped.

use access_domain::sign_in::SignInSecret;
use access_ports::suite::{self, actor, known_as, members, signed_in};
use firstorder_access_infrastructure::migrate;
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use pg::{Database, StoreDatabase, TestDatabase};

use crate::apart::{id, migrated_before};

/// A browser's sign-in is its member's until it has gone unused for twelve hours, by the database's clock.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_sign_in_unused_for_twelve_hours_is_not_found() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_sign_in_unused_for_twelve_hours_is_not_found(&empty).await;
    empty.remove().await.unwrap();
}

/// A sign-in ends when it is signed out of, and no other does.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_sign_in_ends_when_it_is_signed_out_of_and_no_other_does() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_sign_in_ends_when_it_is_signed_out_of_and_no_other_does(&empty).await;
    empty.remove().await.unwrap();
}

/// Every sign-in of a member ends at once, and nobody else's does.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_sign_in_of_a_member_ends_at_once() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::each_sign_in_of_a_member_ends_at_once(&empty).await;
    empty.remove().await.unwrap();
}

/// A sign-in of one organisation is not found under another, and nothing there ends it, as a database role that the row rule binds asks.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_sign_in_is_not_found_under_another_organisation() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_sign_in_is_not_found_under_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A sign-in of one organisation is not found under another, and nothing there ends it, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_sign_in_is_not_found_under_another_organisation_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_sign_in_is_not_found_under_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// The sign-ins of an organisation that was removed are not found.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_removed_organisations_sign_ins_are_not_found() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_removed_organisations_sign_ins_are_not_found(&empty).await;
    empty.remove().await.unwrap();
}

/// A sign-in is kept, and every one of a member's ended, only in a unit that has locked the tokens.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_sign_in_kept_or_every_one_ended_without_the_tokens_lock_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_sign_in_kept_or_every_one_ended_without_the_tokens_lock_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A sign-in of an actor who is no member is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_sign_in_of_whoever_is_no_member_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_sign_in_of_whoever_is_no_member_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// Returns when the sign-in of `secret` was made and when it was last used, as its row on `database` says, and the database's clock, each in microseconds since the Unix epoch.
async fn times(database: &Database, secret: &SignInSecret) -> (i64, i64, i64) {
    let mut reading = database.begin().await.unwrap();
    sqlx::query_as(
        "SELECT (extract(epoch FROM made) * 1000000)::bigint,
            (extract(epoch FROM used) * 1000000)::bigint,
            (extract(epoch FROM clock_timestamp()) * 1000000)::bigint
        FROM sign_ins WHERE secret = $1",
    )
    .bind(&secret.digest().bytes()[..])
    .fetch_one(reading.connection())
    .await
    .unwrap()
}

/// A read of a sign-in writes its use once 60 seconds have passed since the last that is kept, and not before, so that a page does not write at each request.
///
/// Scenario: Grace, a member, signed in from one browser 30 seconds ago and from another 60 seconds ago, by the database's clock, and used neither since; each is found, and its row read before and after; the second is then found once more, and its row read again.
///
/// Expected behavior:
/// - each is hers, each time, and its row says when it was made as before;
/// - the first's last use is when it was made;
/// - the second's is, after the first read, a time between the two readings of the clock around it, and, after the second, the same.
#[tokio::test]
async fn a_read_writes_the_last_use_once_a_minute() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let (acme, database) = (id("acme"), empty.database());
    members(&empty, &acme, &[actor(1)]).await;
    let early = signed_in(&empty, &acme, 30, actor(1), 1).await;
    let late = signed_in(&empty, &acme, 60, actor(1), 2).await;

    let (early_made, _, _) = times(database, &early).await;
    let (late_made, _, before) = times(database, &late).await;
    let mut found = Vec::new();
    for secret in [&early, &late] {
        found.push(known_as(&empty, &acme, secret).await);
    }
    let early_after = times(database, &early).await;
    let late_after = times(database, &late).await;
    found.push(known_as(&empty, &acme, &late).await);
    let late_again = times(database, &late).await;
    empty.remove().await.unwrap();

    assert_eq!(found, [Some(actor(1)); 3]);
    assert_eq!((early_after.0, early_after.1), (early_made, early_made));
    assert_eq!([late_after.0, late_again.0], [late_made; 2]);
    let (_, used, after) = late_after;
    assert!(before <= used && used <= after, "{before} {used} {after}");
    assert_eq!(late_again.1, used, "the use is written once");
}

/// A read in another organisation writes no use of a sign-in, by the store's own statement, as the migrations' database role runs it, which no row rule binds.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`, and signed in to `acme` 60 seconds ago, by the database's clock; that sign-in is looked for in `beta`, and its row read.
///
/// Expected behavior:
/// - it is not found there, and its last use is when it was made.
#[tokio::test]
async fn a_read_in_another_organisation_writes_no_use() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    for organisation in ["acme", "beta"].map(id) {
        members(&empty, &organisation, &[actor(1)]).await;
    }
    let secret = signed_in(&empty, &id("acme"), 60, actor(1), 1).await;

    let found = known_as(&empty, &id("beta"), &secret).await;
    let (made, used, _) = times(empty.database(), &secret).await;
    empty.remove().await.unwrap();

    assert_eq!(found, None);
    assert_eq!(used, made, "no use is written");
}

/// A read does not bring back a sign-in that ended: it writes no use of it, so that it stays ended.
///
/// Scenario: Grace, a member, signed in from one browser twelve hours ago, by the database's clock, and never used it since; it is looked for twice, and its row read.
///
/// Expected behavior:
/// - it is found neither time;
/// - its last use is when it was made.
#[tokio::test]
async fn a_read_does_not_bring_back_a_sign_in_that_ended() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let acme = id("acme");
    members(&empty, &acme, &[actor(1)]).await;
    let secret = signed_in(&empty, &acme, 43_200, actor(1), 1).await;

    let mut found = Vec::new();
    for _ in 0..2 {
        found.push(known_as(&empty, &acme, &secret).await);
    }
    let (made, used, _) = times(empty.database(), &secret).await;
    empty.remove().await.unwrap();

    assert_eq!(found, [None, None]);
    assert_eq!(used, made, "no use is written");
}

/// A sign-in ends thirty days after it was made, however it is used: no use moves that end, and none is written past it.
///
/// Scenario: Grace, a member, signed in from two browsers; the row of each is set by hand to a last use two minutes ago, by the database's clock, and to have been made 30 days ago, for the first, and five minutes later, for the second; each is looked for, and its row read before and after.
///
/// Expected behavior:
/// - the first is not found, and its last use is as it was;
/// - the second is hers, and its last use is later than it was; it was made when it was.
#[tokio::test]
async fn a_sign_in_ends_thirty_days_after_it_was_made_however_it_is_used() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let acme = id("acme");
    members(&empty, &acme, &[actor(1)]).await;
    let mut met = Vec::new();
    for (n, later) in [(1, 0_i64), (2, 300)] {
        let secret = signed_in(&empty, &acme, 0, actor(1), n).await;
        let mut writing = empty.database().begin().await.unwrap();
        sqlx::query(
            "UPDATE sign_ins SET used = clock_timestamp() - interval '2 minutes',
                made = clock_timestamp() - (2592000 - $2) * interval '1 second'
            WHERE secret = $1",
        )
        .bind(&secret.digest().bytes()[..])
        .bind(later)
        .execute(writing.connection())
        .await
        .unwrap();
        writing.finish().await.unwrap();
        let (made, used, _) = times(empty.database(), &secret).await;
        let found = known_as(&empty, &acme, &secret).await;
        let (made_after, used_after, _) = times(empty.database(), &secret).await;
        met.push((found, used_after > used, made_after == made));
    }
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [(None, false, true), (Some(actor(1)), true, true)],
        "whose each is, whether its last use moved, and whether it was made when it was"
    );
}

/// A database that the release before this one shaped, and kept a member in, takes this release's migration, and the member then signs in from a browser.
///
/// Scenario: access's migrations of the versions before 12 run on an empty database; `acme` and Grace's actor 1, who is its member and is bound to an identity, are kept by hand; access's migrations then all run; the count of the rows of the two new tables is read, and a sign-in is kept for Grace by hand, as the callers' database role in `acme`.
///
/// Expected behavior:
/// - each of the new tables holds no row, and her binding stands;
/// - the sign-in is kept.
#[tokio::test]
async fn a_database_of_the_release_before_takes_the_sign_ins_of_its_members() {
    let made = StoreDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let test = made.test();
    migrated_before(test.database(), 12).await;
    test.kept(
        "INSERT INTO organisations (id, made) VALUES ('acme', now());
        INSERT INTO actors (org, id, kind, email) VALUES
            ('acme', '00000000-0000-0000-0000-000000000001', 'person', 'grace@example.com');
        INSERT INTO members (org, actor) VALUES ('acme', '00000000-0000-0000-0000-000000000001');
        INSERT INTO member_bindings (org, member, issuer, subject, since) VALUES
            ('acme', '00000000-0000-0000-0000-000000000001', 'https://issuer.example', 'grace', now())",
    )
    .await
    .unwrap();
    migrate(test.database(), TestDatabase::ROLES).await.unwrap();

    let mut reading = test.database().begin().await.unwrap();
    let counted: (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM sign_in_requests), (SELECT count(*) FROM sign_ins),
            (SELECT count(*) FROM member_bindings WHERE subject = 'grace')",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    drop(reading);
    let callers = made.as_role(DatabaseRole::Callers);
    let acme = firstorder_access_infrastructure::bound(callers, &id("acme"));
    let mut writing = acme.begin().await.unwrap();
    let kept = sqlx::query(
        "INSERT INTO sign_ins (org, secret, member, made, used)
        VALUES ('acme', sha256('s'), '00000000-0000-0000-0000-000000000001', now(), now())",
    )
    .execute(writing.connection())
    .await
    .unwrap();
    drop(writing);
    made.remove().await.unwrap();

    assert_eq!(counted, (0, 0, 1));
    assert_eq!(kept.rows_affected(), 1);
}
