// SPDX-License-Identifier: Apache-2.0
//! Whose an installation (of an app) is: the organisation that its route names, found by the id that the service writes, and none where no route is kept or where that organisation was removed.

use access_infrastructure::PostgresRoutes;
use access_infrastructure::testing::Empty;
use firstorder_access_application::{App, Installation, route_of};
use wire::access::OrganisationId;

use crate::given::organisation;

/// Returns the installation of the app at GitHub that GitHub gives the id `id`.
fn installation(id: &str) -> Installation {
    Installation {
        app: App::GitHub,
        id: id.to_owned(),
    }
}

/// Makes a database that keeps `acme` and `beta`, the installations 42 and 43 as `acme`'s, and 7 as `beta`'s.
async fn kept() -> Empty {
    let empty = Empty::create().await.unwrap();
    for (organisation, ids) in [
        (organisation("acme"), vec!["42", "43"]),
        (organisation("beta"), vec!["7"]),
    ] {
        empty.keep_members(&organisation, &[]).await.unwrap();
        for id in ids {
            empty
                .keep_route(&installation(id), &organisation)
                .await
                .unwrap();
        }
    }
    empty
}

/// Asks whose the installation of each of `ids` is, as the callers' database role, on `empty`, with no organisation known.
async fn asked(empty: &Empty, ids: &[&str]) -> Vec<Option<OrganisationId>> {
    let routes = PostgresRoutes::new(empty.served().clone());
    let mut found = Vec::new();
    for id in ids {
        found.push(route_of(&routes, &installation(id)).await.unwrap());
    }
    found
}

/// An installation is the organisation's that its route names, found by the id that the service writes and by no other text; one with no route is nobody's.
///
/// Scenario: a database keeps the installations 42 and 43 as `acme`'s, and 7 as `beta`'s; it is asked whose 42, 43 and 7 are, and then whose 4, 042 and the empty text are.
///
/// Expected behavior:
/// - 42 and 43 are `acme`'s, and 7 is `beta`'s;
/// - each of the last three is nobody's.
#[tokio::test]
async fn an_installation_is_its_organisations_by_the_id_that_the_service_writes() {
    let empty = kept().await;

    let found = asked(&empty, &["42", "43", "7", "4", "042", ""]).await;
    empty.remove().await.unwrap();

    let (acme, beta) = (organisation("acme"), organisation("beta"));
    assert_eq!(
        found,
        [Some(acme.clone()), Some(acme), Some(beta), None, None, None]
    );
}

/// An installation of an organisation that was removed has no route, and is answered as one that was never kept, while another organisation's is found as before.
///
/// Scenario: a database keeps the installation 42 as `acme`'s, and 7 as `beta`'s; it is asked whose 42 is; `acme` is marked removed; then it is asked whose 42, 44, which nobody kept, and 7 are.
///
/// Expected behavior:
/// - 42 is `acme`'s before;
/// - after, 42 is nobody's, as 44 is, and 7 is `beta`'s.
#[tokio::test]
async fn an_installation_of_a_removed_organisation_has_no_route() {
    let empty = kept().await;

    let before = asked(&empty, &["42"]).await;
    let marked = empty.mark_removed(&organisation("acme")).await.unwrap();
    let after = asked(&empty, &["42", "44", "7"]).await;
    empty.remove().await.unwrap();

    assert!(marked, "`acme` was marked removed");
    assert_eq!(before, [Some(organisation("acme"))]);
    assert_eq!(after, [None, None, Some(organisation("beta"))]);
}
