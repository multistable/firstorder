// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the routes (of an installation): one installation is one organisation's, by the table's key, and another app's of the same id is another; a read with no organisation known reaches the routes, and no row of an organisation's own; and a read that fails is a failure, and not an installation with no route.

use access_ports::suite::{actor, bound_by, members};
use access_ports::{App, Failure, Installation, Routes};
use firstorder_access_infrastructure::PostgresRoutes;
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use pg::{Database, Failure as Postgres};

use crate::apart::{id, kept};

/// Returns the installation of the app at GitHub that GitHub numbers `number`.
fn installation(number: u64) -> Installation {
    Installation::numbered(App::GitHub, number)
}

/// Makes a database that keeps `acme`, whose member is the actor 1, and `beta`, and the installation 42 of the app at GitHub bound to `acme`, and whose store runs as `role`, which binds it: the platform's database role, or the migrations'.
async fn bound_to_acme(role: DatabaseRole) -> Empty {
    let empty = Empty::create_as(role).await.unwrap();
    members(&empty, &id("acme"), &[actor(1)]).await;
    empty.keep_members(&id("beta"), &[]).await.unwrap();
    bound_by(&empty, &id("acme"), 1, 42).await.unwrap();
    empty
}

/// Two organisations never have one installation: a second route of it is refused, whichever organisation's it would be, and the first stands.
///
/// Scenario: a database keeps `acme` and `beta`, and the installation 42 of the app at GitHub is bound to `acme`; the same installation's route is kept by hand as `beta`'s, and then again as `acme`'s; its route is then read.
///
/// Expected behavior:
/// - each of the two is refused, as a row of the key `routes_pkey` that is kept already;
/// - the route is `acme`'s.
#[tokio::test]
async fn two_organisations_never_have_one_installation() {
    let empty = bound_to_acme(DatabaseRole::Platform).await;
    let github = App::GitHub.word();

    let others = kept_by_hand(&empty, github, "42", "beta").await;
    let again = kept_by_hand(&empty, github, "42", "acme").await;
    let route = PostgresRoutes::new(empty.as_role(DatabaseRole::Callers))
        .route(&installation(42))
        .await;
    empty.remove().await.unwrap();

    let refused = Err(Postgres::Unique {
        constraint: Some("routes_pkey".to_owned()),
    });
    assert_eq!([others, again], [refused.clone(), refused]);
    assert_eq!(route, Ok(Some(id("acme"))));
}

/// Keeps by hand, as the tables' owner, the route of the installation `id` of the app whose word is `app`, as the organisation `organisation`'s.
async fn kept_by_hand(
    empty: &Empty,
    app: &str,
    id: &str,
    organisation: &str,
) -> Result<(), Postgres> {
    let mut writing = empty.database().begin().await?;
    sqlx::query("INSERT INTO routes (app, installation, organisation) VALUES ($1, $2, $3)")
        .bind(app)
        .bind(id)
        .bind(organisation)
        .execute(writing.connection())
        .await
        .map_err(|error| Postgres::of(&error))?;
    writing.finish().await
}

/// An app's installation is told apart from another app's of the same id: each has a route of its own, and what is asked of one app is never answered by another's route.
///
/// Scenario: a database keeps `acme` and `beta`, and the installation 42 of the app at GitHub is bound to `acme`; the installations 42 and 44 of another app are kept by hand as `beta`'s; then the routes of GitHub's 42 and 44 are read.
///
/// Expected behavior:
/// - both of the other app's are kept;
/// - GitHub's 42 is `acme`'s, and GitHub's 44 is nobody's.
#[tokio::test]
async fn an_apps_installation_is_told_apart_from_another_apps_of_the_same_id() {
    let empty = bound_to_acme(DatabaseRole::Platform).await;

    let others = [
        kept_by_hand(&empty, "other", "42", "beta").await,
        kept_by_hand(&empty, "other", "44", "beta").await,
    ];
    let routes = PostgresRoutes::new(empty.as_role(DatabaseRole::Callers));
    let found = [
        routes.route(&installation(42)).await,
        routes.route(&installation(44)).await,
    ];
    empty.remove().await.unwrap();

    assert_eq!(others, [Ok(()), Ok(())]);
    assert_eq!(found, [Ok(Some(id("acme"))), Ok(None)]);
}

/// A read that fails is a failure, and never an installation with no route.
///
/// Scenario: a database keeps the installation 42 of the app at GitHub bound to `acme`; its route is read as the platform's database role, which reads the route, and is granted nothing of the organisations, whose row says whether `acme` was removed; the database is dropped, and the route is read as the callers'.
///
/// Expected behavior:
/// - the first is `Corrupt`, with the code of a right not held, `42501`;
/// - the second is `Lost`.
#[tokio::test]
async fn a_read_that_fails_is_a_failure_and_not_an_installation_with_no_route() {
    let empty = bound_to_acme(DatabaseRole::Platform).await;
    let platform = PostgresRoutes::new(empty.as_role(DatabaseRole::Platform));
    let callers = PostgresRoutes::new(empty.as_role(DatabaseRole::Callers));

    let refused = platform.route(&installation(42)).await;
    empty.remove().await.unwrap();
    let dropped = callers.route(&installation(42)).await;

    let corrupt = Failure::Corrupt("Postgres failed with `42501`.".to_owned());
    assert_eq!([refused, dropped], [Err(corrupt), Err(Failure::Lost)]);
}

/// Reads, in one transaction of `database` bound to none, every route, whole, as the text of its JSON, and how many organisations, members, actors and tokens there are.
async fn read_bound_to_none(database: &Database) -> (Vec<String>, (i64, i64, i64, i64)) {
    let mut reading = database.begin().await.unwrap();
    let routes = sqlx::query_scalar("SELECT row_to_json(routes)::text FROM routes")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    let rows = sqlx::query_as(
        "SELECT (SELECT count(*) FROM organisations), (SELECT count(*) FROM members),
            (SELECT count(*) FROM actors), (SELECT count(*) FROM tokens)",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    (routes, rows)
}

/// What is read with no organisation known is a route, which gives an organisation's id beside the app and the service's own id, and no row of an organisation's own.
///
/// Scenario: a database keeps `acme` with Grace as its one member, her actor 1 and her token 1, and the installation 42 of the app at GitHub bound to it by a consent of hers; every route, and how many organisations, members, actors and tokens there are, is read by hand in a transaction bound to none, as the callers' database role and then as the tables' owner.
///
/// Expected behavior:
/// - either reads the one route, which is `github`, `42` and `acme`, and nothing else;
/// - the callers' reads no organisation, member, actor or token, and the owner one of each.
#[tokio::test]
async fn a_read_with_no_organisation_known_reaches_the_routes_and_no_organisations_row() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    kept(&empty, "acme", "grace@example.com", 1).await;
    empty.keep_members(&id("acme"), &[actor(1)]).await.unwrap();
    bound_by(&empty, &id("acme"), 1, 42).await.unwrap();

    let callers = read_bound_to_none(&empty.as_role(DatabaseRole::Callers)).await;
    let owner = read_bound_to_none(empty.database()).await;
    empty.remove().await.unwrap();

    let route = r#"{"app":"github","installation":"42","organisation":"acme"}"#;
    assert_eq!(callers, (vec![route.to_owned()], (0, 0, 0, 0)));
    assert_eq!(owner, (vec![route.to_owned()], (1, 1, 1, 1)));
}
