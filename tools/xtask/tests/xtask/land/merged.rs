// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask land` for a record of a commit before the head: it counts where git's own merge of that commit with `main` gives the head's tree, and for nothing else.

use serde_json::json;

use super::{Pull, landed, record, repository};
use crate::tree::Tree;

/// The folder of `origin`, a repository beside the checkout that holds the pull requests' commits.
pub(super) const ORIGIN: &str = "target/origin";

/// The commits of `origin`, each by what it stands for.
pub(super) struct Commits {
    /// The change that was read: `crates/a.rs`, on the branch `work`.
    pub(super) read: String,
    /// The read commit with `main` merged into it once, by git alone.
    pub(super) once: String,
    /// The read commit with `main` merged into it twice, as `main` moved: once at its first commit and once at its second.
    pub(super) twice: String,
    /// The read change picked onto a branch of its own, in a commit of another id, with `main` merged in.
    pub(super) picked: String,
    /// The read commit, a commit of the author's own, and then `main` merged in.
    pub(super) own: String,
    /// A change to the line of `crates/m.rs` that `main` changed too, with `main` merged in and the conflict resolved by hand.
    pub(super) by_hand: String,
    /// The change to that line alone, before the merge.
    pub(super) by_hand_read: String,
    /// The commit of another pull request: `crates/p.rs`.
    pub(super) other: String,
    /// A commit that shares no history with `main`: `crates/l.rs`, on a branch of its own.
    pub(super) lone: String,
}

/// Runs git with the words of `line` in `origin`, and returns what it printed, trimmed.
pub(super) fn origin(tree: &Tree, line: &str) -> String {
    let said = tree.run(&format!("git -C {ORIGIN} {line}"));
    said.out.trim().to_owned()
}

/// Commits `text` as `file` on the branch that `origin` stands on, and returns the commit.
pub(super) fn commit(tree: &Tree, file: &str, text: &str, message: &str) -> String {
    tree.write(&format!("{ORIGIN}/{file}"), text);
    origin(tree, "add --all");
    origin(tree, &format!("commit --quiet --message {message}"));
    origin(tree, "rev-parse HEAD")
}

/// Merges `origin`'s `main` into the branch that it stands on, by git alone, and returns the merge.
fn merge(tree: &Tree) -> String {
    origin(tree, "merge --quiet --no-edit main");
    origin(tree, "rev-parse HEAD")
}

/// Moves the checkout to `origin`'s `main`, by its commits alone, where GitHub has `main` too.
pub(super) fn pull_main(tree: &Tree) {
    tree.run("git fetch --quiet origin main");
    tree.run("git merge --quiet --ff-only FETCH_HEAD");
    let main = tree.run("git rev-parse HEAD").out;
    tree.write("target/gh/main", &json!({ "sha": main.trim() }).to_string());
}

