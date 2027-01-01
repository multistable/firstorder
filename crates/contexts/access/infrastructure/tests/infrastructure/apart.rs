// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of organisations kept apart: an actor's row and a token's are reached, by a database role that the row rule binds, in their organisation's transactions alone; the rows that a release before this one kept are the organisation `local`'s; and each organisation that was made before there were agents is given its own.

use std::slice;

use access_domain::Bearer;
use access_ports::suite::{Stores, actor, at, email, keep_persons_token, token};
use access_ports::{Found, Store};
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use firstorder_access_infrastructure::{HISTORY, LOCAL, PostgresStore, bound, migrate};
use pg::{Database, Failure as Postgres, StoreDatabase, TestDatabase};
use sqlx::migrate::Migrator;
use wire::access::{Kind, OrganisationId};

/// Returns the organisation's id `text`.
pub(crate) fn id(text: &str) -> OrganisationId {
    text.parse().unwrap()
}

/// Keeps, in `organisation`, the actor `n` of the person at `address` and the laptop's token `n` for them, in a unit of the store's, which is kept.
pub(crate) async fn kept(empty: &Empty, organisation: &str, address: &str, n: u8) {
    let store = empty.store_of(&id(organisation));
    let owner = email(address);
    let unit = empty.begin_in(id(organisation), at(0, 0)).await;
    let unit = keep_persons_token(&store, unit, &owner, actor(n), &token(n))
        .await
        .unwrap();
    empty.finish(unit).await;
}

/// Runs on `database`, which is empty, access's migrations of the versions before `version`, as a release that had none later ran them.
pub(crate) async fn migrated_before(database: &Database, version: i64) {
    let before: Vec<_> = sqlx::migrate!()
        .iter()
        .filter(|migration| migration.version < version)
        .cloned()
        .collect();
    pg::migrate(
        database,
        HISTORY,
        Migrator::with_migrations(before),
        &TestDatabase::ROLES.told(),
    )
    .await
    .unwrap();
}

/// An actor's row and a token's are read, and written, by a database role that the row rule binds, in their organisation's transactions alone: a transaction bound to another organisation, or to none, reaches none of them.
///
/// Scenario: as the callers' database role, the store keeps Grace's actor 1 and her token 1 in `acme`, and Ada's actor 2 and her token 2 in `beta`; the callers' database role then reads every actor and every token by hand, in a transaction bound to `acme`, in one bound to `beta` and in one bound to none, and, in one bound to `acme`, keeps an actor of `beta`, then a token of `beta`.
///
/// Expected behavior:
/// - bound to `acme`, it reads Grace's actor and the token 1 alone; bound to `beta`, Ada's and the token 2 alone; bound to none, no row;
/// - each keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn an_actors_and_a_tokens_rows_are_reached_in_their_organisations_transactions_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    kept(&empty, "acme", "grace@example.com", 1).await;
    kept(&empty, "beta", "ada@example.com", 2).await;
    let callers = empty.as_role(DatabaseRole::Callers);
    let read = "SELECT org::text, id::text FROM actors
        UNION ALL SELECT org::text, actor::text FROM tokens ORDER BY 1, 2";
    let mut rows = Vec::new();
    for bound in [Some("acme"), Some("beta"), None] {
        let mut reading = match bound {
            Some(key) => empty.bound(&id(key)).begin().await.unwrap(),
            None => callers.begin().await.unwrap(),
        };
        let found: Vec<(String, String)> = sqlx::query_as(read)
            .fetch_all(reading.connection())
            .await
            .unwrap();
        rows.push(found);
    }
    let in_acme = empty.bound(&id("acme"));
    let mut writing = in_acme.begin().await.unwrap();
    let actor_kept = sqlx::query(
        "INSERT INTO actors (org, id, kind, email)
        VALUES ('beta', '00000000-0000-0000-0000-000000000003', 'person', 'alan@example.com')",
    )
    .execute(writing.connection())
    .await
    .unwrap_err();
    drop(writing);
    let mut writing = in_acme.begin().await.unwrap();
    let token_kept = sqlx::query(
        "INSERT INTO tokens (org, hash, actor, kind, made, ends)
        VALUES ('beta', sha256('t'), '00000000-0000-0000-0000-000000000002', 'laptop', now(), now() + interval '1 day')",
    )
    .execute(writing.connection())
    .await
    .unwrap_err();
    drop(writing);
    empty.remove().await.unwrap();

    let grace = "00000000-0000-0000-0000-000000000001".to_owned();
    let ada = "00000000-0000-0000-0000-000000000002".to_owned();
    let row = |org: &str, actor: &String| (org.to_owned(), actor.clone());
    assert_eq!(
        rows,
        [
            vec![row("acme", &grace), row("acme", &grace)],
            vec![row("beta", &ada), row("beta", &ada)],
            vec![],
        ]
    );
    assert_eq!(
        [actor_kept, token_kept].map(|error| TestDatabase::code(&Postgres::of(&error))),
        ["42501", "42501"]
    );
}

