// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask land` for what it cannot judge: a list given short, a verdict never given, a merge refused, a checkout that is not `main` as GitHub has it, and a `main` with no list of what judges a change.

use serde_json::json;

use super::{Pull, landed, repository};

/// The merge carries each trailer once, in our casing; a list that GitHub gives short, and a verdict that it does not give, judge nothing; and a merge that GitHub refuses is told apart from a `gh` that is signed out.
///
/// Scenario: the commits say `Co-authored-by:` as GitHub writes it, and one trailer twice; then GitHub gives fewer files than the pull request changes, 100 of 101 threads, a page of runs short, a verdict that stays `unknown`; then it refuses the merge, and then `gh` is signed out.
///
/// Expected behavior:
/// - the message holds `Co-Authored-By:` once and `Test-Change:` once;
/// - each short list, and the verdict never given, exits 2 and names what was short;
/// - GitHub's refusal exits 2 with its own words, and the signed-out `gh` with how to sign in.
#[test]
fn what_cannot_be_judged_is_not_merged() {
    let tree = repository("land-whole");
    let commits = [
        json!({ "commit": { "message": "a\n\nTest-Change: a reason\nCo-authored-by: A <a@b>" } }),
        json!({ "commit": { "message": "b\n\ntest-change: a reason\nCo-Authored-By: A <a@b>" } }),
    ];
    let commits = format!("{}\n{}", commits[0], commits[1]);
    let two = Pull::landing()
        .set("commits", json!(2))
        .with("commits", &commits);
    let (exit, said) = landed(&tree, &two, "");
    assert_eq!(exit, Some(0), "{said}");
    let merged = tree.read("target/gh/merged");
    let message = "body=Test-Change: a reason\nCo-Authored-By: A <a@b>\n";
    assert!(merged.contains(message), "{merged}");
    for trailer in ["Test-Change:", "Co-Authored-By:"] {
        assert_eq!(merged.matches(trailer).count(), 1, "{trailer}: {merged}");
    }
    let page = json!({ "total_count": 101, "check_runs": [] }).to_string();
    for (pull, word) in [
        (
            Pull::landing().set("changed_files", json!(2)),
            "1 of the 2 items of the files",
        ),
        (
            Pull::landing().set("commits", json!(2)),
            "1 of the 2 items of its commits",
        ),
        (Pull::landing().with("compare", "{}"), "no `behind_by`"),
        (
            Pull::landing().with("threads", "101 100 0"),
            "100 of the 101 items of the review threads",
        ),
        (
            Pull::landing().with("runs", &page),
            "0 of the 101 items of the runs",
        ),
        (
            Pull::landing().set("mergeable_state", json!("unknown")),
            "did not say whether #7 merges",
        ),
    ] {
        let (exit, said) = landed(&tree, &pull, " --check");
        assert!(exit == Some(2) && said.contains(word), "{word}: {said}");
    }
    let refuse = |words: &str| {
        tree.write("target/gh/refuse", words);
        let said = tree.xtask("land 7");
        (said.exit, said.err)
    };
    landed(&tree, &Pull::landing(), " --check");
    let (exit, said) = refuse("GraphQL: Head sha didn't match expected head (mergePullRequest)\n");
    assert!(
        exit == Some(2) && said.contains("GitHub refused") && said.contains("expected head"),
        "{said}"
    );
    let (exit, said) =
        refuse("gh: Head branch was modified. Review and try the merge again. (HTTP 409)\n");
    assert!(
        exit == Some(2)
            && said.contains("GitHub refused")
            && said.contains("Head branch was modified"),
        "{said}"
    );
    let (exit, said) = refuse("GraphQL: Bad credentials\n");
    assert!(
        exit == Some(2) && said.contains("not signed in") && !said.contains("GitHub refused"),
        "{said}"
    );
    let (exit, said) = refuse("To get started with GitHub CLI, please run:  gh auth login\n");
    assert!(
        exit == Some(2) && said.contains("gh auth login") && !said.contains("GitHub refused"),
        "{said}"
    );
}

/// `land` judges from `main` as GitHub has it, and clean, and from nowhere else.
///
/// Scenario: a pull request that would land is judged from `main` with a change in the checkout, from a `main` that is not where GitHub has it, detached at `main`'s commit, and from a branch.
///
/// Expected behavior:
/// - each exits 1, with the one refusal that `land` runs from `main`; detached at `main`'s commit, it judges.
#[test]
fn land_judges_from_main_alone() {
    let tree = repository("land-checkout");
    tree.write("tools/xtask/door.toml", "held = []\n");
    let (exit, said) = landed(&tree, &Pull::landing(), " --check");
    assert_eq!(exit, Some(1));
    assert!(
        said.contains("with changes") && said.contains("on the branch `main`, pulled"),
        "{said}"
    );
    tree.run("git checkout --quiet -- tools");
    let main = tree.read("target/gh/main");
    tree.write(
        "target/gh/main",
        &json!({ "sha": "2".repeat(40) }).to_string(),
    );
    let (exit, said) = landed(&tree, &Pull::landing(), " --check");
    assert!(
        exit == Some(1) && said.contains("git switch --detach FETCH_HEAD"),
        "{said}"
    );
    tree.write("target/gh/main", &main);
    // Detached at `main`'s commit, as a second worktree stands, it judges.
    tree.run("git switch --quiet --detach HEAD");
    assert_eq!(landed(&tree, &Pull::landing(), " --check").0, Some(0));
    tree.run("git switch --quiet --create work");
    let (exit, said) = landed(&tree, &Pull::landing(), " --check");
    assert_eq!(exit, Some(1));
    assert!(said.contains("is on `work`"), "{said}");
}

/// `land` lands nothing where `main` holds no list of what judges a change, and says to mend it there.
///
/// Scenario: a pull request that would land is judged from a `main`, as GitHub has it, whose last commit takes the list away.
///
/// Expected behavior:
/// - it exits 2, and says in one line that the list is not there, and to mend it on `main`.
#[test]
fn a_main_with_no_list_of_what_judges_is_to_be_mended() {
    let tree = repository("land-unlisted");
    tree.run("git rm --quiet tools/xtask/door.toml");
    let main = tree.commit("none");
    tree.write("target/gh/main", &json!({ "sha": main }).to_string());

    let said = landed(&tree, &Pull::landing(), " --check");

    let line = "tool `xtask` failed: `tools/xtask/door.toml`: No such file or directory (os error 2). — fix: Mend it on `main`.\n";
    assert_eq!(said, (Some(2), line.to_owned()));
}
