// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask remainder`: the remainder of a head beside a read commit, by git's own merge, whose difference is empty exactly where `land` counts the record of that read.

use super::landed;
use super::merged::{ORIGIN, at, commit, folders, origin, pull_main, upstream};
use super::own::{cases, merged_by, plant, taken};
use crate::tree::{Said, Tree};

/// The line by which `remainder` says that the head's tree is git's own merge, with no conflict.
const NOTHING: &str = "remainder: no difference.";

/// The trailer of a commit's message, as `git commit --trailer` takes it.
const TRAILER: &str = "Test-Change=crates/c.rs::kept";

/// The line by which `remainder` says that git's own merge conflicts and names no file.
const NO_FILE: &str = "remainder: git's own merge conflicts, and names no file";

/// Runs `remainder` of `read` and `head` with the variables `with`.
fn remainder(tree: &Tree, read: &str, head: &str, with: &[(&str, &str)]) -> Said {
    let line = format!("{} remainder {read} {head}", env!("CARGO_BIN_EXE_xtask"));
    tree.run_with(&line, with)
}

/// Returns what `said` printed, for a failed assertion.
fn shown(said: &Said) -> String {
    format!("{:?}\n{}{}", said.exit, said.out, said.err)
}

/// For a head that holds `main`'s tip, `remainder` says that the tree has no difference exactly where `land` counts the record of the read commit.
///
/// Scenario: the heads and the records of the tests of `land` for a record of an earlier commit: the head merged once, with a record of itself; the read change picked onto a branch of its own, and the read commit with `main` merged in once and twice, each with a record of the read commit; the merge resolved by hand, with a record of the commit before it; the read commit and a commit of the author's own, with `main` merged in; and the head merged once, with a record of another pull request's commit, of a commit that shares no history with `main`, and of an id that names nothing. Then `main` moves on, and each head is the tree that git's merge writes where it finds a conflict in no one file, with a record of its read commit: a folder that the read commit split, and a file in the way of a folder that it moved.
///
/// Expected behavior:
/// - the first four land, and `remainder` says of each that the tree has no difference;
/// - the others are refused, and `remainder` prints a difference or a conflict, or refuses.
#[test]
fn a_remainder_has_no_difference_exactly_where_a_record_counts() {
    let (tree, commits) = upstream("land-remainder-law");
    let missing = "3".repeat(40);
    let mut pairs = vec![
        (commits.once.clone(), commits.once.clone(), true),
        (commits.picked.clone(), commits.read.clone(), true),
        (commits.once.clone(), commits.read.clone(), true),
        (commits.twice.clone(), commits.read.clone(), true),
        (commits.by_hand.clone(), commits.by_hand_read.clone(), false),
        (commits.own.clone(), commits.read.clone(), false),
        (commits.once.clone(), commits.other.clone(), false),
        (commits.once.clone(), commits.lone.clone(), false),
        (commits.once.clone(), missing, false),
    ];
    let judged = |pairs: &[(String, String, bool)]| {
        for (head, read, counts) in pairs {
            let (exit, said) = landed(&tree, &at(head, read), " --check");
            assert_eq!(exit, Some(i32::from(!counts)), "{head} {read}: {said}");
            let remainder = remainder(&tree, read, head, &[]);
            let nothing = remainder.exit == Some(0) && remainder.out.contains(NOTHING);
            assert_eq!(nothing, *counts, "{head} {read}: {}", shown(&remainder));
        }
    };
    judged(&pairs);
    pairs = folders(&tree)
        .into_iter()
        .map(|(head, read, _)| (head, read, false))
        .collect();
    judged(&pairs);
}

/// Makes two heads beside `read` and the commit `once`, and returns them: a merge of `main` that git makes cleanly, which adds a file of its own and ends its message with a trailer; and a merge titled as one of `main` of a branch that `main` does not hold.
fn carried_and_titled(tree: &Tree, read: &str, once: &str) -> (String, String) {
    origin(tree, &format!("switch --quiet --create carried {read}"));
    origin(tree, "merge --quiet --no-commit main");
    tree.write(&format!("{ORIGIN}/crates/c.rs"), "c\n");
    origin(tree, "add --all");
    let trailed = format!("commit --quiet --message carried --trailer {TRAILER}");
    origin(tree, &trailed);
    let carried = origin(tree, "rev-parse HEAD");
    origin(tree, "switch --quiet --create side main");
    commit(tree, "crates/s.rs", "s\n", "side");
    origin(tree, &format!("switch --quiet --create titled {once}"));
    let title = "Merge-branch-main-into-work";
    origin(tree, &format!("merge --quiet --message {title} side"));
    (carried, origin(tree, "rev-parse HEAD"))
}

