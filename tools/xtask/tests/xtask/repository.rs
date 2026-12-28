// SPDX-License-Identifier: Apache-2.0
//! The repository's checks: a run of them alone is no whole run, a member's never runs them, and a whole run runs them once. That a change to `docs/` alone is judged by them is the planted run's (`planted.rs`).

use crate::tree::Tree;

/// A member whose check names `crates/a.rs`, and a repository's check that names `docs/a.md`: each prints the files that it lists, through `found`, which ends with a failure as a check that finds does.
const MEMBERS: &str = r#"
[member.crates]
holds = "The code."
[member.crates.check.a]
run = "found crates/found"
report = "files"
fix = "a"
[member.docs]
holds = "The prose."
[repository.check.b]
run = "found docs/found"
report = "files"
fix = "b"
"#;

/// Returns the rule and place of each finding that `verify` with `words` prints, and its exit.
fn verified(tree: &Tree, words: &str) -> (Option<i32>, Vec<String>, String) {
    let said = tree.xtask(&format!("verify{words}"));
    let found = said
        .out
        .lines()
        .map(|line| line.split(": ").next().unwrap_or_default().to_owned())
        .collect();
    (said.exit, found, said.err)
}

/// A whole run runs the repository's checks once, `--repository` runs them alone, and `--member` never does.
///
/// Scenario: a member's check and a repository's check each name one file; `verify` runs whole, then with `--repository`, then with `--member crates`, then with both.
///
/// Expected behavior:
/// - the whole run names each file once;
/// - `--repository` names the repository's file alone, and says that it ran the checks of `repository`;
/// - `--member crates` names the member's file alone;
/// - both at once is refused.
#[test]
fn the_repository_checks_run_once() {
    let tree = Tree::new("repository-once", MEMBERS);
    tree.run("git init --quiet");
    tree.write("found", "#!/bin/sh\ncat \"$1\"\nexit 1\n");
    tree.run("chmod +x found");
    for (path, text) in [
        ("crates/a.rs", ""),
        ("crates/found", "crates/a.rs\n"),
        ("docs/a.md", ""),
        ("docs/found", "docs/a.md\n"),
    ] {
        tree.write(path, text);
    }
    tree.run("git add --all");
    let (exit, found, _) = verified(&tree, "");
    assert_eq!(
        (exit, found),
        (
            Some(1),
            vec!["[a] crates/a.rs:1".to_owned(), "[b] docs/a.md:1".to_owned()]
        )
    );
    let (exit, found, err) = verified(&tree, " --repository");
    assert_eq!((exit, found), (Some(1), vec!["[b] docs/a.md:1".to_owned()]));
    assert!(err.contains("the checks of repository,"), "{err}");
    let (exit, found, _) = verified(&tree, " --member crates");
    assert_eq!(
        (exit, found),
        (Some(1), vec!["[a] crates/a.rs:1".to_owned()])
    );
    assert_eq!(
        tree.xtask("verify --member crates --repository").exit,
        Some(2)
    );
}

/// A run of the repository's checks alone does not say which entry of the list of known findings covers less than it says; a whole run does.
///
/// Scenario: the list names one finding of the repository's check in a file that no check names now, in a commit that says why; `verify` runs whole, then with `--repository`.
///
/// Expected behavior:
/// - the whole run says that the entry covers less than it says (`KNOWN-001`);
/// - `--repository` says nothing of it.
#[test]
fn a_run_of_the_repository_alone_says_of_no_known_finding_that_it_covers_less() {
    let tree = Tree::new("repository-known", MEMBERS);
    tree.run("git init --quiet");
    tree.write("found", "#!/bin/sh\ncat \"$1\"\nexit 1\n");
    tree.run("chmod +x found");
    for (path, text) in [
        ("crates/a.rs", ""),
        ("crates/found", "crates/a.rs\n"),
        ("docs/a.md", ""),
        ("docs/found", "docs/a.md\n"),
        (
            "known.toml",
            "[[known]]\nrule = \"b\"\npath = \"docs/gone.md\"\ncount = 1\nreason = \"old\"\n",
        ),
    ] {
        tree.write(path, text);
    }
    tree.run("git add --all");
    tree.run("git -c user.name=a -c user.email=a@b commit --quiet --message base");
    tree.run("git update-ref refs/remotes/origin/main HEAD");
    let (_, found, _) = verified(&tree, "");
    assert!(
        found.contains(&"[KNOWN-001] known.toml:1".to_owned()),
        "{found:?}"
    );
    let (exit, found, _) = verified(&tree, " --repository");
    assert_eq!((exit, found), (Some(1), vec!["[b] docs/a.md:1".to_owned()]));
}
