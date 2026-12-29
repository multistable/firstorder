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

/// A folder of which the machine cannot say what it is is a failure, and is never taken for a crate without descriptions or without migrations.
///
/// Scenario: the check runs over a crate that keeps descriptions and has migrations, while the folder of its migrations is a link to itself; and then while the folder of its descriptions is one.
///
/// Expected behavior:
/// - each run exits 2, with no finding, and says that the folder cannot be read, by its path from the root, and to see that it can be.
#[test]
fn a_folder_that_cannot_be_looked_at_is_never_taken_for_none() {
    let tree = stored("queries-unseen");
    let address = server();
    let with = [
        ("FIRSTORDER_TEST_POSTGRES_URL", address.as_str()),
        ("FIRSTORDER_TEST_POSTGRES_CONTAINER", "pg"),
    ];
    for name in ["migrations", ".sqlx"] {
        let folder = format!("crates/store/{name}");
        tree.run(&format!("rm -r {folder}"));
        tree.run(&format!("ln -s {name} {folder}"));

        let (exit, out, err) = queries(&tree, &with).whole();

        assert_eq!((exit, out.as_str()), (Some(2), ""), "{name}");
        let opening = format!("tool `xtask` failed: `{folder}` cannot be read: ");
        assert!(err.starts_with(&opening), "{err}");
        let fix = " — fix: See that it can be read.\n";
        assert!(err.ends_with(fix), "{err}");
    }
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

/// A list of the members that cannot be read is told apart from one that is not of its form, by each command that reads it, in one line that no command words again.
///
/// Scenario: `verify` for every member, for one and for the repository's checks alone, `ci plan` for a push, and `ci owed` for a change of nothing each run while nobody may open `members.toml`; and then while it holds a table that never closes.
///
/// Expected behavior:
/// - each run exits 2, with nothing on its output;
/// - each of the first says in one line that the file cannot be read, with the machine's words, and to see that it can be;
/// - each of the others says that the file is not of its form, and to correct it.
#[test]
fn members_that_cannot_be_read_are_told_apart_from_a_wrong_form() {
    let list = "members.toml";
    let tree = Tree::new("members-unread", "[member.one]\nholds = \"\"\n");
    tree.write("tools/xtask/door.toml", "held = []\n");
    tree.run("git init --quiet");
    let commit = tree.commit("all");
    let owed = format!("ci owed --between {commit} {commit}");
    let lines = [
        "verify",
        "verify --member one",
        "verify --repository",
        "ci plan --event push",
        &owed,
    ];

    let closed = lines.map(|line| tree.closed(list, || tree.xtask(line)).whole());
    tree.write(list, "[open\n");
    let wrong = lines.map(|line| tree.xtask(line).whole());

    assert_eq!(closed, lines.map(|_| unread(list)));
    for (line, (exit, out, err)) in lines.into_iter().zip(wrong) {
        assert_eq!((exit, out.as_str()), (Some(2), ""), "{line}");
        let opening = "tool `xtask` failed: `members.toml` is not of its form: ";
        assert!(err.starts_with(opening), "{line}: {err}");
        let fix = " — fix: Correct the file.\n";
        assert!(err.ends_with(fix), "{line}: {err}");
    }
}
