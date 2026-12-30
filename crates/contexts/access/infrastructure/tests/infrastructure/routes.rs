// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the routes (of an installation): one installation is one organisation's, by the table's key; and a read with no organisation known reaches the routes, and no row of an organisation's own.

use access_ports::suite::actor;
use access_ports::{App, Installation, Routes};
use firstorder_access_infrastructure::PostgresRoutes;
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use pg::{Database, Failure as Postgres};

use crate::apart::{id, kept};

/// Returns the installation 42 of the app at GitHub.
fn installation() -> Installation {
    Installation {
        app: App::GitHub,
        id: "42".to_owned(),
    }
}

/// Two organisations never have one installation: a second route of it is refused, whichever organisation's it would be, and the first stands.
///
/// Scenario: a database keeps `acme` and `beta`, and the installation 42 of the app at GitHub as `acme`'s; the same installation is kept by hand as `beta`'s, and then again as `acme`'s; its route is then read.
///
/// Expected behavior:
/// - each of the two is refused, as a row of the key `routes_pkey` that is kept already;
/// - the route is `acme`'s.
#[tokio::test]
async fn two_organisations_never_have_one_installation() {
    let empty = Empty::create().await.unwrap();
    let (acme, beta) = (id("acme"), id("beta"));
    let installation = installation();
    for organisation in [&acme, &beta] {
        empty.keep_members(organisation, &[]).await.unwrap();
    }
    empty.keep_route(&installation, &acme).await.unwrap();

    let others = empty.keep_route(&installation, &beta).await;
    let again = empty.keep_route(&installation, &acme).await;
    let route = PostgresRoutes::new(empty.served().clone())
        .route(&installation)
        .await;
    empty.remove().await.unwrap();

    let refused = Err(Postgres::Unique {
        constraint: Some("routes_pkey".to_owned()),
    });
    assert_eq!([others, again], [refused.clone(), refused]);
    assert_eq!(route, Ok(Some(acme)));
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
/// Scenario: a database keeps `acme` with Grace as its one member, her actor 1 and her token 1, and the installation 42 of the app at GitHub as `acme`'s; every route, and how many organisations, members, actors and tokens there are, is read by hand in a transaction bound to none, as the callers' database role and then as the tables' owner.
///
/// Expected behavior:
/// - either reads the one route, which is `github`, `42` and `acme`, and nothing else;
/// - the callers' reads no organisation, member, actor or token, and the owner one of each.
#[tokio::test]
async fn a_read_with_no_organisation_known_reaches_the_routes_and_no_organisations_row() {
    let empty = Empty::create().await.unwrap();
    kept(&empty, "acme", "grace@example.com", 1).await;
    empty.keep_members(&id("acme"), &[actor(1)]).await.unwrap();
    empty
        .keep_route(&installation(), &id("acme"))
        .await
        .unwrap();

    let callers = read_bound_to_none(&empty.as_role(DatabaseRole::Callers)).await;
    let owner = read_bound_to_none(empty.database()).await;
    empty.remove().await.unwrap();

    let route = r#"{"app":"github","installation":"42","organisation":"acme"}"#;
    assert_eq!(callers, (vec![route.to_owned()], (0, 0, 0, 0)));
    assert_eq!(owner, (vec![route.to_owned()], (1, 1, 1, 1)));
}
