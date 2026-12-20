// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask land` for a record of a commit before the head: it counts where git merges that commit with `main`, with no resolution by hand, into the head's tree, and for nothing else.

use serde_json::json;

use super::{Pull, landed, record, repository};
use crate::tree::Tree;

/// The folder of `origin`, a repository beside the checkout that holds the pull requests' commits.
const ORIGIN: &str = "target/origin";

/// The commits of `origin`, each by what it stands for.
struct Commits {
    /// The change that was read: `crates/a.rs`, on the branch `work`.
    read: String,
    /// The read commit with `main` merged into it once, by git alone.
    once: String,
    /// The read commit with `main` merged into it twice, as `main` moved: once at its first commit and once at its second.
    twice: String,
    /// The read change picked onto a branch of its own, in a commit of another id, with `main` merged in.
    picked: String,
    /// The read commit, a commit of the author's own, and then `main` merged in.
    own: String,
    /// A change to the line of `crates/m.rs` that `main` changed too, with `main` merged in and the conflict resolved by hand.
    by_hand: String,
    /// The change to that line alone, before the merge.
    by_hand_read: String,
    /// The commit of another pull request: `crates/p.rs`.
    other: String,
}

/// Returns a repository on `main`, as `repository` gives it, and the commits of its `origin`, of which the checkout holds `main`'s alone.
fn upstream(name: &str) -> (Tree, Commits) {
    let tree = repository(name);
    let origin = |line: &str| tree.run(&format!("git -C {ORIGIN} {line}"));
    let commit = |file: &str, text: &str, message: &str| {
        tree.write(&format!("{ORIGIN}/{file}"), text);
        origin("add --all");
        origin(&format!("commit --quiet --message {message}"));
        origin("rev-parse HEAD").out.trim().to_owned()
    };
    let merge = || {
        origin("merge --quiet --no-edit main");
        origin("rev-parse HEAD").out.trim().to_owned()
    };
    tree.run(&format!("git clone --quiet --no-local . {ORIGIN}"));
    origin("switch --quiet --create work");
    let read = commit("crates/a.rs", "a\n", "read");
    origin("switch --quiet --create own");
    commit("crates/b.rs", "b\n", "own");
    origin("switch --quiet --create other main");
    let other = commit("crates/p.rs", "p\n", "other");
    origin("switch --quiet --create hand main");
    let by_hand_read = commit("crates/m.rs", "theirs\n", "hand");
    origin("switch --quiet main");
    commit("crates/m.rs", "one\n", "one");
    origin("switch --quiet --create twice work");
    merge();
    origin("switch --quiet main");
    commit("crates/n.rs", "two\n", "two");
    origin("switch --quiet work");
    let once = merge();
    origin("switch --quiet twice");
    let twice = merge();
    origin("switch --quiet own");
    let own = merge();
    origin("switch --quiet --create picked main~2");
    origin(&format!("cherry-pick -x {read}"));
    let picked = merge();
    origin("switch --quiet hand");
    origin("merge --quiet main");
    tree.write(&format!("{ORIGIN}/crates/m.rs"), "theirs\none\n");
    origin("add --all");
    origin("commit --quiet --no-edit");
    let by_hand = origin("rev-parse HEAD").out.trim().to_owned();
    tree.run(&format!("git remote add origin {ORIGIN}"));
    tree.run("git fetch --quiet origin main");
    tree.run("git merge --quiet --ff-only FETCH_HEAD");
    let main = tree.run("git rev-parse HEAD").out;
    tree.write("target/gh/main", &json!({ "sha": main.trim() }).to_string());
    let commits = Commits {
        read,
        once,
        twice,
        picked,
        own,
        by_hand,
        by_hand_read,
        other,
    };
    (tree, commits)
}

/// Returns the pull request that lands, at the head `head`, with one record of `read`, by a member.
fn at(head: &str, read: &str) -> Pull {
    Pull::landing()
        .set("head", json!({ "ref": "work", "sha": head }))
        .with(
            "comments",
            &record(&format!("Accepted at {read}"), "MEMBER", "t"),
        )
}

/// A record of a commit counts for a head that merged `main` into it alone, however often, and a commit that the checkout does not hold is fetched by its id.
///
/// Scenario: the checkout holds `main`'s commits alone. A member's record names the read commit, and the head is: the read change picked onto a branch of its own, with `main` merged in; the read commit with `main` merged in once; with `main` merged in twice, as it moved. Then `origin` is taken away, and the first two are judged again.
///
/// Expected behavior:
/// - before the first run, the checkout holds neither the read commit nor any head;
/// - each lands, fetching what it lacks, the read commit by its own id where the head's branch does not hold it;
/// - with no `origin`, the commits that were fetched are judged again, and land.
#[test]
fn a_record_counts_for_a_head_that_merged_main_alone() {
    let (tree, commits) = upstream("land-merged-alone");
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
    assert_eq!(tree.run("git remote remove origin").exit, Some(0));
    for head in [&commits.picked, &commits.once] {
        let (exit, said) = landed(&tree, &at(head, read), " --check");
        assert_eq!(exit, Some(0), "{head}: {said}");
    }
}

/// A record of a commit counts for nothing where the head holds more than that commit and `main`, or where the commit cannot be had.
///
/// Scenario: a member's record names, for a head that merged `main` in: the commit before a merge whose conflict was resolved by hand; the read commit, before a commit of the author's own; a commit of another pull request; a commit that `origin` does not hold.
///
/// Expected behavior:
/// - each exits 1 with one refusal of `LAND-001`, that the head has 0 of the 1 records that it owes, whose move is a record of the head and says when an earlier commit's holds.
#[test]
fn a_record_counts_for_nothing_where_the_head_holds_more() {
    let (tree, commits) = upstream("land-merged-more");
    let missing = "3".repeat(40);
    for (head, read, why) in [
        (&commits.by_hand, &commits.by_hand_read, "by hand"),
        (&commits.own, &commits.read, "own"),
        (&commits.once, &commits.other, "another pull request"),
        (&commits.once, &missing, "not held"),
    ] {
        let (exit, said) = landed(&tree, &at(head, read), " --check");
        assert_eq!(exit, Some(1), "{why}: {said}");
        let start = "[LAND-001] CONTRIBUTING.md:1: #7 has 0 of the 1 records";
        let holds = "an earlier commit holds only where `main` was merged into it since, with no resolution by hand, and nothing else changed.";
        assert!(
            said.starts_with(start)
                && said.contains(&format!("`Accepted at {head}`"))
                && said.contains(holds)
                && said.lines().count() == 1,
            "{why}: {said}"
        );
    }
}

/// A record whose first line names a commit by anything but its full id, or that was edited, counts for nothing, though the commit that it names would count.
///
/// Scenario: for the read commit with `main` merged in once, the record names the read commit by a short id, by its full id in capitals, and by its first 38 characters and `~0`, which git takes for the same commit; then it names the full id, in a comment that was edited.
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
    let cases = [
        at(&commits.once, short),
        at(&commits.once, &read.to_uppercase()),
        at(&commits.once, &format!("{most}~0")),
        at(&commits.once, read).with("comments", &edited),
    ];
    assert_eq!(
        landed(&tree, &at(&commits.once, read), " --check").0,
        Some(0)
    );
    for (pull, why) in cases.iter().zip(["short", "capitals", "~0", "edited"]) {
        let (exit, said) = landed(&tree, pull, " --check");
        assert!(
            exit == Some(1) && said.contains("0 of the 1 records"),
            "{why}: {said}"
        );
    }
}

/// A change to a held path counts a record of its head and a record of a commit before a merge of `main` alone as its two.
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
