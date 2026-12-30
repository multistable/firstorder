// SPDX-License-Identifier: Apache-2.0
//! What the guides' checks and `gen` say of a file that they cannot read, and of one that they read and that is not of its form.

use super::{ROOT, guides};
use crate::tree::unread;

/// A file that cannot be read is told apart from one that is not of its form: only the second is said to need a correction, and one that is no text needs it too.
///
/// Scenario: over a repository whose guides keep every rule, the check runs for each file that it reads as TOML, the settings, the members, the map of the crates, the root manifest and the rules, while nobody may open the file; then while the file holds a table that never closes; and then while it holds a byte that is no UTF-8 text.
///
/// Expected behavior:
/// - each run exits 2, with no finding, and names the file;
/// - the first says that the file cannot be read, with the machine's words, and to see that it can be;
/// - the second says that the file is not of its form, and to correct it, the map as its comments say;
/// - the last says in one line that the file is no UTF-8 text, and to correct it.
#[test]
fn a_file_that_cannot_be_read_is_told_apart_from_one_of_a_wrong_form() {
    let tree = guides("guides-unread", &[]);
    for (file, form) in [
        ("tools/xtask/guides.toml", ""),
        ("members.toml", ""),
        ("crates/map.toml", ", whose comments say its form"),
        ("Cargo.toml", ""),
        ("tools/xtask/rules.toml", ""),
    ] {
        let held = tree.read(file);

        let closed = tree.closed(file, || tree.xtask("guides"));
        tree.write(file, "[open\n");
        let (exit, out, err) = tree.xtask("guides").whole();
        tree.garble(file);
        let garbled = tree.xtask("guides").whole();
        tree.write(file, &held);

        assert_eq!(closed.whole(), unread(file));
        assert_eq!((exit, out.as_str()), (Some(2), ""), "{file}");
        let opening = format!("tool `xtask` failed: `{file}` is not of its form: ");
        assert!(err.starts_with(&opening), "{err}");
        let fix = format!(" — fix: Correct the file{form}.\n");
        assert!(err.ends_with(&fix), "{err}");
        let line =
            format!("tool `xtask` failed: `{file}` is no UTF-8 text. — fix: Correct the file.\n");
        assert_eq!(garbled, (Some(2), String::new(), line));
    }
}

/// A map that does not parse stops two checks, that of the map and that of the guides, and is one failed tool with one fix to `verify`.
///
/// Scenario: the repository's two checks are `map` and `guides`, its guides keep every rule, and its map is a table that never closes.
///
/// Expected behavior:
/// - the run exits 2, with no finding, and counts one failed tool in its two commands;
/// - one line alone says that the map is not of its form, and its fix is to correct it as its comments say.
#[test]
fn a_map_that_stops_two_checks_is_one_failed_tool() {
    let check = |name: &str| {
        format!(
            "[repository.check.{name}]\nrun = \"xtask {name} --format json\"\nreport = \"own\"\nfix = \"Mend it.\"\n"
        )
    };
    let members = format!(
        "[member.docs]\nholds = \"The prose.\"\n{}{}",
        check("map"),
        check("guides")
    );
    let tree = guides(
        "guides-unread-map",
        &[("members.toml", &members), ("crates/map.toml", "[open\n")],
    );

    let (exit, out, err) = tree.xtask("verify").whole();

    assert_eq!((exit, out.as_str()), (Some(2), ""), "{err}");
    assert!(
        err.contains("verify: no finding and 1 failed tool in 2 commands"),
        "{err}"
    );
    let wrong: Vec<&str> = err
        .lines()
        .filter(|line| line.contains("`crates/map.toml` is not of its form"))
        .collect();
    let fix = " — fix: Correct the file, whose comments say its form.";
    assert!(matches!(wrong[..], [line] if line.ends_with(fix)), "{err}");
}

/// A file that a guide's check reads and cannot is a failure, and is never taken for one that is empty or not there.
///
/// Scenario: the hub of `docs` owns a code name, which a source of `docs/` holds, and the workspace holds one crate, whose own line the check reads from its source. The check runs with nothing closed, and then while nobody may open the hub, then the source of `docs/`, then the crate's.
///
/// Expected behavior:
/// - the first finds nothing;
/// - each of the others exits 2, with no finding, and says in one line that the file cannot be read.
#[test]
fn a_guide_or_a_source_that_cannot_be_read_is_a_failure() {
    let hub = "The prose.\n\n## Language\n\nOwns:\n\n- **far**: `Far_Name`.\n";
    let docs = "- [`docs/`]";
    let root = ROOT.replace(
        docs,
        &format!("- [`crates/one/`](crates/one/): one crate.\n{docs}"),
    );
    let files = ["docs/AGENTS.md", "docs/far.rs", "crates/one/src/lib.rs"];
    let tree = guides(
        "guides-unread-source",
        &[
            (files[0], hub),
            (files[1], "fn Far_Name() {}\n"),
            (files[2], "//! One crate.\n"),
            ("AGENTS.md", &root),
            ("Cargo.toml", "[workspace]\nmembers = [\"crates/one\"]\n"),
        ],
    );

    let open = tree.xtask("guides").whole();
    let closed = files.map(|file| tree.closed(file, || tree.xtask("guides")).whole());

    assert_eq!(open, (Some(0), String::new(), String::new()));
    assert_eq!(closed, files.map(unread));
}

