// SPDX-License-Identifier: Apache-2.0
//! What the whole router that `serve` serves mounts at the address of `--listen`, which no caller could show, since a request finds only the path that it asks for. No program runs and no database is asked. And what each context's endpoints say of their own addresses, held to the same table.

use std::collections::{BTreeMap, BTreeSet};

use ::pages::FILES;
use access_api::{BACK, LOGIN, LOGOUT, PAGE};
use access_infrastructure::PostgresRoutes;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::handler::Handler;
use axum::http::Request;
use axum::routing::any_service;
use board_infrastructure::PostgresStore;
use landing_application::ReceivingParts;
use landing_infrastructure::deliveries::Secret;
use pg::{Database, TestDatabase};
use serde_json::Value;
use wire::access::OrganisationId;
use wire::endpoints::declared;

use super::mounts::{addresses, mounted, unasked};
use crate::serve::signing::{Keys, Signer};
use crate::serve::{HEALTH, READY, SigningIn, router, sign_in};

/// The app's own table of its addresses, whose rows each open with a pattern.
const TABLE: &str = include_str!("../../../../../../ui/app/src/shell/addresses.ts");

/// What takes the deliveries of the forge's app in, of which no router here is given any.
type Deliveries = ReceivingParts<Secret, PostgresRoutes, fn(&OrganisationId) -> PostgresStore>;

/// Returns the router that `serve` serves where its line names no secret of the forge's app and no issuer, whose stores and calls panic where they are asked for, since nothing here sends a request.
fn whole() -> Router<Database> {
    router(
        unasked,
        |_| panic!("a router is made without its calls"),
        Keys::drawn(Signer::Front).ok().unwrap(),
        |_| panic!("a router is made without what its turn hosts ask"),
        |_| panic!("a router is made without what the readers of its cards ask"),
        None::<Deliveries>,
        (
            sign_in::addresses(SigningIn::Nobody, |_| {
                panic!("a router is made without its browsers")
            }),
            None,
        ),
    )
}

/// Returns the addresses at which a person signs in from a browser, which are no endpoint of the table, since no client calls them.
fn signing_in() -> BTreeSet<String> {
    let at = [
        ("get", LOGIN),
        ("post", LOGIN),
        ("get", BACK),
        ("post", LOGOUT),
    ];
    at.map(|(method, path)| format!("{method} {path}")).into()
}

/// Returns the address of each row of `table`, a table of the app's addresses, as the router reads a pattern: `/plans/{plan}` for the app's `/plans/:plan`.
fn app(table: &str) -> BTreeSet<String> {
    table
        .lines()
        .filter_map(|line| line.trim().strip_prefix("[\"")?.split('"').next())
        .map(|pattern| {
            let words = pattern.split('/').map(|word| {
                word.strip_prefix(':')
                    .map_or_else(|| word.to_owned(), |name| format!("{{{name}}}"))
            });
            words.collect::<Vec<_>>().join("/")
        })
        .collect()
}

/// Returns what the program owes to mount: the address of each row of the table of the endpoints, those of signing in, its two paths of health, and its pages, which are the address of each row of `table` and the path of each embedded file but the index.
fn owed(table: &str) -> BTreeSet<String> {
    let files = FILES
        .iter()
        .filter(|file| file.path != "index.html")
        .map(|file| format!("/{}", file.path));
    let mut owed = addresses();
    owed.extend(signing_in());
    owed.extend([HEALTH, READY].map(|path| format!("get {path}")));
    owed.extend(
        app(table)
            .into_iter()
            .chain(files)
            .map(|path| format!("get {path}")),
    );
    owed
}

/// The program mounts, at the address of `--listen`, the addresses that the table of the endpoints declares, the four of signing in from a browser, its two paths of health, its pages, and nothing else, so that nothing is answered that no row declares and no test names, wherever it was mounted. Its pages stand at the addresses of the app's own table, to which this holds the program's list of them, and at the paths of its files.
///
/// Scenario: what the router that `serve` serves mounts is read beside the address of each row of the table, the four of signing in, the two paths of its health, the address of each row of the app's table in `ui/app/src/shell/addresses.ts`, and the path of each embedded file but the index.
///
/// Expected behavior:
/// - each address of the table and each of signing in is mounted, by its method and its path, and each path of health and each page by `get`;
/// - nothing else is, under any method or under all of them;
/// - what is mounted under `/v1` is the table's and those of signing in alone.
#[test]
fn the_program_mounts_the_table_its_health_and_its_pages_and_no_other() {
    let mounted = mounted(&whole());

    assert_eq!(mounted, owed(TABLE));
    let under: BTreeSet<String> = mounted
        .into_iter()
        .filter(|address| address.contains(" /v1"))
        .collect();
    let ours = addresses().union(&signing_in()).cloned().collect();
    assert_eq!(under, ours);
}

/// The page that a browser is sent to whose person was not signed in is a page of the app, by the app's own table of its addresses.
///
/// Scenario: the path of that page is looked for among the addresses of the app's table.
///
/// Expected behavior:
/// - it is one of them.
#[test]
fn whoever_is_not_signed_in_is_sent_to_a_page_of_the_app() {
    assert!(app(TABLE).contains(PAGE), "{PAGE}");
}

/// An address that the app's table gains, and the program's list does not, is found.
///
/// Scenario: a row is planted in the app's table, of a page at an address that holds a word; what the program then owes is read beside what it mounts.
///
/// Expected behavior:
/// - it owes one address more than it mounts, by `get`, its word read as the router reads one.
#[test]
fn an_address_that_the_apps_table_gains_is_found() {
    let row = "  [\"/settings\", settings],\n";
    let planted = TABLE.replace(row, &format!("{row}  [\"/planted/:word\", settings],\n"));

    let owed = owed(&planted);
    let mounted = mounted(&whole());
    let gained: Vec<&String> = owed.difference(&mounted).collect();

    assert_eq!(gained, ["get /planted/{word}"]);
}

/// A path that is mounted under every method at once is seen, and is the address of no row.
///
/// Scenario: a path is added to the router that `serve` serves by `axum::routing::any`, and what the router mounts then is read.
///
/// Expected behavior:
/// - it mounts one path more, read as `any` and the path.
#[test]
fn a_path_mounted_under_every_method_is_seen() {
    let planted = whole().route("/planted", axum::routing::any(|| async {}));

    let mut owed = mounted(&whole());
    owed.insert("any /planted".to_owned());

    assert_eq!(mounted(&planted), owed);
}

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
/// - each is refused 422, by one of five fixes: the board's, a pool's, that of why a card waits, a turn host's and that of the forge's deliveries;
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

    assert_eq!(answered.len(), 5, "{answered:#?}");
    for (fix, addresses) in answered {
        assert_eq!(named(&fix), addresses);
    }
}
