// SPDX-License-Identifier: Apache-2.0
//! The endpoints that the board's router mounts, against the table that declares each: `wire::endpoints`. No program runs and no database is asked: the router is made over the stores that the program hands it, which nothing here makes. The whole router that `serve` serves, the board's within it, is held by the program's own test in `src/serve/tests/mounted.rs`.

use std::collections::BTreeSet;

use axum::Router;
use wire::endpoints::CALLER_AT;

use crate::mounts::{addresses, mounted, unasked};

/// Returns the board's router, whose stores panic where they are asked for, since nothing here sends a request.
fn router() -> Router {
    board_api::endpoints(unasked, None)
}

/// The print of a router names each address that it mounts.
///
/// Scenario: the board's router is made, and what axum prints of it is read.
///
/// Expected behavior:
/// - it holds the addresses that this test lists, each by its method and its path, and no other.
#[test]
fn a_routers_print_names_each_endpoint_that_it_mounts() {
    assert_eq!(
        mounted(&router()),
        BTreeSet::from(
            [
                "get /v1/orgs/{org}/asks",
                "get /v1/orgs/{org}/boards",
                "get /v1/orgs/{org}/boards/{board}",
                "get /v1/orgs/{org}/cards",
                "get /v1/orgs/{org}/cards/{card}",
                "get /v1/orgs/{org}/feed",
                "get /v1/orgs/{org}/policy",
                "get /v1/orgs/{org}/repositories",
                "get /v1/orgs/{org}/repositories/{repository}",
                "get /v1/orgs/{org}/settings",
                "get /v1/orgs/{org}/tags",
                "get /v1/orgs/{org}/tags/{tag}",
                "post /v1/orgs/{org}/cards",
                "post /v1/orgs/{org}/cards/{card}/{command}",
            ]
            .map(str::to_owned)
        )
    );
}

/// The board's router mounts what the table declares of it and nothing else, so that no path of the board's is answered that no row declares, and no row but a pool's, a turn host's, that of why a card waits, that of how an organisation stands, the one that tells a caller who they are, those of the tokens or the one of the forge's deliveries declares one that the board does not answer.
///
/// Scenario: what the board's router mounts is read beside the address of each row of the table, but those of the collections `pools`, `turns` and `state` and the one that says why a card waits, which are flow's, the caller's and those of the tokens, which are access's, and that of `deliveries`, which is landing's.
///
/// Expected behavior:
/// - each of those addresses is mounted, by its method and its path, and each that is mounted is the address of a row.
#[test]
fn the_router_mounts_each_address_of_the_table_and_no_other() {
    let own: BTreeSet<String> = addresses()
        .into_iter()
        .filter(|address| {
            let others = [
                "/pools/",
                "/turns/",
                "/{card}/why",
                "/{org}/state",
                CALLER_AT.path,
                "/tokens",
                "/deliveries/",
            ];
            !others.iter().any(|part| address.contains(part))
        })
        .collect();

    assert_eq!(mounted(&router()), own);
}
