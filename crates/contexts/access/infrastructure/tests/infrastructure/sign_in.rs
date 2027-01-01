// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of signing in of its port's suite, each on an empty database of access's shape, as the callers' database role; and the clause that keeps organisations apart a second time as the migrations' database role, which no row rule binds. Then what only Postgres shows of it: the row that a binding leaves, that a code is kept by its digest alone, that a row is an invitation or a binding, that a database role that the row rule binds reaches it in its organisation's transactions alone, a row that does not read, and a database that the release before shaped.

use access_domain::Bearer;
use access_domain::sign_in::{Binding, Invitation, InvitationCode, Member};
use access_ports::suite::{self, Stores, actor, at, email, invitation, members, token};
use access_ports::{Failure, Found, SignIns, Store};
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use firstorder_access_infrastructure::{PostgresStore, bound, migrate};
use pg::{Failure as Postgres, StoreDatabase, TestDatabase};

use crate::apart::{id, migrated_before};

/// A binding takes the place of the invitation that it was made by, and the member's one row says the binding and since when, and nothing of the invitation.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role; then every row of `member_bindings` is read by hand.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists;
/// - there is one row: the member's, with the issuer and the subject of the identity, no code and no end, since the time of the unit that kept the binding, a second after that of the one that kept the invitation.
#[tokio::test]
async fn a_binding_takes_the_place_of_the_invitation() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_binding_takes_the_place_of_the_invitation(&empty).await;
    let mut reading = empty.database().begin().await.unwrap();
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT concat_ws(' ', org, member, issuer, subject, coalesce(code::text, 'no code'),
            coalesce(ends::text, 'no end'), since AT TIME ZONE 'UTC')
        FROM member_bindings",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    assert_eq!(
        rows,
        [
            "acme 00000000-0000-0000-0000-000000000001 https://issuer.example grace no code no end 2026-12-20 10:00:02"
        ]
    );
}

/// An invitation takes the place of what was kept of its member before: an earlier invitation, or a binding.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_later_invitation_takes_the_place_of_the_one_before() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_later_invitation_takes_the_place_of_the_one_before(&empty).await;
    empty.remove().await.unwrap();
}

/// A member is found by the identity that they are bound to and by their address, and nobody else is.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_member_is_found_by_their_identity_and_by_their_address() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_member_is_found_by_their_identity_and_by_their_address(&empty).await;
    empty.remove().await.unwrap();
}

/// An identity is bound to one member of an organisation at most.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_identity_is_bound_to_one_member_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_identity_is_bound_to_one_member_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// The members are read, and a binding kept, only in a unit that has locked the tokens.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_binding_read_or_kept_without_the_tokens_lock_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_binding_read_or_kept_without_the_tokens_lock_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A binding of one organisation is not found under another, as a database role that the row rule binds reads it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_binding_is_not_found_under_another_organisation() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_binding_is_not_found_under_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A binding of one organisation is not found under another, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_binding_is_not_found_under_another_organisation_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_binding_is_not_found_under_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// The members of an organisation that was removed are not found.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_removed_organisations_members_are_not_found() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_removed_organisations_members_are_not_found(&empty).await;
    empty.remove().await.unwrap();
}

/// An invitation or a binding of an actor who is no member is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_binding_of_whoever_is_no_member_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_binding_of_whoever_is_no_member_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// Whoever is no person, an automation or the platform, is neither invited nor bound.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn whoever_is_no_person_is_neither_invited_nor_bound() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::whoever_is_no_person_is_neither_invited_nor_bound(&empty).await;
    empty.remove().await.unwrap();
}

/// To keep a member as uninvited is misused, and leaves them as they were.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_member_kept_as_uninvited_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_member_kept_as_uninvited_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit says its one time, to the microsecond.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_says_its_one_time() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_unit_says_its_one_time(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation is there once the store keeps it and until it is removed.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisation_is_there_until_it_is_removed() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_organisation_is_there_until_it_is_removed(&empty).await;
    empty.remove().await.unwrap();
}

/// Returns, for `bytes`, how Postgres writes them in the JSON of a row that holds them.
pub(crate) async fn in_json(empty: &Empty, bytes: &[u8]) -> String {
    let mut reading = empty.database().begin().await.unwrap();
    sqlx::query_scalar("SELECT to_json($1::bytea)::text")
        .bind(bytes)
        .fetch_one(reading.connection())
        .await
        .unwrap()
}

