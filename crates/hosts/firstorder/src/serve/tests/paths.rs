// SPDX-License-Identifier: Apache-2.0
//! What whoever sends a path whose parts are no text is told, by the whole router that `serve` serves. It stands apart from the tests of what that router mounts, which need no database: a router answers a request only with its database at hand, though this one is never asked anything.

use std::collections::{BTreeMap, BTreeSet};

use axum::body::{Body, to_bytes};
use axum::handler::Handler;
use axum::http::Request;
use axum::routing::any_service;
use pg::TestDatabase;
use serde_json::Value;
use wire::endpoints::declared;

use super::mounted::whole;

/// Returns the addresses that `fix` names in marks, each by its method and its path.
fn named(fix: &str) -> BTreeSet<String> {
    fix.split('`')
        .filter(|text| text.contains(" /"))
        .map(str::to_owned)
        .collect()
}

/// Whoever sends a path whose parts are no text is told every address of the context that holds it, and none of another's, so that an address that the table gains is named as soon as it is mounted.
///
/// Scenario: the router that `serve` serves, on an empty test database that it never asks, is sent, for each row of the table whose path has parts, its path with the byte `%FF` in the place of each; and the rows are told apart by the fix that they are answered with.
///
/// Expected behavior:
/// - each is refused 422, by one of six fixes: the board's, a pool's, that of why a card waits, that of how the organisation stands, a turn host's and that of the forge's deliveries;
/// - each fix names the address of each row that is answered with it, by its method and its path, and no other.
#[tokio::test]
async fn a_path_that_is_no_text_is_told_each_address_of_its_context_and_no_other() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let router = whole().with_state(test.database().clone());
    let mut answered: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for row in declared().filter(|row| row.address.path.contains('{')) {
        let address = row.address.to_string();
        let (method, path) = address.split_once(' ').unwrap();
        let parts = path.split('/');
        let spoilt = parts.map(|part| if part.starts_with('{') { "%FF" } else { part });
        let path = spoilt.collect::<Vec<_>>().join("/");
        let request = Request::builder().method(method).uri(path);
        let request = request.body(Body::empty()).unwrap();
        let answer = any_service(router.clone()).call(request, ()).await;
        assert_eq!(answer.status(), 422, "{address}");
        let body = to_bytes(answer.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&body).unwrap();
        let fix = body["fix"].as_str().unwrap().to_owned();
        answered.entry(fix).or_default().insert(address);
    }
    test.remove().await.unwrap();

    assert_eq!(answered.len(), 6, "{answered:#?}");
    for (fix, addresses) in answered {
        assert_eq!(named(&fix), addresses);
    }
}
