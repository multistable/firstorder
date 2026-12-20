// SPDX-License-Identifier: Apache-2.0
//! The tests of git's own merge, by which `land` judges a record of an earlier commit and `resolution` prints a merge's resolution: no setting of the user's or of a calling process merges in its place. Each test brings its own settings, so that neither the machine that runs it nor CI's lack of them decides it.

use super::landed_with;
use super::merged::{Commits, ORIGIN, at, commit, origin, pull_main, upstream};
use crate::tree::Tree;

/// The home of the planted user, beside the checkout.
const HOME: &str = "target/home";

/// What a planted user and its calling process say.
struct Planted<'a> {
    /// What the case stands for.
    why: &'a str,
    /// The user's settings of git.
    settings: &'a str,
    /// The user's attributes, at the place where git looks for them when no setting names one.
    attributes: &'a str,
    /// The variables that the calling process gives.
    variables: Vec<(&'a str, String)>,
}

/// Writes the files of `planted` into the planted home, and returns every variable of the run: that home, and the calling process's own.
fn plant(tree: &Tree, root: &str, planted: &Planted) -> Vec<(String, String)> {
    tree.write(&format!("{HOME}/.gitconfig"), planted.settings);
    tree.write(
        &format!("{HOME}/.config/git/attributes"),
        planted.attributes,
    );
    let home = format!("{root}/{HOME}");
    let mut variables = vec![
        ("HOME".to_owned(), home.clone()),
        ("XDG_CONFIG_HOME".to_owned(), format!("{home}/.config")),
        ("GIT_CONFIG_GLOBAL".to_owned(), format!("{home}/.gitconfig")),
    ];
    let given = planted.variables.iter();
    variables.extend(given.map(|(name, value)| ((*name).to_owned(), value.clone())));
    variables
}

/// Returns the merge of `read` with `main` that the planted settings make, with no hand, as a commit of those two parents in `origin`.
fn merged_by(tree: &Tree, read: &str, with: &[(&str, &str)]) -> String {
    let line = format!("git -C {ORIGIN} merge-tree --write-tree --no-messages main {read}");
    let merged = tree.run_with(&line, with);
    assert_eq!(
        merged.exit,
        Some(0),
        "the planted settings merge: {:?} {} {}",
        merged.exit,
        merged.out,
        merged.err
    );
    let made = merged.out.trim();
    origin(
        tree,
        &format!("commit-tree {made} -p {read} -p main -m planted"),
    )
}

/// Returns the borrowed form of `variables`, as a run takes them.
fn taken(variables: &[(String, String)]) -> Vec<(&str, &str)> {
    let each = variables.iter();
    each.map(|(name, value)| (name.as_str(), value.as_str()))
        .collect()
}

/// The ways of the user and of the calling process to merge where git's own merge finds a conflict, each with the read commit of that conflict: `by_hand_read`, or `added`, a file added to a folder that `main` moved.
fn cases<'a>(commits: &'a Commits, added: &'a str, attrs: &str) -> Vec<(Planted<'a>, &'a str)> {
    let calling = vec![
        ("GIT_CONFIG_COUNT", "1".to_owned()),
        ("GIT_CONFIG_KEY_0", "merge.directoryRenames".to_owned()),
        ("GIT_CONFIG_VALUE_0", "true".to_owned()),
    ];
    let user = |why, settings, attributes| Planted {
        why,
        settings,
        attributes,
        variables: Vec::new(),
    };
    vec![
        (
            user(
                "a driver of the user's",
                "[merge \"kept\"]\n\tdriver = true\n",
                "* merge=kept\n",
            ),
            &commits.by_hand_read,
        ),
        (
            user("git's own union", "", "* merge=union\n"),
            &commits.by_hand_read,
        ),
        (
            Planted {
                why: "another tree's attributes",
                settings: "",
                attributes: "",
                variables: vec![("GIT_ATTR_SOURCE", attrs.to_owned())],
            },
            &commits.by_hand_read,
        ),
        (
            user(
                "a setting of the user's",
                "[merge]\n\tdirectoryRenames = true\n",
                "",
            ),
            added,
        ),
        (
            Planted {
                why: "a setting of the calling process",
                settings: "",
                attributes: "",
                variables: calling,
            },
            added,
        ),
    ]
}

/// Returns a repository as `upstream` gives it, whose `main` has since moved the folder `crates/x`, with the commit that adds a file to that folder before the move, and the commit that holds a `.gitattributes` that gives every file to git's own `union`; the checkout holds that one.
fn moved(name: &str) -> (Tree, Commits, String, String) {
    let (tree, commits) = upstream(name);
    commit(&tree, "crates/x/a.rs", "a\n", "x");
    origin(&tree, "switch --quiet --create adding");
    let added = commit(&tree, "crates/x/n.rs", "n\n", "added");
    origin(&tree, "switch --quiet main");
    origin(&tree, "mv crates/x crates/y");
    origin(&tree, "commit --quiet --message moved");
    origin(&tree, "switch --quiet --orphan attrs");
    let attrs = commit(&tree, ".gitattributes", "* merge=union\n", "attrs");
    origin(&tree, "switch --quiet main");
    pull_main(&tree);
    tree.run("git fetch --quiet origin attrs");
    (tree, commits, added, attrs)
}