/// The store keeps an invitation's code by its digest alone: no column of its row holds the code, neither its characters, as a text or as their bytes, nor the bytes that they are written from.
///
/// Scenario: Grace, a member, is invited by a code that is written from 32 bytes that are each 1, and every row of `member_bindings` is read back as the text of its JSON.
///
/// Expected behavior:
/// - there is one row, and it holds the code's digest;
/// - it holds none of the three forms of the code.
#[tokio::test]
async fn the_store_keeps_no_code_but_its_digest() {
    let empty = Empty::create().await.unwrap();
    members(&empty, &id("acme"), &[actor(1)]).await;
    let (invitation, code): (Invitation, InvitationCode) = Invitation::made(&[1; 32], at(0, 0));
    suite::invited(&empty, &id("acme"), actor(1), &invitation).await;
    let mut reading = empty.database().begin().await.unwrap();
    let rows: Vec<String> =
        sqlx::query_scalar("SELECT row_to_json(member_bindings)::text FROM member_bindings")
            .fetch_all(reading.connection())
            .await
            .unwrap();
    drop(reading);
    let digest = in_json(&empty, code.digest().bytes()).await;
    let characters = in_json(&empty, code.written().as_bytes()).await;
    let drawn = in_json(&empty, &[1; 32]).await;
    empty.remove().await.unwrap();

    assert_eq!(rows.len(), 1, "one row is kept");
    assert!(rows[0].contains(&digest), "the row holds the digest");
    let clear = [code.written(), &characters, &drawn].map(|clear| rows[0].contains(clear));
    assert_eq!(clear, [false; 3], "the row holds a form of the code");
}

/// A member's row is an invitation or a binding, each whole, and never both, neither or a part of one; and what it holds of a code is as long as a digest.
///
/// Scenario: Grace is a member; rows of hers are inserted by hand, each in a transaction of its own that is dropped, with these of an issuer, a subject, a digest and an end: all four, none, the first three, the identity with the end, each of the four alone, the issuer with the digest and the end, the identity alone, and the digest with the end; and the last again, with a digest of 31 bytes.
///
/// Expected behavior:
/// - each but the last three is refused by the check `member_bindings_invited_or_bound`, with the code of a check that a row breaks, `23514`;
/// - the identity alone, and the digest with the end, are taken;
/// - the shorter digest is refused by the check of the column `code`.
#[tokio::test]
async fn a_members_row_is_an_invitation_or_a_binding_and_never_both() {
    let empty = Empty::create().await.unwrap();
    members(&empty, &id("acme"), &[actor(1)]).await;
    let (issuer, subject) = (Some("https://issuer.example"), Some("grace"));
    let (digest, ends) = (Some(vec![1_u8; 32]), Some("2026-12-27 10:00:00+00"));
    let mut met = Vec::new();
    for (issuer, subject, code, ends) in [
        (issuer, subject, digest.clone(), ends),
        (None, None, None, None),
        (issuer, subject, digest.clone(), None),
        (issuer, subject, None, ends),
        (issuer, None, None, None),
        (None, subject, None, None),
        (None, None, digest.clone(), None),
        (None, None, None, ends),
        (issuer, None, digest.clone(), ends),
        (issuer, subject, None, None),
        (None, None, digest, ends),
        (None, None, Some(vec![1; 31]), ends),
    ] {
        let mut writing = empty.database().begin().await.unwrap();
        let error = sqlx::query(
            "INSERT INTO member_bindings (org, member, issuer, subject, code, ends, since)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001',
                $1, $2, $3, $4::text::timestamptz, now())",
        )
        .bind(issuer)
        .bind(subject)
        .bind(code)
        .bind(ends)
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
    let mut expected = vec![refused("member_bindings_invited_or_bound"); 9];
    expected.extend([None, None, refused("member_bindings_code_check")]);
    assert_eq!(met, expected);
}

/// A member's row is read, written and changed, by a database role that the row rule binds, in its organisation's transactions alone: a transaction bound to another organisation, or to none, reaches none of it.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`, and invited in each; the callers' database role reads every row of `member_bindings` by hand, in a transaction bound to `acme`, in one bound to `beta` and in one bound to none, and changes there the time since when each row of `beta` has stood; and, in one bound to `acme`, keeps a row of `beta`.
///
/// Expected behavior:
/// - bound to an organisation, it reads that one's row alone; bound to none, no row;
/// - it changes one row bound to `beta`, and none otherwise;
/// - the keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_bindings_row_is_reached_in_its_organisations_transactions_alone() {
    let empty = Empty::create().await.unwrap();
    for organisation in ["acme", "beta"] {
        members(&empty, &id(organisation), &[actor(1)]).await;
        suite::invited(&empty, &id(organisation), actor(1), &invitation(1)).await;
    }
    let callers = empty.as_role(DatabaseRole::Callers);
    let mut met = Vec::new();
    for bound in [Some("acme"), Some("beta"), None] {
        let mut asking = match bound {
            Some(key) => empty.bound(&id(key)).begin().await.unwrap(),
            None => callers.begin().await.unwrap(),
        };
        let read: Vec<String> = sqlx::query_scalar("SELECT org::text FROM member_bindings")
            .fetch_all(asking.connection())
            .await
            .unwrap();
        let changed = sqlx::query("UPDATE member_bindings SET since = now() WHERE org = 'beta'")
            .execute(asking.connection())
            .await
            .unwrap();
        met.push((read, changed.rows_affected()));
    }
    let mut writing = empty.bound(&id("acme")).begin().await.unwrap();
    let kept = sqlx::query(
        "INSERT INTO member_bindings (org, member, issuer, subject, since)
        VALUES ('beta', '00000000-0000-0000-0000-000000000001', 'https://issuer.example', 'grace', now())",
    )
    .execute(writing.connection())
    .await
    .unwrap_err();
    drop(writing);
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            (vec!["acme".to_owned()], 0),
            (vec!["beta".to_owned()], 1),
            (vec![], 0),
        ]
    );
    assert_eq!(TestDatabase::code(&Postgres::of(&kept)), "42501");
}

