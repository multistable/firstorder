// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of the grants of its port's suite, each on an empty database of access's shape, as the callers' database role; and the two clauses that keep organisations apart a second time as the migrations' database role, which no row rule binds. Then what only Postgres shows of the grants: the rows that a grant and its revocation leave, that a database role that the row rule binds reaches them in their organisation's transactions alone, that the platform's reads the live ones, what each database role is refused of them, and a row that does not read.

use access_ports::suite::{self, Stores, actor, at, at_board, members};
use access_ports::{Failure, Store};
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use firstorder_access_infrastructure::{PostgresStore, bound};
use pg::{Bound, Failure as Postgres, TestDatabase};
use sqlx::AssertSqlSafe;
use wire::access::GrantId;

use crate::apart::id;

/// A member's grants are those kept for them and not revoked, in the order that they were given in.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grant_is_kept_and_read_until_it_is_revoked() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_grant_is_kept_and_read_until_it_is_revoked(&empty).await;
    empty.remove().await.unwrap();
}

/// The live grants are every member's that are kept and not revoked, in the order that they were given in.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_live_grants_are_every_members_that_are_not_revoked() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::the_live_grants_are_every_members_that_are_not_revoked(&empty).await;
    empty.remove().await.unwrap();
}

/// A revoked grant is kept, and read as revoked; a grant is revoked once, and only where it is kept.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_revoked_grant_is_kept_and_read_as_revoked() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_revoked_grant_is_kept_and_read_as_revoked(&empty).await;
    empty.remove().await.unwrap();
}

/// A grant kept or revoked in a unit that has not locked the grants is misused, and changes nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grant_kept_or_revoked_without_the_grants_lock_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_grant_kept_or_revoked_without_the_grants_lock_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A grant that the store keeps already is not kept again: it is `Corrupt`.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grant_kept_twice_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_grant_kept_twice_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// A grant to an actor who is no member is `Corrupt`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grant_to_an_actor_who_is_no_member_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_grant_to_an_actor_who_is_no_member_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// A grant given, or revoked, by an actor that no unit kept is `Corrupt`, and changes nothing.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grant_given_or_revoked_by_an_actor_that_no_unit_kept_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_grant_given_or_revoked_by_an_actor_that_no_unit_kept_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// A grant whose place, or whom it is to, this program does not know is `Corrupt`, and is not kept.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grant_to_whom_or_at_a_place_not_known_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_grant_to_whom_or_at_a_place_not_known_is_corrupt(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units that lock the grants at once, the second waits until the first ends, and reads what it kept; a unit that only reads them waits for none.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_that_lock_the_grants_at_once_the_second_waits() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::of_two_units_that_lock_the_grants_at_once_the_second_waits(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit that is not given the grants' lock in time is `Busy`.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grants_lock_not_given_in_time_is_busy() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_grants_lock_not_given_in_time_is_busy(&empty).await;
    empty.remove().await.unwrap();
}

/// An actor who is no member of the organisation has no grants.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_actor_who_is_no_member_has_no_grants() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_actor_who_is_no_member_has_no_grants(&empty).await;
    empty.remove().await.unwrap();
}

/// A grant that another organisation alone keeps is not revoked, as a database role that the row rule binds revokes it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grant_that_another_organisation_keeps_is_not_revoked() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_grant_that_another_organisation_keeps_is_not_revoked(&empty).await;
    empty.remove().await.unwrap();
}

/// A grant that another organisation alone keeps is not revoked, by the store's own statement, as the migrations' database role runs it, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_grant_that_another_organisation_keeps_is_not_revoked_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_grant_that_another_organisation_keeps_is_not_revoked(&empty).await;
    empty.remove().await.unwrap();
}

/// One organisation's grants' lock keeps no unit of another waiting.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_organisations_grants_lock_keeps_no_other_waiting() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::one_organisations_grants_lock_keeps_no_other_waiting(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation's grants are not found under another's, as a database role that the row rule binds reads them.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_grants_are_not_found_under_another() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_organisations_grants_are_not_found_under_another(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation's grants are not found under another's, by the store's own statements, as the migrations' database role reads them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_grants_are_not_found_under_another_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_organisations_grants_are_not_found_under_another(&empty).await;
    empty.remove().await.unwrap();
}

/// Keeps, in `organisation`, the actor 1 as a member and the grant 1 of `engineer` at the board `factory` to them, given by the actor 2 at 0 s, then revokes it by the actor 1 at 1 s, each in a unit of the store's, which is kept.
async fn given_and_revoked(empty: &Empty, organisation: &str) {
    let organisation = id(organisation);
    let store = empty.store_of(&organisation);
    members(empty, &organisation, &[actor(1), actor(2)]).await;
    let unit = empty.begin_in(organisation.clone(), at(0, 0)).await;
    let unit = store.lock_grants(unit).await.unwrap();
    let grant = at_board(1, actor(1), "engineer");
    let unit = store.keep_grant(unit, &grant, actor(2)).await.unwrap();
    empty.finish(unit).await;
    let unit = empty.begin_in(organisation, at(1, 0)).await;
    let unit = store.lock_grants(unit).await.unwrap();
    let unit = store
        .revoke_grant(unit, GrantId::numbered(1), actor(1))
        .await
        .unwrap();
    empty.finish(unit).await;
}