/// An index of the design rules that cannot be read is a failure of the check, and is never told of a guide that names a design rule.
///
/// Scenario: the hub of `docs` names a design rule that the index lists, and the check runs while nobody may open the index.
///
/// Expected behavior:
/// - it exits 2, with no finding, and says in one line that the index cannot be read, and to see that it can be.
#[test]
fn an_index_of_the_design_rules_that_cannot_be_read_is_a_failure() {
    let index = "ui/design-system/design-rules.md";
    let tree = guides(
        "guides-unread-index",
        &[
            ("docs/AGENTS.md", "The prose, as DS-RANGE-001 says.\n"),
            (index, include_str!("../design-rules.md")),
        ],
    );

    let said = tree.closed(index, || tree.xtask("guides"));

    assert_eq!(said.whole(), unread(index));
}

/// What git lists and is not there is passed over, and what the machine cannot look at is a failure.
///
/// Scenario: git holds four files of `docs/`: one is deleted, one stood in a folder that is now a file, one is a link to nothing, and the check runs; then the last is a link to itself, and it runs again.
///
/// Expected behavior:
/// - the first run finds nothing;
/// - the second exits 2, with no finding, and says that the link cannot be read, and to see that it can be.
#[test]
fn a_listed_name_that_is_not_there_is_passed_over() {
    let tree = guides(
        "guides-gone",
        &[
            ("docs/gone.txt", ""),
            ("docs/folder/a.txt", ""),
            ("docs/link.txt", ""),
        ],
    );
    tree.run("rm -r docs/gone.txt docs/folder");
    tree.write("docs/folder", "");
    tree.run("ln -sf nothing.txt docs/link.txt");

    let gone = tree.xtask("guides").whole();
    tree.run("ln -sf link.txt docs/link.txt");
    let (exit, out, err) = tree.xtask("guides").whole();

    assert_eq!(gone, (Some(0), String::new(), String::new()));
    assert_eq!((exit, out.as_str()), (Some(2), ""));
    let opening = "tool `xtask` failed: `docs/link.txt` cannot be read: ";
    assert!(err.starts_with(opening), "{err}");
    let fix = " — fix: See that it can be read.\n";
    assert!(err.ends_with(fix), "{err}");
}

/// A rule file of a judged rule that cannot be read is told apart from one that cannot be written.
///
/// Scenario: in a repository whose guides keep every rule, where a `cargo` that does nothing stands for the program that writes the schemas, `gen` runs; then nobody may open one rule file, and then their folder, and `gen --check` runs; then the rule file is gone and nobody may write into the folder, and `gen` runs.
///
/// Expected behavior:
/// - the first two say in one line that the file, and the folder, cannot be read, and to see that it can be;
/// - the last says in one line that the file cannot be written, and to let the checkout's owner write it.
#[test]
fn a_rule_file_that_cannot_be_read_is_told_apart_from_one_that_cannot_be_written() {
    let tree = guides("guides-unread-judged", &[]);
    tree.run("ln -s /usr/bin/true cargo");
    let folder = ".perch/rules/";
    let written = tree.xtask("gen");
    let file = tree.untracked(folder).remove(0);

    let closed =
        [file.as_str(), folder].map(|path| tree.closed(path, || tree.xtask("gen --check")).whole());
    tree.run(&format!("rm {file}"));
    tree.run(&format!("chmod 500 {folder}"));
    let unwritten = tree.xtask("gen").whole();
    tree.run(&format!("chmod 700 {folder}"));

    assert_eq!(written.exit, Some(0), "{}", written.err);
    assert_eq!(closed, [unread(&file), unread(folder)]);
    let line = format!(
        "tool `xtask` failed: `{file}` cannot be written: Permission denied (os error 13). — fix: Let the checkout's owner write it.\n"
    );
    assert_eq!(unwritten, (Some(2), String::new(), line));
}