/// Moves `origin`'s `main` on, and returns two heads, each the tree that git's own merge of its read commit with the new `main` writes, committed with no hand, where git finds a conflict in no one file; with its read commit, and what it stands for. From a folder `a` on `main`, one read commit splits it between `b` and `c`, and the other moves it to `b`; then `main` adds `a/z` and `b/z`. The checkout holds the new `main`.
pub(super) fn folders(tree: &Tree) -> [(String, String, &'static str); 2] {
    for file in ["x", "y", "w", "v"] {
        tree.write(&format!("{ORIGIN}/a/{file}"), &format!("{file}\n"));
    }
    origin(tree, "add --all");
    origin(tree, "commit --quiet --message folder");
    origin(tree, "switch --quiet --create split");
    tree.run(&format!("mkdir -p {ORIGIN}/b {ORIGIN}/c"));
    for (file, to) in [("x", "b"), ("y", "b"), ("w", "c"), ("v", "c")] {
        origin(tree, &format!("mv a/{file} {to}/{file}"));
    }
    origin(tree, "commit --quiet --message split");
    let split = origin(tree, "rev-parse HEAD");
    origin(tree, "switch --quiet --create moved main");
    origin(tree, "mv a b");
    origin(tree, "commit --quiet --message moved");
    let moved = origin(tree, "rev-parse HEAD");
    origin(tree, "switch --quiet main");
    tree.write(&format!("{ORIGIN}/b/z"), "other\n");
    commit(tree, "a/z", "z\n", "adds");
    pull_main(tree);
    [(split, "a folder split"), (moved, "a file in the way")].map(|(read, why)| {
        let line = format!(
            "git -C {ORIGIN} -c core.attributesFile=/dev/null merge-tree --write-tree --no-messages main {read}"
        );
        let merged = tree.run(&line);
        let message = format!("{why}: {:?} {}", merged.exit, merged.out);
        assert!(merged.exit == Some(1) && merged.out.lines().count() == 1, "{message}");
        let made = merged.out.trim();
        let head = origin(tree, &format!("commit-tree {made} -p {read} -p main -m merged"));
        (head, read, why)
    })
}

/// Returns a repository on `main`, as `repository` gives it, and the commits of its `origin`, of which the checkout holds `main`'s alone.
pub(super) fn upstream(name: &str) -> (Tree, Commits) {
    let tree = repository(name);
    tree.run(&format!("git clone --quiet --no-local . {ORIGIN}"));
    origin(&tree, "switch --quiet --create work");
    let read = commit(&tree, "crates/a.rs", "a\n", "read");
    origin(&tree, "switch --quiet --create own");
    commit(&tree, "crates/b.rs", "b\n", "own");
    origin(&tree, "switch --quiet --create other main");
    let other = commit(&tree, "crates/p.rs", "p\n", "other");
    origin(&tree, "switch --quiet --create hand main");
    let by_hand_read = commit(&tree, "crates/m.rs", "theirs\n", "hand");
    origin(&tree, "switch --quiet main");
    commit(&tree, "crates/m.rs", "one\n", "one");
    origin(&tree, "switch --quiet --create twice work");
    merge(&tree);
    origin(&tree, "switch --quiet main");
    commit(&tree, "crates/n.rs", "two\n", "two");
    origin(&tree, "switch --quiet work");
    let once = merge(&tree);
    origin(&tree, "switch --quiet twice");
    let twice = merge(&tree);
    origin(&tree, "switch --quiet own");
    let own = merge(&tree);
    origin(&tree, "switch --quiet --create picked main~2");
    origin(&tree, &format!("cherry-pick -x {read}"));
    let picked = merge(&tree);
    origin(&tree, "switch --quiet hand");
    origin(&tree, "merge --quiet main");
    tree.write(&format!("{ORIGIN}/crates/m.rs"), "theirs\none\n");
    origin(&tree, "add --all");
    origin(&tree, "commit --quiet --no-edit");
    let by_hand = origin(&tree, "rev-parse HEAD");
    origin(&tree, "switch --quiet --orphan lone");
    let lone = commit(&tree, "crates/l.rs", "l\n", "lone");
    origin(&tree, "switch --quiet main");
    tree.run(&format!("git remote add origin {ORIGIN}"));
    pull_main(&tree);
    let commits = Commits {
        read,
        once,
        twice,
        picked,
        own,
        by_hand,
        by_hand_read,
        other,
        lone,
    };
    (tree, commits)
}

/// Returns the pull request that lands, at the head `head`, with one record of `read`, by a member.
pub(super) fn at(head: &str, read: &str) -> Pull {
    Pull::landing()
        .set("head", json!({ "ref": "work", "sha": head }))
        .with(
            "comments",
            &record(&format!("Accepted at {read}"), "MEMBER", "t"),
        )
}

/// A record of an earlier commit counts for a head whose tree is git's merge of that commit with `main`, however the head came to it, and what the checkout lacks is fetched by its id.
///
/// Scenario: the checkout holds `main`'s commits alone. A member's record names the read commit, and the head is: the read change picked onto a branch of its own, with `main` merged in; the read commit with `main` merged in once; with `main` merged in twice, as it moved. Then `origin` is taken away, and the first two are judged again.
///
/// Expected behavior:
/// - before the first run, the checkout holds neither the read commit nor any head;
/// - each lands, fetching what it lacks, the read commit by its own id where the head's branch does not hold it, and leaves the checkout's `FETCH_HEAD` as it was;
/// - with no `origin`, the commits that were fetched are judged again, and land.
#[test]
fn a_record_counts_where_git_merges_it_with_main_into_the_head() {
    let (tree, commits) = upstream("land-merged-alone");
    let fetched = tree.read(".git/FETCH_HEAD");
    let read = commits.read.as_str();
    for commit in [
        &commits.read,
        &commits.once,
        &commits.twice,
        &commits.picked,
    ] {
        let held = tree.run(&format!("git cat-file -e {commit}^{{commit}}"));
        assert_ne!(held.exit, Some(0), "{commit} is held before the run");
    }
    for (head, why) in [
        (&commits.picked, "picked"),
        (&commits.once, "merged once"),
        (&commits.twice, "merged twice"),
    ] {
        let (exit, said) = landed(&tree, &at(head, read), " --check");
        assert_eq!(exit, Some(0), "{why}: {said}");
    }
    assert_eq!(tree.read(".git/FETCH_HEAD"), fetched);
    assert_eq!(tree.run("git remote remove origin").exit, Some(0));
    for head in [&commits.picked, &commits.once] {
        let (exit, said) = landed(&tree, &at(head, read), " --check");
        assert_eq!(exit, Some(0), "{head}: {said}");
    }
}

/// A record of an earlier commit counts for nothing where git's merge of it with `main` conflicts, whatever files it names, or gives another tree than the head's, or none, or where the commit cannot be had.
///
/// Scenario: a member's record names, for a head that merged `main` in: the commit before a merge whose conflict was resolved by hand; the read commit, before a commit of the author's own; a commit of another pull request; a commit that `origin` does not hold; the tree of the read commit, and an annotated tag of it, neither of which is a commit itself; a commit that shares no history with `main`. Then `main` moves on, and the record names the read commit of each head that is the tree that git's merge writes where it finds a conflict in no one file: a folder that the read commit split, and a file in the way of a folder that it moved.
///
/// Expected behavior:
/// - each exits 1 with one refusal of `LAND-001`, that the head has 0 of the 1 records that it owes, whose move is a record of the head, after a read of the remainder of the head beside the record's commit, by the command filled in with both ids, or of the head whole.
#[test]
fn a_record_counts_for_nothing_where_the_head_holds_more() {
    let (tree, commits) = upstream("land-merged-more");
    let missing = "3".repeat(40);
    let tree_of_read = origin(&tree, &format!("rev-parse {}^{{tree}}", commits.read));
    origin(
        &tree,
        &format!("tag --annotate --message t t1 {}", commits.read),
    );
    let tag = origin(&tree, "rev-parse t1");
    let refused = |head: &str, read: &str, why: &str| {
        let (exit, said) = landed(&tree, &at(head, read), " --check");
        assert_eq!(exit, Some(1), "{why}: {said}");
        let start = "[LAND-001] CONTRIBUTING.md:1: #7 has 0 of the 1 records";
        let remainder = format!(
            "the remainder of the head beside it, as this prints for each: `cargo xtask remainder {read} {head}`. Any other reader reads the head whole."
        );
        assert!(
            said.starts_with(start)
                && said.contains(&format!("`Accepted at {head}`"))
                && said.contains(&remainder)
                && said.lines().count() == 1,
            "{why}: {said}"
        );
    };
    for (head, read, why) in [
        (&commits.by_hand, &commits.by_hand_read, "by hand"),
        (&commits.own, &commits.read, "own"),
        (&commits.once, &commits.other, "another pull request"),
        (&commits.once, &missing, "not held"),
        (&commits.once, &tree_of_read, "a tree"),
        (&commits.once, &tag, "a tag"),
        (&commits.once, &commits.lone, "no history in common"),
    ] {
        refused(head, read, why);
    }
    for (head, read, why) in folders(&tree) {
        refused(&head, &read, why);
    }
}

/// A record whose first line names a commit by anything but its full id, or that was edited, counts for nothing, though the commit that it names would count.
///
/// Scenario: for the read commit with `main` merged in once, the record names the read commit by a short id, by its full id in capitals, by its first 38 characters and `~0`, and by a branch of 40 letters, past `f`, that both the checkout and `origin` hold at the read commit, each of which git takes for that commit; then it names the full id, in a comment that was edited.
///
/// Expected behavior:
/// - each exits 1, with the head's 0 of the 1 records that it owes.
#[test]
fn a_record_that_is_no_full_id_or_was_edited_counts_for_nothing() {
    let (tree, commits) = upstream("land-merged-named");
    let read = commits.read.as_str();
    let (short, _) = read.split_at(12);
    let (most, _) = read.split_at(38);
    let edited = record(&format!("Accepted at {read}"), "MEMBER", "u");
    assert_eq!(
        landed(&tree, &at(&commits.once, read), " --check").0,
        Some(0)
    );
    let branch = "work".repeat(10);
    origin(&tree, &format!("branch {branch} {read}"));
    tree.run(&format!("git branch {branch} {read}"));
    let cases = [
        at(&commits.once, short),
        at(&commits.once, &read.to_uppercase()),
        at(&commits.once, &format!("{most}~0")),
        at(&commits.once, &branch),
        at(&commits.once, read).with("comments", &edited),
    ];
    let whys = ["short", "capitals", "~0", "a branch", "edited"];
    for (pull, why) in cases.iter().zip(whys) {
        let (exit, said) = landed(&tree, pull, " --check");
        assert!(
            exit == Some(1) && said.contains("0 of the 1 records"),
            "{why}: {said}"
        );
    }
}

/// A change to a held path counts a record of its head and a record of an earlier commit, whose merge with `main` gives the head's tree, as its two.
///
/// Scenario: a change to the tool, whose head merged `main` into the read commit, has a record of the read commit alone, and then that and a record of its head.
///
/// Expected behavior:
/// - with the one record it is refused, with 1 of the 2 records that it owes;
/// - with both it lands.
#[test]
fn a_held_path_counts_a_record_of_each_kind() {
    let (tree, commits) = upstream("land-merged-held");
    let files = json!({ "filename": "tools/xtask/src/main.rs" }).to_string();
    let one = at(&commits.once, &commits.read).with("files", &files);
    let (exit, said) = landed(&tree, &one, " --check");
    assert!(
        exit == Some(1) && said.contains("1 of the 2 records"),
        "{said}"
    );
    let head = record(&format!("Accepted at {}", commits.once), "OWNER", "t");
    let both = format!("{}\n{head}", one.answer("comments"));
    let (exit, said) = landed(&tree, &one.with("comments", &both), " --check");
    assert_eq!(exit, Some(0), "{said}");
}

/// No record is judged on a head that is behind `main`, since a record of an earlier commit is judged against `main`'s tip: the head is told to take `main` in, and the record counts again once it has.
///
/// Scenario: the read commit with `main` merged in once has a member's record of the read commit; then `main` moves, and GitHub says that the head is 1 commit behind; then the branch merges `main` again, by git alone.
///
/// Expected behavior:
/// - behind, it is refused with one line, that it is behind, whose move says that its records are judged once it holds `main`'s tip;
/// - with `main` merged in again, it lands on the same record.
#[test]
fn records_are_judged_once_the_head_holds_main() {
    let (tree, commits) = upstream("land-merged-behind");
    origin(&tree, "switch --quiet main");
    commit(&tree, "crates/q.rs", "q\n", "three");
    pull_main(&tree);
    let behind = json!({ "behind_by": 1 }).to_string();
    let pull = at(&commits.once, &commits.read).with("compare", &behind);
    let (exit, said) = landed(&tree, &pull, " --check");
    assert!(
        exit == Some(1)
            && said.lines().count() == 1
            && said.contains("#7 is 1 commit behind `main`.")
            && said.contains("Its records are judged once it holds `main`'s tip."),
        "{said}"
    );
    origin(&tree, "switch --quiet work");
    let again = merge(&tree);
    let (exit, said) = landed(&tree, &at(&again, &commits.read), " --check");
    assert_eq!(exit, Some(0), "{said}");
}

/// A git that cannot answer is a tool that failed, and never a record that counts for nothing.
///
/// Scenario: a record of the read commit is judged for the read commit with `main` merged in once, whose objects the checkout lacks: with `origin` pointing nowhere; then, once fetched, for a head that names a file's object, whose tree git cannot read; then with a setting of the checkout's git that its merge cannot take.
///
/// Expected behavior:
/// - each exits 2, and says which step of git failed, with git's own words;
/// - with `origin` mended, it lands, before the head that names a file is judged.
#[test]
fn a_git_that_cannot_answer_is_a_failed_tool() {
    let (tree, commits) = upstream("land-merged-failed");
    let pull = at(&commits.once, &commits.read);
    tree.run("git remote set-url origin target/nowhere");
    let (exit, said) = landed(&tree, &pull, " --check");
    assert!(
        exit == Some(2)
            && said.contains(&format!("could not fetch the head `{}`", commits.once))
            && said.contains("target/nowhere"),
        "{said}"
    );
    tree.run(&format!("git remote set-url origin {ORIGIN}"));
    assert_eq!(landed(&tree, &pull, " --check").0, Some(0));
    let file = origin(&tree, &format!("rev-parse {}:crates/a.rs", commits.read));
    let (exit, said) = landed(&tree, &at(&file, &commits.read), " --check");
    assert!(
        exit == Some(2) && said.contains(&format!("could not read the tree of the head `{file}`")),
        "{said}"
    );
    tree.run("git config merge.conflictStyle bogus");
    let (exit, said) = landed(&tree, &pull, " --check");
    assert!(
        exit == Some(2)
            && said.contains(&format!("could not merge `{}` with `main`", commits.read))
            && said.contains("bogus"),
        "{said}"
    );
}