/// Returns the code with which `database` refuses `statement`, a test's own, in a transaction bound to its organisation, or none where it runs it.
async fn refused(database: &Bound, statement: &str) -> Option<String> {
    let mut asking = database.begin().await.unwrap();
    let error = sqlx::query(AssertSqlSafe(statement.to_owned()))
        .execute(asking.connection())
        .await
        .err()?;
    Some(TestDatabase::code(&Postgres::of(&error)))
}

/// A grant's row says who gave it and when, and its revocation's who revoked it and when, each at its unit's time.
///
/// Scenario: in `acme`, the grant 1 is kept to the actor 1 at the board `factory`, by the actor 2, in a unit at 0 s, and revoked by the actor 1 in a unit at 1 s; both rows are read by hand.
///
/// Expected behavior:
/// - the grant's row holds its member, role and board, the actor 2 and 0 s;
/// - the revocation's holds the actor 1 and 1 s.
#[tokio::test]
async fn a_grants_row_and_its_revocations_say_who_and_when() {
    let empty = Empty::create().await.unwrap();
    given_and_revoked(&empty, "acme").await;
    let mut reading = empty.database().begin().await.unwrap();
    let grant: (String, String, String, String, String) = sqlx::query_as(
        "SELECT member::text, role, board, given_by::text, (since AT TIME ZONE 'UTC')::text
        FROM grants",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    let revocation: (String, String, String) = sqlx::query_as(
        "SELECT id::text, revoked_by::text, (at AT TIME ZONE 'UTC')::text FROM revocations",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    let first = "00000000-0000-0000-0000-000000000001".to_owned();
    let second = "00000000-0000-0000-0000-000000000002".to_owned();
    assert_eq!(
        grant,
        (
            first.clone(),
            "engineer".to_owned(),
            "factory".to_owned(),
            second,
            "2026-12-20 10:00:00".to_owned()
        )
    );
    assert_eq!(
        revocation,
        (first.clone(), first, "2026-12-20 10:00:01".to_owned())
    );
}

/// A grant's row and a revocation's are read, and written, by a database role that the row rule binds, in their organisation's transactions alone: a transaction bound to another organisation, or to none, reaches none of them.
///
/// Scenario: the grant 1 is kept and revoked in `acme`, and another of the same id in `beta`; the callers' database role then reads every grant and every revocation by hand, in a transaction bound to `acme`, in one bound to `beta` and in one bound to none, and, in one bound to `acme`, keeps a grant of `beta`, then a revocation of `beta`.
///
/// Expected behavior:
/// - bound to an organisation, it reads that one's grant and revocation alone; bound to none, no row;
/// - each keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_grants_and_a_revocations_rows_are_reached_in_their_organisations_transactions_alone() {
    let empty = Empty::create().await.unwrap();
    given_and_revoked(&empty, "acme").await;
    given_and_revoked(&empty, "beta").await;
    let callers = empty.as_role(DatabaseRole::Callers);
    let mut rows = Vec::new();
    for bound in [Some("acme"), Some("beta"), None] {
        let mut reading = match bound {
            Some(key) => empty.bound(&id(key)).begin().await.unwrap(),
            None => callers.begin().await.unwrap(),
        };
        let found: Vec<String> = sqlx::query_scalar(
            "SELECT org || ' grant' FROM grants
            UNION ALL SELECT org || ' revocation' FROM revocations ORDER BY 1",
        )
        .fetch_all(reading.connection())
        .await
        .unwrap();
        rows.push(found);
    }
    let mut met = Vec::new();
    for statement in [
        "INSERT INTO grants (org, id, member, role, given_by, since)
        VALUES ('beta', '00000000-0000-0000-0000-000000000002',
            '00000000-0000-0000-0000-000000000001', 'viewer',
            '00000000-0000-0000-0000-000000000001', now())",
        "INSERT INTO revocations (org, id, revoked_by, at)
        VALUES ('beta', '00000000-0000-0000-0000-000000000001',
            '00000000-0000-0000-0000-000000000001', now())",
    ] {
        let mut writing = empty.bound(&id("acme")).begin().await.unwrap();
        let error = sqlx::query(statement)
            .execute(writing.connection())
            .await
            .unwrap_err();
        met.push(TestDatabase::code(&Postgres::of(&error)));
    }
    empty.remove().await.unwrap();

    assert_eq!(
        rows,
        [
            vec!["acme grant", "acme revocation"],
            vec!["beta grant", "beta revocation"],
            vec![],
        ]
    );
    assert_eq!(met, ["42501", "42501"]);
}

