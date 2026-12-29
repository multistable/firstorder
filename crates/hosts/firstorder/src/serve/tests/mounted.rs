// SPDX-License-Identifier: Apache-2.0
//! What the whole router that `serve` serves mounts, which no caller could show, since a request finds only the path that it asks for. No program runs and no database is asked.

use axum::Router;
use pg::Database;

use super::mounts::{addresses, mounted, unasked};
use crate::serve::{HEALTH, READY, router};

/// Returns the router that `serve` serves, whose stores and calls panic where they are asked for, since nothing here sends a request.
fn whole() -> Router<Database> {
    router(unasked, |_| panic!("a router is made without its calls"))
}

/// The program mounts the addresses that the table of the endpoints declares, its two paths of health, and nothing else, so that nothing is answered that no row declares, wherever it was mounted.
///
/// Scenario: what the router that `serve` serves mounts is read beside the address of each row of the table and the two paths of its health.
///
/// Expected behavior:
/// - each address of the table is mounted, by its method and its path, and each path of health by `get`;
/// - nothing else is, under any method or under all of them.
#[test]
fn the_program_mounts_the_addresses_of_the_table_and_its_health_and_no_other() {
    let mut owed = addresses();
    owed.extend([HEALTH, READY].map(|path| format!("get {path}")));

    assert_eq!(mounted(&whole()), owed);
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
