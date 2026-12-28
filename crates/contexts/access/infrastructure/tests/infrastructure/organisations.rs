// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the organisations: their ids, as the table's domain takes them, are the ids that an organisation's type takes, each a key of a database; a member's row, and an organisation's own, is reached in its organisation's transactions alone; and the organisations are read across all of them, by their ids.

use access_ports::suite::{Stores, actor, email};
use access_ports::{Organisation, Store};
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use firstorder_access_infrastructure::{bound, organisations};
use pg::{Failure as Postgres, Key, TestDatabase};
use wire::access::OrganisationId;
use wire::board::ActorId;

/// Texts at each edge of an organisation's id: its length, its first character, and the characters that follow.
const EDGES: [&str; 14] = [
    "a",
    "ab",
    "a-",
    "a1",
    "abcdefghijklmnopqrstuvwxyz0123456789-ab",
    "abcdefghijklmnopqrstuvwxyz0123456789-abc",
    "1a",
    "-a",
    "Ab",
    "aB",
    "a_b",
    "a b",
    "a.b",
    "aé",
];

/// Makes the organisation `id` in a unit bound to none, by its own store, run as the migrations' database role, with the person at `address`, the actor `n`, as its member.
async fn made(empty: &Empty, id: &str, address: &str, n: u8) -> ActorId {
    let id: OrganisationId = id.parse().unwrap();
    let store = empty.store_of(&id);
    let unit = empty.unbound().await;
    let (unit, kept) = store.organisation(unit).await.unwrap();
    let (unit, member) = store.actor(unit, &email(address), actor(n)).await.unwrap();
    let unit = store.member(unit, member).await.unwrap();
    store.finish(unit).await.unwrap();
    assert_eq!(kept, Organisation::New);
    member
}

/// The table's domain takes a text as an organisation's id exactly where the id's type takes it, at each of its edges, and each id that it takes is a key of a database.
///
/// Scenario: on an empty database of access's shape, each text at an edge of an id (one character and two, 39 and 40, a first character that is a digit, a hyphen or upper case, and a later one that is upper case, an underscore, a space, a full stop or not ASCII) is read as an `OrganisationId`, cast to the domain `org_id`, and, where the type takes it, read as a key.
///
/// Expected behavior:
/// - the domain takes each text that the type takes, and refuses each that it refuses, with the code of a check that a value breaks, `23514`;
/// - each text that the type takes is a key.
#[tokio::test]
async fn the_domain_takes_the_ids_that_the_type_takes_and_each_is_a_key() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let mut domain = Vec::new();
    for text in EDGES {
        let mut reading = empty.database().begin().await.unwrap();
        let cast = sqlx::query("SELECT $1::text::org_id")
            .bind(text)
            .execute(reading.connection())
            .await
            .err();
        drop(reading);
        domain.push(cast.map(|error| TestDatabase::code(&Postgres::of(&error))));
    }
    empty.remove().await.unwrap();
    let typed: Vec<Option<String>> = EDGES
        .iter()
        .map(|text| {
            text.parse::<OrganisationId>()
                .err()
                .map(|_| "23514".to_owned())
        })
        .collect();
    let keys = EDGES
        .iter()
        .filter(|text| text.parse::<OrganisationId>().is_ok())
        .all(|text| Key::read(text).is_ok());

    assert_eq!(domain, typed);
    assert_eq!(typed.iter().filter(|code| code.is_none()).count(), 4);
    assert!(keys);
}

/// A member's row is read, and written, by a database role that the row rule binds, in its organisation's transactions alone: a transaction bound to another organisation, or to none, reaches none of it.
///
/// Scenario: `acme` is made with Grace as its member, and `beta` with Ada; the callers' database role, which is granted nothing of the members, is granted their reading and their keeping by hand, as no migration grants them yet; it then reads the members in a transaction bound to `acme`, in one bound to `beta` and in one bound to none, and keeps Grace as a member of `beta` in a transaction bound to `acme`.
///
/// Expected behavior:
/// - bound to `acme`, it reads Grace's row alone; bound to `beta`, Ada's alone; bound to none, no row;
/// - the keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_members_row_is_reached_in_its_organisations_transactions_alone() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let grace = made(&empty, "acme", "grace@example.com", 1).await;
    let ada = made(&empty, "beta", "ada@example.com", 2).await;
    let mut granting = empty.database().begin().await.unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "GRANT SELECT, INSERT ON members TO {}",
        TestDatabase::ROLES.callers
    )))
    .execute(granting.connection())
    .await
    .unwrap();
    granting.finish().await.unwrap();
    let callers = empty.as_role(DatabaseRole::Callers);
    let in_organisation = |key: &str| bound(callers.clone(), &key.parse().unwrap());
    let read = "SELECT org::text, actor FROM members ORDER BY org";

    let mut in_acme = in_organisation("acme").begin().await.unwrap();
    let acme: Vec<(String, uuid::Uuid)> = sqlx::query_as(read)
        .fetch_all(in_acme.connection())
        .await
        .unwrap();
    let kept = sqlx::query("INSERT INTO members (org, actor) VALUES ('beta', $1)")
        .bind(grace.as_uuid())
        .execute(in_acme.connection())
        .await
        .unwrap_err();
    drop(in_acme);
    let mut in_beta = in_organisation("beta").begin().await.unwrap();
    let beta: Vec<(String, uuid::Uuid)> = sqlx::query_as(read)
        .fetch_all(in_beta.connection())
        .await
        .unwrap();
    drop(in_beta);
    let mut in_none = callers.begin().await.unwrap();
    let none: Vec<(String, uuid::Uuid)> = sqlx::query_as(read)
        .fetch_all(in_none.connection())
        .await
        .unwrap();
    drop(in_none);
    empty.remove().await.unwrap();

    assert_eq!(acme, [("acme".to_owned(), grace.as_uuid())]);
    assert_eq!(beta, [("beta".to_owned(), ada.as_uuid())]);
    assert_eq!(none, []);
    assert_eq!(TestDatabase::code(&Postgres::of(&kept)), "42501");
}