/// The platform's database role reads the live grants, in its transaction's organisation alone.
///
/// Scenario: in `acme`, the grant 1 is kept and revoked, and the grant 2, of `viewer`, is then kept to the actor 2, each as the callers' database role; the store of `acme`, run as the platform's, reads the live grants, and so does that of `beta`, which keeps none.
///
/// Expected behavior:
/// - `acme`'s are the grant 2 alone, and `beta` has none.
#[tokio::test]
async fn the_platforms_database_role_reads_the_live_grants() {
    let empty = Empty::create().await.unwrap();
    given_and_revoked(&empty, "acme").await;
    let second = at_board(2, actor(2), "viewer");
    let unit = empty.begin(at(2, 0)).await;
    let unit = empty.store().lock_grants(unit).await.unwrap();
    let unit = empty.store().keep_grant(unit, &second, actor(1)).await;
    empty.finish(unit.unwrap()).await;
    let mut read = Vec::new();
    for organisation in ["acme", "beta"] {
        let platform = empty.as_role(DatabaseRole::Platform);
        let store = PostgresStore::new(bound(platform, &id(organisation)));
        read.push(store.live_grants().await);
    }
    empty.remove().await.unwrap();

    assert_eq!(read, [Ok(vec![second]), Ok(vec![])]);
}

/// Neither of access's database roles changes a grant or a revocation, and the platform's keeps none.
///
/// Scenario: on an empty database of access's shape, in transactions bound to `acme`, the callers' database role updates and deletes the grants, then the revocations; the platform's does each too, and keeps in each table a row of `acme` alone, which the row rule lets by, so that only a right not held refuses it with this code: with the right, the row's other columns, left out, would.
///
/// Expected behavior:
/// - each of the ten is refused, as a right not held, `42501`.
#[tokio::test]
async fn no_database_role_changes_a_grant_and_the_platforms_keeps_none() {
    let empty = Empty::create().await.unwrap();
    let mut met = Vec::new();
    let changes = [
        "UPDATE grants SET role = 'admin'",
        "DELETE FROM grants",
        "UPDATE revocations SET at = now()",
        "DELETE FROM revocations",
    ];
    let kept = [
        "INSERT INTO grants (org) VALUES ('acme')",
        "INSERT INTO revocations (org) VALUES ('acme')",
    ];
    let callers = bound(empty.as_role(DatabaseRole::Callers), &id("acme"));
    for statement in changes {
        met.push(refused(&callers, statement).await);
    }
    let platform = bound(empty.as_role(DatabaseRole::Platform), &id("acme"));
    for statement in changes.into_iter().chain(kept) {
        met.push(refused(&platform, statement).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(met, vec![Some("42501".to_owned()); 10]);
}

/// A grant's row whose role or whose board is no id, as only a hand writes one, is `Corrupt`, and says which, by its id, among its member's grants and among every member's.
///
/// Scenario: in `acme`, the migrations' database role keeps by hand, to the actor 1, the grant 1 of the role `No Role` and, to the actor 2, the grant 2 of `viewer` at the empty board; the store reads the grant 1, the grant 2, the actor 1's grants and every member's, the grant 1 first.
///
/// Expected behavior:
/// - each read is `Corrupt`, naming the grant and what of it does not read.
#[tokio::test]
async fn a_grants_row_that_does_not_read_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    members(&empty, &id("acme"), &[actor(1), actor(2)]).await;
    let mut writing = empty.database().begin().await.unwrap();
    for (member, role, board) in [(actor(1), "No Role", "factory"), (actor(2), "viewer", "")] {
        sqlx::query(
            "INSERT INTO grants (org, id, member, role, board, given_by, since)
            VALUES ('acme', $1, $1, $2, $3, $1, now())",
        )
        .bind(member.as_uuid())
        .bind(role)
        .bind(board)
        .execute(writing.connection())
        .await
        .unwrap();
    }
    writing.finish().await.unwrap();

    let role = store
        .grant(empty.begin(at(0, 0)).await, GrantId::numbered(1))
        .await
        .err();
    let board = store
        .grant(empty.begin(at(0, 0)).await, GrantId::numbered(2))
        .await
        .err();
    let listed = store
        .grants(empty.begin(at(0, 0)).await, actor(1))
        .await
        .err();
    let every = store.live_grants().await.err();
    empty.remove().await.unwrap();

    let said = |failure: Option<Failure>| match failure {
        Some(Failure::Corrupt(sentence)) => sentence
            .split_once(" does not read: ")
            .map(|(said, _)| said.to_owned()),
        other => Some(format!("{other:?}")),
    };
    let role_said = "The role of the grant 00000000-0000-0000-0000-000000000001".to_owned();
    assert_eq!(said(role), Some(role_said.clone()));
    assert_eq!(
        said(board),
        Some("The board of the grant 00000000-0000-0000-0000-000000000002".to_owned())
    );
    assert_eq!(said(listed), Some(role_said.clone()));
    assert_eq!(said(every), Some(role_said));
}