/// The remainder of a head is every commit since the read, with its message, and everything in its tree that came neither from the read commit nor from `main` by git's own merge, whatever made it, and nothing of `main`'s later commits.
///
/// Scenario: a member read the commit before each head. The heads: a merge of `main` whose conflict a hand resolved; a merge of `main` that git made cleanly, and that adds a file of its own and ends its message with a trailer; a merge of `main`, and then a merge titled as one of `main` of a branch that `main` does not hold; the read commit, a commit of the author's own, and a merge of `main`; the read commit with `main` merged in, after which `main` moves on.
///
/// Expected behavior:
/// - each exits 0, its first line names the commit of `main` that the head holds, and it prints each commit since the read with its message, the clean merge's trailer included;
/// - the merge by hand names the file that conflicted, and how the hand settled it;
/// - the clean merge prints its own file, the branch that `main` does not hold prints its file, and the author's commit prints its file, each with nothing of `main`'s;
/// - the head that is behind `main` says that its tree has no difference, and still prints its merge of `main`.
#[test]
fn the_remainder_is_what_the_read_did_not_cover() {
    let (tree, commits) = upstream("land-remainder-cases");
    let main = tree.run("git rev-parse HEAD").out.trim().to_owned();
    let read = commits.read.as_str();
    let (carried, titled) = carried_and_titled(&tree, read, &commits.once);
    let authors = origin(&tree, &format!("rev-parse {}^1", commits.own));
    origin(&tree, "switch --quiet main");
    commit(&tree, "crates/later.rs", "later\n", "later");
    pull_main(&tree);
    let first = |read: &str, head: &str| {
        format!("remainder: of `{head}`, beside git's own merge of `{read}` with `{main}`")
    };
    let message = |id: &str| {
        let subject = origin(&tree, &format!("log -1 --format=%s {id}"));
        format!("\ncommit {id}\n\n    {subject}\n")
    };
    let by_hand = remainder(&tree, &commits.by_hand_read, &commits.by_hand, &[]);
    assert!(
        by_hand.exit == Some(0)
            && by_hand
                .out
                .starts_with(&first(&commits.by_hand_read, &commits.by_hand))
            && by_hand.out.contains(&message(&commits.by_hand))
            && by_hand
                .out
                .contains("\nremainder: conflicted: crates/m.rs\n")
            && by_hand.out.contains("\n-=======\n theirs\n")
            && by_hand.out.ends_with("\n+one\n"),
        "by hand: {}",
        shown(&by_hand)
    );
    // A message's lines after its first are printed too, each indented as the first, the blank one between included.
    let trailed = "    \n    Test-Change: crates/c.rs::kept\n";
    for (head, since, more, file, why) in [
        (
            &carried,
            &carried,
            trailed,
            "crates/c.rs",
            "a merge's own file",
        ),
        (
            &titled,
            &titled,
            "",
            "crates/s.rs",
            "a branch that `main` does not hold",
        ),
        (
            &commits.own,
            &authors,
            "",
            "crates/b.rs",
            "the author's commit",
        ),
    ] {
        let said = remainder(&tree, read, head, &[]);
        let main_files = ["crates/m.rs", "crates/n.rs", "crates/later.rs"];
        assert!(
            said.exit == Some(0)
                && said.out.starts_with(&first(read, head))
                && said.out.contains(&(message(since) + more))
                && said.out.contains(&format!("+++ b/{file}"))
                && !said.out.contains(NOTHING)
                && main_files.iter().all(|of_main| !said.out.contains(of_main)),
            "{why}: {}",
            shown(&said)
        );
    }
    let behind = remainder(&tree, read, &commits.once, &[]);
    assert!(
        behind.exit == Some(0)
            && behind.out.starts_with(&first(read, &commits.once))
            && behind.out.contains(&message(&commits.once))
            && behind.out.ends_with(&format!("{NOTHING} The tree of `{}` is git's own merge of the two, with no conflict, and a record of `{read}` counts for it once it holds `main`'s tip.\n", commits.once)),
        "behind: {}",
        shown(&behind)
    );
}

