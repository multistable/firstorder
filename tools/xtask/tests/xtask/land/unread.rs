// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask unread`: what a read of a commit left unread of a head, by git's own merge, and empty exactly where `land` counts the record of that read.

use super::landed;
use super::merged::{at, commit, origin, pull_main, upstream};
use super::own::{cases, merged_by, plant, taken};
use crate::tree::{Said, Tree};

/// The line by which `unread` says that a read left nothing unread.
const NOTHING: &str = "unread: nothing.";

/// Runs `unread` of `read` and `head` with the variables `with`.
fn unread(tree: &Tree, read: &str, head: &str, with: &[(&str, &str)]) -> Said {
    let line = format!("{} unread {read} {head}", env!("CARGO_BIN_EXE_xtask"));
    tree.run_with(&line, with)
}

/// Returns what `said` printed, for a failed assertion.
fn shown(said: &Said) -> String {
    format!("{:?}\n{}{}", said.exit, said.out, said.err)
}

/// For a head that holds `main`'s tip, `unread` says that nothing was left unread exactly where `land` counts the record of the read commit.
///
/// Scenario: the heads and the records of the tests of `land` for a record of an earlier commit: the head merged once, with a record of itself; the read change picked onto a branch of its own, and the read commit with `main` merged in once and twice, each with a record of the read commit; the merge resolved by hand, with a record of the commit before it; the read commit and a commit of the author's own, with `main` merged in; and the head merged once, with a record of another pull request's commit, of a commit that shares no history with `main`, and of an id that names nothing.
///
/// Expected behavior:
/// - the first four land, and `unread` says of each that nothing was left unread;
/// - the others are refused, and `unread` prints what was left unread, or refuses.
#[test]
fn unread_is_empty_exactly_where_a_record_counts() {
    let (tree, commits) = upstream("land-unread-law");
    let missing = "3".repeat(40);
    let pairs = [
        (&commits.once, &commits.once, true),
        (&commits.picked, &commits.read, true),
        (&commits.once, &commits.read, true),
        (&commits.twice, &commits.read, true),
        (&commits.by_hand, &commits.by_hand_read, false),
        (&commits.own, &commits.read, false),
        (&commits.once, &commits.other, false),
        (&commits.once, &commits.lone, false),
        (&commits.once, &missing, false),
    ];
    for (head, read, counts) in pairs {
        let (exit, said) = landed(&tree, &at(head, read), " --check");
        assert_eq!(exit, Some(i32::from(!counts)), "{head} {read}: {said}");
        let unread = unread(&tree, read, head, &[]);
        let nothing = unread.exit == Some(0) && unread.out.contains(NOTHING);
        assert_eq!(nothing, counts, "{head} {read}: {}", shown(&unread));
    }
}

