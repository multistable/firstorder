// SPDX-License-Identifier: Apache-2.0
//! What `verify` and the check of the queries say of a file or a folder that they cannot read.

use super::queries::{queries, server, stored};
use crate::tree::{Tree, unread};

/// A migration or a description that cannot be read, or the folder of either, is a failure that names it, and never one of the server or of the crate as a whole.
///
/// Scenario: the check runs over a crate that keeps descriptions and has migrations, while nobody may open one of its migrations, then their folder, then one of its descriptions, then their folder.
///
/// Expected behavior:
/// - each run exits 2, with no finding, and says in one line that the file, or the folder, cannot be read, by its path from the root.
#[test]
fn a_migration_or_a_description_that_cannot_be_read_is_named() {
    let tree = stored("queries-unread");
    let address = server();
    let with = [
        ("FIRSTORDER_TEST_POSTGRES_URL", address.as_str()),
        ("FIRSTORDER_TEST_POSTGRES_CONTAINER", "pg"),
    ];
    let paths = [
        "crates/store/migrations/2_card.sql",
        "crates/store/migrations",
        "crates/store/.sqlx/query-same.json",
        "crates/store/.sqlx",
    ];

    let said = paths.map(|path| tree.closed(path, || queries(&tree, &with)).whole());

    assert_eq!(said, paths.map(unread));
}

/// A list of known findings that cannot be read is told apart from one that is not of its form.
///
/// Scenario: `verify` runs one check, which finds nothing, while nobody may open `known.toml`, and then while it holds a table that never closes.
///
/// Expected behavior:
/// - each run exits 2, with no finding;
/// - the first says in a line of its own that the list cannot be read, and to see that it can be;
/// - the second says that the list is not of its form, and to correct it.
#[test]
fn known_findings_that_cannot_be_read_are_told_apart_from_a_wrong_form() {
    let check = "[member.one.check.none]\nrun = \"true\"\nreport = \"files\"\nfix = \"x\"\n";
    let tree = Tree::new(
        "known-unread",
        &format!("[member.one]\nholds = \"\"\n{check}"),
    );
    tree.write("known.toml", "");

    let closed = tree.closed("known.toml", || tree.xtask("verify"));
    tree.write("known.toml", "[open\n");
    let wrong = tree.xtask("verify");

    let (exit, out, line) = unread("known.toml");
    assert_eq!((closed.exit, &closed.out), (exit, &out));
    assert!(closed.err.contains(&line), "{}", closed.err);
    assert_eq!((wrong.exit, wrong.out.as_str()), (Some(2), ""));
    let opening = "tool `xtask` failed: `known.toml` is not of its form: ";
    let fix = " — fix: Correct the file, whose comments say its form.\n";
    assert!(
        wrong.err.contains(opening) && wrong.err.contains(fix),
        "{}",
        wrong.err
    );
}
