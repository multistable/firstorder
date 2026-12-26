// SPDX-License-Identifier: Apache-2.0
//! The endpoints that the board's router mounts, against the table that declares each: `wire::endpoints`. No program runs and no database is asked: the router is made over the stores that the program hands it, which nothing here makes.

use std::collections::BTreeSet;

use axum::Router;
use wire::access::OrganisationId;
use wire::endpoints::{Method, declared};

/// Each method that a router of axum may hold a handler of, as its print names the field of each.
const METHODS: [&str; 9] = [
    "get", "head", "delete", "options", "patch", "post", "put", "trace", "connect",
];

/// Returns the board's router, whose stores panic where they are asked for, since nothing here sends a request.
fn router() -> Router {
    board_api::endpoints(
        |_: &OrganisationId| -> board_api::Stores<
            board_infrastructure::PostgresStore,
            access_infrastructure::PostgresStore,
        > { panic!("a router is made without its stores") },
    )
}

/// Returns each method and path that `router` holds a handler of, as `<method> <path>`, read from what axum prints of a router: its handlers by the number of their path, then the path of each number, and last its fallbacks, which are no endpoint. Axum answers no list of them, and promises no form of its print, so another form reads as fewer.
fn mounted(router: &Router) -> BTreeSet<String> {
    let print = format!("{router:?}");
    let own = print.split(", fallback_router: ").next().unwrap();
    let (handlers, paths) = own.split_once(", node: Node { paths: {").unwrap();
    let numbered = |part: &str| -> Vec<(String, String)> {
        part.split("RouteId(")
            .skip(1)
            .filter_map(|piece| piece.split_once("): "))
            .map(|(number, rest)| (number.to_owned(), rest.to_owned()))
            .collect()
    };
    let handlers = numbered(handlers);
    numbered(paths)
        .iter()
        .filter_map(|(number, rest)| Some((number, rest.split('"').nth(1)?)))
        .flat_map(|(number, path)| {
            let held = handlers
                .iter()
                .filter(move |(other, _)| other == number)
                .flat_map(|(_, handlers)| {
                    METHODS
                        .into_iter()
                        .filter(move |method| holds(handlers, method))
                });
            held.map(move |method| format!("{method} {path}"))
        })
        .collect()
}

/// Returns whether `handlers`, what axum prints of a path's handlers, holds one of `method`.
fn holds(handlers: &str, method: &str) -> bool {
    handlers
        .split_once(&format!(" {method}: "))
        .is_some_and(|(_, handler)| !handler.starts_with("None"))
}

/// The print of a router names each endpoint that it mounts.
///
/// Scenario: the board's router is made, and what axum prints of it is read.
///
/// Expected behavior:
/// - it holds the three endpoints that the board's page names, each by its method and its path, and no other.
#[test]
fn a_routers_print_names_each_endpoint_that_it_mounts() {
    assert_eq!(
        mounted(&router()),
        BTreeSet::from(
            [
                "get /v1/orgs/{org}/cards/{card}",
                "post /v1/orgs/{org}/cards",
                "post /v1/orgs/{org}/cards/{card}/{command}",
            ]
            .map(str::to_owned)
        )
    );
}

/// The router mounts what the table declares and nothing else, so that no endpoint is answered that no row declares, and no row declares one that nothing answers.
///
/// Scenario: what the board's router mounts is read beside the address of each row of the table.
///
/// Expected behavior:
/// - each address of the table is mounted, by its method and its path, and each that is mounted is the address of a row.
#[test]
fn the_router_mounts_each_address_of_the_table_and_no_other() {
    let declared: BTreeSet<String> = declared()
        .map(|endpoint| {
            let method = match endpoint.address.method {
                Method::Get => "get",
                Method::Post => "post",
            };
            format!("{method} {}", endpoint.address.path)
        })
        .collect();

    assert_eq!(mounted(&router()), declared);
}
