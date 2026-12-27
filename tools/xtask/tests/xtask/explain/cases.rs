// SPDX-License-Identifier: Apache-2.0
//! The cases of the judged rules, beside the tree that they stand in: the files of their folder, the functions of each file, and the commits of `main`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use super::judged::{Case, Cases, below, list};

/// Returns the functions that a Rust file opens, each by the name that a unit gives it: one at the first column by its own, as `run`, and one in an `impl` that opens there after the type, as `Answer::of`. It reads lines, and not Rust: a type whose parameters hold a space is not read by its name.
fn functions(text: &str) -> BTreeSet<String> {
    let mut functions = BTreeSet::new();
    let mut of = None;
    for line in text.lines() {
        if line == "}" {
            of = None;
        } else if line.starts_with("impl ") || line.starts_with("impl<") {
            let named = line.trim_end_matches(" {").rsplit(' ').next();
            of = named.and_then(|named| named.split('<').next());
        }
        let opens = of.map_or(Some(line), |_| line.strip_prefix("    "));
        let Some((before, after)) = opens.and_then(|line| line.split_once("fn ")) else {
            continue;
        };
        let marks =
            |word: &str| word.starts_with("pub") || ["async", "const", "unsafe"].contains(&word);
        if !before.starts_with(' ') && before.split_whitespace().all(marks) {
            let name = after.split(['(', '<']).next().unwrap_or(after);
            functions.insert(of.map_or(name.to_owned(), |of| format!("{of}::{name}")));
        }
    }
    functions
}

/// Returns what is wrong between the cases and the tree, each as a sentence, where `files` are the files below their `folder`, `read` gives the text of one, and `holds` whether a commit is one of `main` that holds a page.
fn faults(
    folder: &str,
    cases: &[Case],
    files: &[String],
    read: impl Fn(&str) -> Option<String>,
    holds: impl Fn(&str, &str) -> bool,
) -> Vec<String> {
    let mut left: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    left.remove(&*format!("{folder}/cases.toml"));
    let mut faults = Vec::new();
    for case in cases {
        let unit = &case.unit;
        let (file, function) = unit
            .split_once("::")
            .map_or((&**unit, None), |(file, function)| (file, Some(function)));
        let path = format!("{folder}/{file}");
        left.remove(&*path);
        let opened = functions(&read(&path).unwrap_or_default());
        if function.is_some_and(|function| !opened.contains(function)) {
            faults.push(format!(
                "`{unit}` is not named as perch names it, by its type and its name: its file opens {opened:?}"
            ));
        }
        let page = case
            .page
            .as_deref()
            .and_then(|page| page.split_once(" at "));
        if let Some((page, commit)) = page.filter(|(page, commit)| !holds(commit, page)) {
            faults.push(format!(
                "`{unit}` states `{page}` at `{commit}`, which is no commit of `main` that holds it"
            ));
        }
    }
    let left = left.into_iter();
    faults.extend(
        left.map(|file| format!("`{file}` is named by no case, so no label is asked of it")),
    );
    faults
}

/// The cases of each judged rule are the tree's: each file is a case's, each function is named as perch names it, and each page is one that `main` held.
///
/// Scenario: the cases of each judged rule of this repository's list, beside the files of its folder, and the commits of `origin/main` as git has them.
///
/// Expected behavior:
/// - none has a fault, so a case file that no entry lists, a function named without its type or with another, and a page at a commit that is none of `main`'s would each fail here.
#[test]
fn the_cases_of_each_judged_rule_are_the_tree_s() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |path: &str| fs::read_to_string(root.join(path)).ok();
    let git = |words: &[&str]| {
        let ended = Command::new("git").args(words).current_dir(&root).output();
        ended.unwrap().status.success()
    };
    let holds = |commit: &str, page: &str| {
        git(&["merge-base", "--is-ancestor", commit, "origin/main"])
            && git(&["cat-file", "-e", &format!("{commit}:{page}")])
    };
    let judged = list()
        .into_iter()
        .filter(|(_, entry)| entry.get("judged").is_some());

    for (id, _) in judged {
        let folder = format!("tools/semantic/{id}");
        let cases = read(&format!("{folder}/cases.toml")).unwrap();
        let cases: Cases = toml::from_str(&cases).unwrap();
        let files = below(&root, &folder);
        let found = faults(&folder, &cases.case, &files, read, holds);
        assert_eq!(found, Vec::<String>::new(), "{id}");
    }
}

