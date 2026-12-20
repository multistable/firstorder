// SPDX-License-Identifier: Apache-2.0
//! The tests of git's own merge, by which `land` judges a record of an earlier commit and `remainder` prints the remainder of a head: no setting, replaced object or graft of the user's, the checkout's or a calling process's, and no attributes of the working tree, merge in its place. Each test brings its own settings, so that neither the machine that runs it nor CI's lack of them decides it.

use super::landed_with;
use super::merged::{Commits, ORIGIN, at, commit, origin, pull_main, upstream};
use crate::tree::Tree;

/// The home of the planted user, beside the checkout.
const HOME: &str = "target/home";

/// What a planted user and its calling process say.
pub(super) struct Planted<'a> {
    /// What the case stands for.
    pub(super) why: &'a str,
    /// The user's settings of git.
    settings: &'a str,
    /// The user's attributes, at the place where git looks for them when no setting names one.
    attributes: &'a str,
    /// The variables that the calling process gives.
    variables: Vec<(&'a str, String)>,
}

/// Writes the files of `planted` into the planted home, and returns every variable of the run: that home, and the calling process's own.
pub(super) fn plant(tree: &Tree, root: &str, planted: &Planted) -> Vec<(String, String)> {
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
pub(super) fn merged_by(tree: &Tree, read: &str, with: &[(&str, &str)]) -> String {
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
pub(super) fn taken(variables: &[(String, String)]) -> Vec<(&str, &str)> {
    let each = variables.iter();
    each.map(|(name, value)| (name.as_str(), value.as_str()))
        .collect()
}

/// The ways of the user and of the calling process to merge where git's own merge finds a conflict, each with the read commit of that conflict: `by_hand_read`, or `added`, a file added to a folder that `main` moved.
pub(super) fn cases<'a>(
    commits: &'a Commits,
    added: &'a str,
    attrs: &str,
) -> Vec<(Planted<'a>, &'a str)> {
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
/// Scenario: two pairs of commits that git's own merge cannot join: a file that `main` and the read commit each add, and a file added to a folder that `main` moved. For each way to merge them anyway, a driver of the user's, git's own `union` in the user's attributes, another tree's attributes, a setting of the user's, one of the calling process, and a `.gitattributes` that git does not track, in the working tree of the checkout that runs `land`, which gives every file to `union`, the head is the merge that it makes, with no hand, and a member's record names the read commit.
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
    let union = "* merge=union\n";
    tree.write(".gitattributes", union);
    tree.write(&format!("{ORIGIN}/.gitattributes"), union);
    let read = &commits.by_hand_read;
    let head = merged_by(&tree, read, &[]);
    tree.run(&format!("rm {ORIGIN}/.gitattributes"));
    let (exit, said) = landed_with(&tree, &at(&head, read), " --check", &[]);
    tree.run("rm .gitattributes");
    assert!(
        exit == Some(1) && said.contains("0 of the 1 records"),
        "an untracked .gitattributes: {said}"
    );
}

/// A replaced object or a graft in the checkout makes an id another commit, and neither changes the head's tree, the merge base or the merge that judge a record.
///
/// Scenario: in the checkout, each in turn: the read commit before a merge resolved by hand is replaced by a commit of the head's tree on `main`; the head that holds a commit of the author's own is replaced by the head merged once; a graft gives the read commit before the hand's merge `main` as its parent; a graft gives a commit that shares no history with `main` the commit of `main` as its parent. A member's record names the read commit, or the commit with no history.
///
/// Expected behavior:
/// - with each, the checkout's git, as a user runs it, gives the read commit's merge the head's tree, or the head the tree of the head merged once, or the two commits a merge base;
/// - `land` exits 1, with the head's 0 of the 1 records that it owes.
#[test]
fn a_replaced_object_or_a_graft_changes_no_merge() {
    let (tree, commits) = upstream("land-own-replaced");
    let read = &commits.by_hand_read;
    let kept = origin(&tree, &format!("rev-parse {read}^{{tree}}"));
    let head = origin(
        &tree,
        &format!("commit-tree {kept} -p {read} -p main -m kept"),
    );
    let on_main = origin(&tree, &format!("commit-tree {kept} -p main -m replacing"));
    let (own, once, lone) = (&commits.own, &commits.once, &commits.lone);
    tree.run(&format!(
        "git fetch --quiet origin {head} {on_main} {own} {once} {lone}"
    ));
    let main = tree.run("git rev-parse HEAD").out.trim().to_owned();
    let once_tree = origin(&tree, &format!("rev-parse {once}^{{tree}}"));
    let merge = format!("git merge-tree --write-tree --no-messages main {read}");
    // Each: what it plants, a replacement of one commit by another or a graft of a commit onto a parent; how the user's git shows it, and what; and the head and the record's commit that `land` judges.
    let plantings = [
        (
            "a replaced read commit",
            format!("git replace {read} {on_main}"),
            (merge.clone(), kept.clone()),
            (&head, read),
        ),
        (
            "a replaced head",
            format!("git replace {own} {once}"),
            (format!("git rev-parse {own}^{{tree}}"), once_tree),
            (own, &commits.read),
        ),
        (
            "a graft of the read commit",
            format!("{read} {main}"),
            (merge, kept),
            (&head, read),
        ),
        (
            "a graft of a commit with no history",
            format!("{lone} {main}"),
            (format!("git merge-base main {lone}"), main.clone()),
            (once, lone),
        ),
    ];
    for (why, planted, (seen, shows), (head, read)) in plantings {
        if planted.starts_with("git ") {
            tree.run(&planted);
        } else {
            tree.write(".git/info/grafts", &format!("{planted}\n"));
        }
        let said = tree.run(&seen);
        assert_eq!(
            (said.exit, said.out.trim()),
            (Some(0), shows.as_str()),
            "{why} changes what the user's git reads"
        );
        let (exit, said) = landed_with(&tree, &at(head, read), " --check", &[]);
        assert!(
            exit == Some(1) && said.contains("0 of the 1 records"),
            "{why}: {said}"
        );
        tree.run("rm -f .git/info/grafts");
        for replaced in tree.run("git replace --list").out.lines() {
            tree.run(&format!("git replace --delete {replaced}"));
        }
    }
}
