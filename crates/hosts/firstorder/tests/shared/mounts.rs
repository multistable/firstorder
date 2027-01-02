// SPDX-License-Identifier: Apache-2.0
//! What a router mounts, and what the table of the endpoints declares, each as `<method> <path>`, as the built program's tests and the program's own hold the one to the other: written once here and reached by both.

use std::collections::BTreeSet;

use axum::Router;
use wire::access::OrganisationId;
use wire::endpoints::{Method, declared};

/// Each method that a router of axum may hold a handler of, as its print names the field of each.
const METHODS: [&str; 9] = [
    "get", "head", "delete", "options", "patch", "post", "put", "trace", "connect",
];

/// Returns the stores of no organisation, for a router that is sent no request: it panics where it is called.
pub(crate) fn unasked(
    _: &OrganisationId,
) -> board_api::Stores<board_infrastructure::PostgresStore, access_infrastructure::PostgresStore> {
    panic!("a router is made without its stores")
}

/// Returns the address of each row of the table of the endpoints.
pub(crate) fn addresses() -> BTreeSet<String> {
    declared()
        .map(|endpoint| {
            let method = match endpoint.address.method {
                Method::Get => "get",
                Method::Post => "post",
                Method::Put => "put",
                Method::Delete => "delete",
            };
            format!("{method} {}", endpoint.address.path)
        })
        .collect()
}

/// Returns each method and path that `router` holds a handler of, and `any <path>` for a path that it holds under no method of its own, as `axum::routing::any` mounts one, read from what axum prints of a router: its handlers by the number of their path, then the path of each number, and last its fallbacks, which are no endpoint. Axum answers no list of them, and promises no form of its print, so another form reads as other paths. A path that is held under one method and answers the others by a handler of its own reads by the one method alone: the print does not tell it from a path of the board's, which answers the others with a refusal.
pub(crate) fn mounted<S>(router: &Router<S>) -> BTreeSet<String> {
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
            let mut held: Vec<&str> = handlers
                .iter()
                .filter(|(other, _)| other == number)
                .flat_map(|(_, handlers)| {
                    METHODS
                        .into_iter()
                        .filter(move |method| holds(handlers, method))
                })
                .collect();
            if held.is_empty() {
                held.push("any");
            }
            held.into_iter()
                .map(move |method| format!("{method} {path}"))
        })
        .collect()
}

/// Returns whether `handlers`, what axum prints of a path's handlers, holds one of `method`.
fn holds(handlers: &str, method: &str) -> bool {
    handlers
        .split_once(&format!(" {method}: "))
        .is_some_and(|(_, handler)| !handler.starts_with("None"))
}