/// Each way in which cases can part from the tree is found, and found alone.
///
/// Scenario: a rule's folder with three case files: one with a function of its own and one of the type `A`, one with a method of a trait for `B` and an async function that is public, and one that is judged whole, by a page at a commit; which have no fault. Then one thing changed at a time: a file that no case names, beside the others and in a folder below; a method named without its type, and with another type; a function named with a type, one that stands inside a method, and one that a comment alone names; and the page at a commit that `main` does not have, and at one that has no such page.
///
/// Expected behavior:
/// - the first has no fault;
/// - each other has its own and no more, which names the file or the unit.
#[test]
fn a_planted_case_that_parts_from_the_tree_is_found() {
    let units = [
        "a.rs::run",
        "a.rs::A::of",
        "b.rs::B::to",
        "b.rs::go",
        "c.rs",
    ];
    let trees = BTreeMap::from([
        (
            "t/a.rs",
            "impl<T> A<T> {\n    pub(crate) fn of<R>() {\n        fn no() {}\n    }\n}\n// A fn none() {}\nfn run() {}\n",
        ),
        (
            "t/b.rs",
            "impl To for B {\n    fn to() {}\n}\npub async fn go() {}\n",
        ),
    ]);
    let found = |units: &[&str], more: &str, page: &str| {
        let case = |unit: &&str| {
            let whole = !unit.contains("::");
            let page = whole.then(|| format!("page = \"{page}\"\n"));
            format!(
                "[[case]]\nunit = \"{unit}\"\nexpect = \"holds\"\nfrom = \"x\"\nwhy = \"x\"\n{}",
                page.unwrap_or_default()
            )
        };
        let cases: Cases = toml::from_str(&units.iter().map(case).collect::<String>()).unwrap();
        let files = ["t/cases.toml", "t/a.rs", "t/b.rs", "t/c.rs", more].map(str::to_owned);
        let read = |path: &str| trees.get(path).map(|text| (*text).to_owned());
        let holds = |commit: &str, page: &str| (commit, page) == ("1", "p.md");
        faults("t", &cases.case, &files, read, holds)
    };
    let unlisted = |file: &str| {
        [format!(
            "`{file}` is named by no case, so no label is asked of it"
        )]
    };
    let named = |unit: &str| {
        let mut units = units;
        units[1] = unit;
        found(&units, "t/a.rs", "p.md at 1")
    };
    let misnamed = |unit: &str| {
        [format!(
            "`{unit}` is not named as perch names it, by its type and its name: its file opens {{\"A::of\", \"run\"}}"
        )]
    };

    assert_eq!(found(&units, "t/a.rs", "p.md at 1"), Vec::<String>::new());
    assert_eq!(found(&units, "t/d.rs", "p.md at 1"), unlisted("t/d.rs"));
    assert_eq!(found(&units, "t/e/a.rs", "p.md at 1"), unlisted("t/e/a.rs"));
    for unit in [
        "a.rs::of",
        "a.rs::B::of",
        "a.rs::A::run",
        "a.rs::A::no",
        "a.rs::none",
    ] {
        assert_eq!(named(unit), misnamed(unit));
    }
    let says = |page: &str, commit: &str| {
        [format!(
            "`c.rs` states `{page}` at `{commit}`, which is no commit of `main` that holds it"
        )]
    };
    assert_eq!(found(&units, "t/a.rs", "p.md at 2"), says("p.md", "2"));
    assert_eq!(found(&units, "t/a.rs", "q.md at 1"), says("q.md", "1"));
}