/// A member whose row does not read, as only a hand writes one, is `Corrupt`, with a sentence that names them and nothing that the row holds; and so is a member who is no person.
///
/// Scenario: Grace and the platform's actor, 1 and 2, are members of `acme`; Grace's row is kept by hand, as bound to the subject `gråce`, which no issuer gives; the store reads each by their actor.
///
/// Expected behavior:
/// - each read is `Corrupt`, by a sentence that says which member and what does not read of them.
#[tokio::test]
async fn a_members_row_that_does_not_read_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let store = empty.store();
    members(&empty, &id("acme"), &[actor(1)]).await;
    let unit = empty.begin(at(0, 0)).await;
    let (unit, platform) = store.platform(unit, actor(2)).await.unwrap();
    let unit = store.member(unit, platform).await.unwrap();
    empty.finish(unit).await;
    let mut writing = empty.database().begin().await.unwrap();
    sqlx::query(
        "INSERT INTO member_bindings (org, member, issuer, subject, since)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 'https://issuer.example', 'gråce', now())",
    )
    .execute(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();

    let mut met = Vec::new();
    for member in [actor(1), actor(2)] {
        let unit = empty.begin(at(1, 0)).await;
        let unit = store.lock_tokens(unit).await.unwrap();
        met.push(store.of_member(unit, member).await.err());
    }
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            "What is kept of the member 00000000-0000-0000-0000-000000000001 reads as neither an invitation nor a binding.",
            "The member 00000000-0000-0000-0000-000000000002 has no address that reads: a member is a person.",
        ]
        .map(|said| Some(Failure::Corrupt(said.to_owned())))
    );
}

/// A database that the release before this one shaped, and kept people and automations in, takes this release's migration: what it kept stands, each of its members is one who was not invited, and a person alone is then invited.
///
/// Scenario: access's migrations of the versions before 11 run on an empty database; `acme`, Grace's actor 1, who is its member, and an automation's actor 2, with its token 2, which ends in 2999, are kept by hand; access's migrations then all run; the store of `acme`, as the callers' database role, reads the token, reads Grace by her actor, keeps an invitation of hers and then one of the automation's, and reads Grace again.
///
/// Expected behavior:
/// - the token is live, and the automation's;
/// - Grace is read as not invited, and then as invited;
/// - her invitation is kept, and the automation's is `Corrupt`.
#[tokio::test]
async fn a_database_of_the_release_before_takes_the_bindings_of_its_members() {
    let made = StoreDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let test = made.test();
    migrated_before(test.database(), 11).await;
    test.kept(
        "INSERT INTO organisations (id, made) VALUES ('acme', now());
        INSERT INTO actors (org, id, kind, email) VALUES
            ('acme', '00000000-0000-0000-0000-000000000001', 'person', 'grace@example.com'),
            ('acme', '00000000-0000-0000-0000-000000000002', 'automation', NULL);
        INSERT INTO members (org, actor) VALUES ('acme', '00000000-0000-0000-0000-000000000001')",
    )
    .await
    .unwrap();
    let mut writing = test.database().begin().await.unwrap();
    sqlx::query(
        "INSERT INTO tokens (org, hash, actor, kind, made, ends) VALUES (
            'acme', $1, '00000000-0000-0000-0000-000000000002', 'auto',
            now(), timestamptz '2999-01-01 00:00:00+00')",
    )
    .bind(&token(2).hash().bytes()[..])
    .execute(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();
    migrate(test.database(), TestDatabase::ROLES).await.unwrap();

    let acme = bound(made.as_role(DatabaseRole::Callers), &id("acme"));
    let store = PostgresStore::new(acme.clone());
    let found = store.token(&token(2).hash()).await.unwrap();
    let unit = store
        .lock_tokens(acme.begin().await.unwrap())
        .await
        .unwrap();
    let (unit, before) = store.of_member(unit, actor(1)).await.unwrap();
    let invited = Binding::Invited(invitation(1));
    let unit = store.keep_binding(unit, actor(1), &invited).await.unwrap();
    unit.finish().await.unwrap();
    let unit = store
        .lock_tokens(acme.begin().await.unwrap())
        .await
        .unwrap();
    let refused = store.keep_binding(unit, actor(2), &invited).await.err();
    let unit = store
        .lock_tokens(acme.begin().await.unwrap())
        .await
        .unwrap();
    let (unit, after) = store.of_member(unit, actor(1)).await.unwrap();
    drop(unit);
    made.remove().await.unwrap();

    assert_eq!(found, Found::Live(Bearer::Automation(actor(2))));
    let grace = |binding| {
        Some(Member {
            actor: actor(1),
            address: email("grace@example.com"),
            binding,
        })
    };
    assert_eq!([before, after], [Binding::Uninvited, invited].map(grace));
    assert!(matches!(refused, Some(Failure::Corrupt(_))), "{refused:?}");
}