/// A record of an earlier commit is judged by git's own merge, so a merge that only the user's or a calling process's settings make counts for nothing.
///
/// Scenario: two pairs of commits that git's own merge cannot join: a file that `main` and the read commit each add, and a file added to a folder that `main` moved. For each way to merge them anyway, a driver of the user's, git's own `union` in the user's attributes, another tree's attributes, a setting of the user's and one of the calling process, the head is the merge that it makes, with no hand, and a member's record names the read commit.
///
/// Expected behavior:
/// - each planted way merges the pair, with no conflict;
/// - `land`, run with the same settings, exits 1, with the head's 0 of the 1 records that it owes.
#[test]
fn the_merge_that_judges_a_record_is_gits_own() {
    let (tree, commits, added, attrs) = moved("land-own-merge");
    let root = tree.run("pwd").out.trim().to_owned();
    for (planted, read) in cases(&commits, &added, &attrs) {
        let variables = plant(&tree, &root, &planted);
        let with = taken(&variables);
        let head = merged_by(&tree, read, &with);
        let (exit, said) = landed_with(&tree, &at(&head, read), " --check", &with);
        let why = planted.why;
        assert!(
            exit == Some(1) && said.contains("0 of the 1 records"),
            "{why}: {said}"
        );
    }
}

/// The resolution of a merge is how it differs from git's own merge of its parents, which the user's settings do not change, and a merge that is git's own says so.
///
/// Scenario: the checkout fetches the merge whose conflict was resolved by hand, the read commit with `main` merged in once by git, and the merge that a driver of the user's made of a conflict; `resolution` is asked of each, the last with that driver planted.
///
/// Expected behavior:
/// - the merge resolved by hand exits 0, with git's conflict and how the hand settled it;
/// - the merge by git exits 0, with the one line that says that it is git's own;
/// - the merge by the driver exits 0, with git's conflict, as for the hand's.
#[test]
fn a_resolution_is_how_a_merge_differs_from_gits_own() {
    let (tree, commits, added, attrs) = moved("land-own-resolution");
    let root = tree.run("pwd").out.trim().to_owned();
    let (driver, read) = cases(&commits, &added, &attrs).remove(0);
    let variables = plant(&tree, &root, &driver);
    let with = taken(&variables);
    let kept = merged_by(&tree, read, &with);
    for commit in [&commits.by_hand, &commits.once, &kept] {
        tree.run(&format!("git fetch --quiet origin {commit}"));
    }
    let by_hand = tree.xtask(&format!("resolution {}", commits.by_hand));
    assert!(
        by_hand.exit == Some(0)
            && by_hand
                .out
                .contains("remerge CONFLICT (add/add): Merge conflict in crates/m.rs")
            && by_hand.out.contains("\n theirs\n-=======\n one\n"),
        "{:?} {} {}",
        by_hand.exit,
        by_hand.out,
        by_hand.err
    );
    let once = tree.xtask(&format!("resolution {}", commits.once));
    let own = format!(
        "resolution: `{}` is git's own merge of its parents, and its resolution is empty.\n",
        commits.once
    );
    assert_eq!((once.exit, once.out), (Some(0), own));
    let line = format!("{} resolution {kept}", env!("CARGO_BIN_EXE_xtask"));
    let by_driver = tree.run_with(&line, &with);
    assert!(
        by_driver.exit == Some(0)
            && by_driver
                .out
                .contains("remerge CONFLICT (add/add): Merge conflict in crates/m.rs"),
        "{:?} {} {}",
        by_driver.exit,
        by_driver.out,
        by_driver.err
    );
}

/// `resolution` refuses what names no merge of two parents, with what to pass.
///
/// Scenario: `resolution` is asked of the read commit, which the checkout holds; of an id that names nothing; of the read commit's tree; of a short id; and of a merge with a word after it.
///
/// Expected behavior:
/// - each exits 2, prints nothing on its standard output, and says what to pass: a merge commit of two parents, the fetch of one that the checkout lacks, or its full id alone.
#[test]
fn resolution_refuses_what_names_no_merge_with_what_to_pass() {
    let (tree, commits) = upstream("land-own-refused");
    let read = &commits.read;
    tree.run(&format!("git fetch --quiet origin {read} {}", commits.once));
    let made = origin(&tree, &format!("rev-parse {read}^{{tree}}"));
    let (short, _) = read.split_at(12);
    let nothing = "3".repeat(40);
    let pass = "Pass the full id of a merge commit of two parents";
    let fetch = format!("Fetch it by `git fetch origin {nothing}`");
    let fetch_made = format!("Fetch it by `git fetch origin {made}`");
    let cases = [
        (
            read.clone(),
            "is no merge of two parents, since it has 1",
            pass,
        ),
        (
            nothing.clone(),
            "names no commit that this checkout holds",
            &*fetch,
        ),
        (
            made.clone(),
            "names no commit that this checkout holds",
            &*fetch_made,
        ),
        (
            short.to_owned(),
            "takes a merge commit by its full id",
            "The commands:",
        ),
        (
            format!("{} more", commits.once),
            "takes one commit, and no `more`",
            "The commands:",
        ),
    ];
    for (words, what, fix) in cases {
        let said = tree.xtask(&format!("resolution {words}"));
        assert!(
            said.exit == Some(2)
                && said.out.is_empty()
                && said.err.contains(what)
                && said.err.contains(fix),
            "{words}: {:?} {} {}",
            said.exit,
            said.out,
            said.err
        );
    }
}