/// The rows that a release before this one kept, which named no organisation, are the organisation `local`'s once this release's migration has run: the one organisation that every release before served.
///
/// Scenario: access's migrations before this release's run on an empty database; Grace's actor 1, the platform's actor 2 and Grace's laptop token 1, made far ahead, are kept by hand as that release keeps them, naming no organisation; access's migrations then all run; the store of `local`, by the id that access names it by, `LOCAL`, as the callers' database role, reads the token 1 and the actors of Grace's address; as the platform's, asks for its platform's actor with the id 3; and the store of `beta` reads the token 1.
///
/// Expected behavior:
/// - in `local`, the token 1 is live, Grace's actor 1's, her actor is the actor 1, and the platform is the actor 2, kept before;
/// - in `beta`, the token 1 is not kept.
#[tokio::test]
async fn the_rows_that_a_release_before_kept_are_the_local_organisations() {
    let made = StoreDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let test = made.test();
    migrated_before(test.database(), 5).await;
    let mut writing = test.database().begin().await.unwrap();
    sqlx::query(
        "INSERT INTO actors (id, kind, email) VALUES
            ('00000000-0000-0000-0000-000000000001', 'person', 'grace@example.com'),
            ('00000000-0000-0000-0000-000000000002', 'platform', NULL)",
    )
    .execute(writing.connection())
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO tokens (hash, actor, kind, made, ends) VALUES (
            $1, '00000000-0000-0000-0000-000000000001', 'laptop',
            timestamptz '2999-01-01 00:00:00+00', timestamptz '2999-01-31 00:00:00+00')",
    )
    .bind(&token(1).hash().bytes()[..])
    .execute(writing.connection())
    .await
    .unwrap();
    writing.finish().await.unwrap();
    migrate(test.database(), TestDatabase::ROLES).await.unwrap();
    let in_organisation = |role, key: &str| bound(made.as_role(role), &id(key));
    let grace = email("grace@example.com");

    let local = PostgresStore::new(in_organisation(DatabaseRole::Callers, LOCAL));
    let found = local.token(&token(1).hash()).await.unwrap();
    let actors = local.actors(slice::from_ref(&grace)).await.unwrap();
    let platform = in_organisation(DatabaseRole::Platform, LOCAL);
    let unit = platform.begin().await.unwrap();
    let (_, kept) = PostgresStore::new(platform)
        .platform(unit, actor(3))
        .await
        .unwrap();
    let other = PostgresStore::new(in_organisation(DatabaseRole::Callers, "beta"))
        .token(&token(1).hash())
        .await
        .unwrap();
    made.remove().await.unwrap();

    assert_eq!(found, Found::Live(Bearer::Laptop(actor(1))));
    assert_eq!(actors.into_values().collect::<Vec<_>>(), [actor(1)]);
    assert_eq!(kept, actor(2));
    assert_eq!(other, Found::NotKept);
}

/// Each organisation that is there as the agents' migration runs is given an actor of its own for each kind (of session).
///
/// Scenario: access's migrations before the sixteenth run on an empty database; `acme` and `beta` are made by hand as that release makes them, with no agent; access's migrations then all run; and each organisation's store, as the callers' database role, asks for the builds' actor with the id 1 and for the investigations' with the id 2.
///
/// Expected behavior:
/// - none of the four is of an id that was asked with, so that each was there before;
/// - they are four actors.
#[tokio::test]
async fn each_organisation_that_is_there_is_given_its_agents() {
    let made = StoreDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let database = made.test().database();
    migrated_before(database, 16).await;
    let mut writing = database.begin().await.unwrap();
    sqlx::query("INSERT INTO organisations (id, made) VALUES ('acme', now()), ('beta', now())")
        .execute(writing.connection())
        .await
        .unwrap();
    writing.finish().await.unwrap();
    migrate(database, TestDatabase::ROLES).await.unwrap();

    let mut agents = Vec::new();
    for organisation in ["acme", "beta"] {
        let callers = bound(made.as_role(DatabaseRole::Callers), &id(organisation));
        let unit = callers.begin().await.unwrap();
        let store = PostgresStore::new(callers);
        let (unit, build) = store.agent(unit, Kind::Build, actor(1)).await.unwrap();
        let (_, investigate) = store
            .agent(unit, Kind::Investigate, actor(2))
            .await
            .unwrap();
        agents.extend([build, investigate]);
    }
    made.remove().await.unwrap();

    assert!(
        !agents
            .iter()
            .any(|kept| [actor(1), actor(2)].contains(kept)),
        "{agents:?}"
    );
    agents.sort_unstable();
    agents.dedup();
    assert_eq!(agents.len(), 4);
}