/// What a read left unread of a head is everything that came neither from the read commit nor from `main` by git's own merge, whatever made it, and nothing of `main`'s later commits.
///
/// Scenario: a member read the commit before each head. The heads: a merge of `main` whose conflict a hand resolved; a merge of `main` that git made cleanly, and that adds a file of its own; a merge of `main`, and then a merge titled as one of `main` of a branch that `main` does not hold; the read commit, a commit of the author's own, and a merge of `main`; the read commit with `main` merged in, after which `main` moves on; and a merge of `main` whose conflict a driver of the user's settled, with that driver planted.
///
/// Expected behavior:
/// - each exits 0, and its first line names the commit of `main` that the head holds;
/// - the merge by hand names the file that conflicted, and how the hand settled it;
/// - the clean merge prints its own file, the branch that `main` does not hold prints its file, and the author's commit prints its file, each with nothing of `main`'s;
/// - the head that is behind `main` says that nothing was left unread;
/// - the merge by the driver names the file that conflicted, since git's own merge leaves the conflict.
#[test]
fn unread_is_what_the_read_did_not_cover() {
    let (tree, commits) = upstream("land-unread-cases");
    let main = tree.run("git rev-parse HEAD").out.trim().to_owned();
    let read = commits.read.as_str();
    origin(&tree, &format!("switch --quiet --create carried {read}"));
    origin(&tree, "merge --quiet --no-commit main");
    let carried = commit(&tree, "crates/c.rs", "c\n", "carried");
    origin(&tree, "switch --quiet --create side main");
    commit(&tree, "crates/s.rs", "s\n", "side");
    origin(
        &tree,
        &format!("switch --quiet --create titled {}", commits.once),
    );
    let title = "Merge-branch-main-into-work";
    origin(&tree, &format!("merge --quiet --message {title} side"));
    let titled = origin(&tree, "rev-parse HEAD");
    origin(&tree, "switch --quiet main");
    commit(&tree, "crates/later.rs", "later\n", "later");
    pull_main(&tree);
    let first = |head: &str| {
        format!("unread: of `{head}`, beside git's own merge of `{read}` with `{main}`")
    };
    let by_hand = unread(&tree, &commits.by_hand_read, &commits.by_hand, &[]);
    let hand_first = format!(
        "unread: of `{}`, beside git's own merge of `{}` with `{main}`",
        commits.by_hand, commits.by_hand_read
    );
    assert!(
        by_hand.exit == Some(0)
            && by_hand.out.starts_with(&hand_first)
            && by_hand.out.contains("\nconflicted: crates/m.rs\n")
            && by_hand.out.contains("\n-=======\n theirs\n")
            && by_hand.out.ends_with("\n+one\n"),
        "by hand: {}",
        shown(&by_hand)
    );
    for (head, file, why) in [
        (&carried, "crates/c.rs", "a merge's own file"),
        (&titled, "crates/s.rs", "a branch that `main` does not hold"),
        (&commits.own, "crates/b.rs", "the author's commit"),
    ] {
        let said = unread(&tree, read, head, &[]);
        let main_files = ["crates/m.rs", "crates/n.rs", "crates/later.rs"];
        assert!(
            said.exit == Some(0)
                && said.out.starts_with(&first(head))
                && said.out.contains(&format!("+++ b/{file}"))
                && !said.out.contains(NOTHING)
                && main_files.iter().all(|of_main| !said.out.contains(of_main)),
            "{why}: {}",
            shown(&said)
        );
    }
    let behind = unread(&tree, read, &commits.once, &[]);
    assert!(
        behind.exit == Some(0)
            && behind.out.starts_with(&first(&commits.once))
            && behind.out.contains(NOTHING),
        "behind: {}",
        shown(&behind)
    );
    let root = tree.run("pwd").out.trim().to_owned();
    let added = commits.read.clone();
    let (driver, conflicted) = cases(&commits, &added, "").remove(0);
    let variables = plant(&tree, &root, &driver);
    let with = taken(&variables);
    let kept = merged_by(&tree, conflicted, &with);
    let by_driver = unread(&tree, conflicted, &kept, &with);
    assert!(
        by_driver.exit == Some(0) && by_driver.out.contains("\nconflicted: crates/m.rs\n"),
        "{}: {}",
        driver.why,
        shown(&by_driver)
    );
}

/// `unread` takes each commit by its full id, as a record names it, and refuses an id that names no commit itself, with what to pass.
///
/// Scenario: `unread` is asked, for the head merged once, of the read commit by a short id and by its id in capitals; of an annotated tag of the read commit; of the read commit's tree and of a file of it, which the checkout holds; and of an id that names nothing.
///
/// Expected behavior:
/// - each exits 2 and prints nothing on its standard output;
/// - a short id and capitals are refused by the words, which ask for the full id;
/// - the tag, the tree and the file are refused by their kind, with the commit's id to pass;
/// - the id that names nothing is refused with its fetch.
#[test]
fn unread_refuses_an_id_that_names_no_commit() {
    let (tree, commits) = upstream("land-unread-ids");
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
        let said = unread(&tree, &id, &commits.once, &[]);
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