/// An organisation's row is read, by each of access's two database roles that the row rule binds, in its own transactions alone: a transaction bound to another organisation, or to none, reads none of it, and one bound to another writes none.
///
/// Scenario: `acme` and `beta` are made, and `beta` is marked removed; the platform's database role, which is granted nothing of the organisations, is granted their reading and their keeping by hand, as no migration grants them; the callers' database role, and then the platform's, reads every organisation by hand, and whether each was removed, in a transaction bound to `acme`, in one bound to `beta`, in one bound to `gamma`, which nobody made, and in one bound to none; and the platform's keeps a row of `beta` in a transaction bound to `acme`.
///
/// Expected behavior:
/// - bound to `acme`, each reads `acme` alone, which stands; bound to `beta`, `beta` alone, which was removed;
/// - bound to `gamma` or to none, each reads no row;
/// - the keeping is refused by the row rule, with the code of a right not held, `42501`, and not as an id that is there already.
#[tokio::test]
async fn an_organisations_row_is_read_in_its_own_transactions_alone() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    made(&empty, "acme", "grace@example.com", 1).await;
    made(&empty, "beta", "ada@example.com", 2).await;
    let marked = empty.mark_removed(&"beta".parse().unwrap()).await.unwrap();
    let mut granting = empty.database().begin().await.unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "GRANT SELECT, INSERT ON organisations TO {}",
        TestDatabase::ROLES.platform
    )))
    .execute(granting.connection())
    .await
    .unwrap();
    granting.finish().await.unwrap();

    let mut rows = Vec::new();
    for role in [DatabaseRole::Callers, DatabaseRole::Platform] {
        let database = empty.as_role(role);
        for key in [Some("acme"), Some("beta"), Some("gamma"), None] {
            let mut reading = match key {
                Some(key) => bound(database.clone(), &key.parse().unwrap()).begin().await,
                None => database.begin().await,
            }
            .unwrap();
            let read: Vec<(String, bool)> = sqlx::query_as(
                "SELECT id::text, removed IS NOT NULL FROM organisations ORDER BY id",
            )
            .fetch_all(reading.connection())
            .await
            .unwrap();
            rows.push((role, key, read));
        }
    }
    let platform = empty.as_role(DatabaseRole::Platform);
    let mut in_acme = bound(platform, &"acme".parse().unwrap())
        .begin()
        .await
        .unwrap();
    let kept = sqlx::query("INSERT INTO organisations (id, made) VALUES ('beta', now())")
        .execute(in_acme.connection())
        .await
        .unwrap_err();
    drop(in_acme);
    empty.remove().await.unwrap();

    assert!(marked, "`beta` was marked removed");
    let acme = || vec![("acme".to_owned(), false)];
    let beta = || vec![("beta".to_owned(), true)];
    assert_eq!(
        rows,
        [
            (DatabaseRole::Callers, Some("acme"), acme()),
            (DatabaseRole::Callers, Some("beta"), beta()),
            (DatabaseRole::Callers, Some("gamma"), vec![]),
            (DatabaseRole::Callers, None, vec![]),
            (DatabaseRole::Platform, Some("acme"), acme()),
            (DatabaseRole::Platform, Some("beta"), beta()),
            (DatabaseRole::Platform, Some("gamma"), vec![]),
            (DatabaseRole::Platform, None, vec![]),
        ]
    );
    assert_eq!(TestDatabase::code(&Postgres::of(&kept)), "42501");
}

/// The organisations of a database are read by their ids, a run of them at a time, each with when it was made and, where it was, removed.
///
/// Scenario: `beta`, `a-1`, `a1` and `acme` are made, in that order, and `acme` is marked removed; the first three are read, then those after the last of them, and then those after `beta-1`, an id that none has.
///
/// Expected behavior:
/// - the three are `a-1`, `a1` and `acme`, in the order of their bytes; after `acme` is `beta` alone; and after `beta-1`, none;
/// - `acme` alone was removed, at the time at which it was made.
#[tokio::test]
async fn the_organisations_are_read_by_their_ids_a_run_at_a_time() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    for (n, id) in (1..).zip(["beta", "a-1", "a1", "acme"]) {
        made(&empty, id, "grace@example.com", n).await;
    }
    let mut removing = empty.database().begin().await.unwrap();
    sqlx::raw_sql("UPDATE organisations SET removed = made WHERE id = 'acme'")
        .execute(removing.connection())
        .await
        .unwrap();
    removing.finish().await.unwrap();

    let id = |text: &str| -> OrganisationId { text.parse().unwrap() };
    let first = organisations(empty.database(), None, 3).await.unwrap();
    let rest = organisations(empty.database(), Some(&id("acme")), 3).await;
    let none = organisations(empty.database(), Some(&id("beta-1")), 3).await;
    empty.remove().await.unwrap();

    let ids: Vec<&str> = first.iter().map(|kept| kept.id.as_str()).collect();
    assert_eq!(ids, ["a-1", "a1", "acme"]);
    let rest: Vec<OrganisationId> = rest.unwrap().into_iter().map(|kept| kept.id).collect();
    assert_eq!(rest, [id("beta")]);
    assert_eq!(none, Ok(Vec::new()));
    let removed = first.iter().map(|kept| kept.removed);
    assert_eq!(
        removed.collect::<Vec<_>>(),
        [None, None, Some(first[2].made)]
    );
}