/// A conflict of git's own merge is named, whatever settled it, and where git names no file, git's own lines say what it is.
///
/// Scenario: a member read the commit before each head. The heads: a merge of `main` whose conflict a driver of the user's settled, with that driver planted; then, as `main` moves on, the tree that git's merge writes where it finds a conflict in no one file: a folder that the read commit split, and a file in the way of a folder that it moved.
///
/// Expected behavior:
/// - each exits 0, and never says that the tree has no difference;
/// - the merge by the driver names the file that conflicted;
/// - each of the others says that git's merge conflicts and names no file, with git's line on that conflict.
#[test]
fn a_conflict_of_gits_own_merge_is_named_whatever_settled_it() {
    let (tree, commits) = upstream("land-remainder-conflicts");
    let root = tree.run("pwd").out.trim().to_owned();
    let added = commits.read.clone();
    let (driver, conflicted) = cases(&commits, &added, "").remove(0);
    let variables = plant(&tree, &root, &driver);
    let with = taken(&variables);
    let kept = merged_by(&tree, conflicted, &with);
    let by_driver = remainder(&tree, conflicted, &kept, &with);
    assert!(
        by_driver.exit == Some(0)
            && by_driver
                .out
                .contains("\nremainder: conflicted: crates/m.rs\n")
            && !by_driver.out.contains(NOTHING),
        "{}: {}",
        driver.why,
        shown(&by_driver)
    );
    let lines = [
        "CONFLICT (directory rename split)",
        "CONFLICT (implicit dir rename)",
    ];
    for ((head, read, why), line) in folders(&tree).into_iter().zip(lines) {
        let said = remainder(&tree, &read, &head, &[]);
        assert!(
            said.exit == Some(0)
                && said.out.contains(NO_FILE)
                && said.out.contains(&format!("\n{line}"))
                && !said.out.contains("remainder: conflicted:")
                && !said.out.contains(NOTHING),
            "{why}: {}",
            shown(&said)
        );
    }
}

/// `remainder` reads the attributes of files from the commit of `main` that it merges with, so a head that sets its own cannot hide from its reader what it holds.
///
/// Scenario: after the merge whose conflict a hand resolved, a commit adds a `.gitattributes` that marks every file as no text, and gives the conflicted file to git's own `union`. The checkout stands at that head, so its working tree holds that file, and `remainder` is asked of the head beside the commit before the merge.
///
/// Expected behavior:
/// - it exits 0, names the file that conflicted, since git's own merge, with `main`'s attributes, leaves the conflict;
/// - it prints the resolved file and the new `.gitattributes` as text, and no file as binary.
#[test]
fn the_remainder_reads_the_attributes_of_main_and_never_of_the_head() {
    let (tree, commits) = upstream("land-remainder-attributes");
    origin(&tree, "switch --quiet hand");
    let attributes = "* -diff\ncrates/m.rs merge=union\n";
    let hidden = commit(&tree, ".gitattributes", attributes, "attributes");
    origin(&tree, "switch --quiet main");
    tree.run(&format!("git fetch --quiet origin {hidden}"));
    tree.run(&format!("git checkout --quiet --detach {hidden}"));
    let said = remainder(&tree, &commits.by_hand_read, &hidden, &[]);
    assert!(
        said.exit == Some(0)
            && said.out.contains("\nremainder: conflicted: crates/m.rs\n")
            && said.out.contains("+++ b/.gitattributes\n")
            && said.out.contains("\n+* -diff\n")
            && said.out.contains("\n+one\n")
            && !said.out.contains("Binary files"),
        "{}",
        shown(&said)
    );
}

/// `remainder` takes each commit by its full id, as a record names it, and refuses an id that names no commit itself, with what to pass.
///
/// Scenario: `remainder` is asked, for the head merged once, of the read commit by a short id and by its id in capitals; of an annotated tag of the read commit; of the read commit's tree and of a file of it, which the checkout holds; and of an id that names nothing.
///
/// Expected behavior:
/// - each exits 2 and prints nothing on its standard output;
/// - a short id and capitals are refused by the words, which ask for the full id;
/// - the tag, the tree and the file are refused by their kind, with the commit's id to pass;
/// - the id that names nothing is refused with its fetch.
#[test]
fn remainder_refuses_an_id_that_names_no_commit() {
    let (tree, commits) = upstream("land-remainder-ids");
    let read = commits.read.as_str();
    tree.run(&format!("git fetch --quiet origin {read}"));
    origin(&tree, &format!("tag --annotate --message t t1 {read}"));
    let tag = origin(&tree, "rev-parse t1");
    let made = origin(&tree, &format!("rev-parse {read}^{{tree}}"));
    let file = origin(&tree, &format!("rev-parse {read}:crates/a.rs"));
    let (short, _) = read.split_at(12);
    let nothing = "3".repeat(40);
    let words = "takes the commit that was read and the head, each by its full id";
    let kind = "Pass the full id of a commit itself";
    let fetch = format!("Fetch it by `git fetch origin {nothing}`");
    let cases = [
        (short.to_owned(), words, "The commands:"),
        (read.to_uppercase(), words, "The commands:"),
        (tag, "names a tag, and no commit", kind),
        (made, "names a tree, and no commit", kind),
        (file, "names a blob, and no commit", kind),
        (
            nothing.clone(),
            "names nothing that this checkout or `origin` holds",
            &*fetch,
        ),
    ];
    for (id, what, fix) in cases {
        let said = remainder(&tree, &id, &commits.once, &[]);
        assert!(
            said.exit == Some(2)
                && said.out.is_empty()
                && said.err.contains(what)
                && said.err.contains(fix),
            "{id}: {}",
            shown(&said)
        );
    }
}
