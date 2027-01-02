// SPDX-License-Identifier: Apache-2.0
//! The forms of YAML that a workflow's file may have, each read as the forge reads it, or refused so that the file is not read.

use std::collections::BTreeSet;

use firstorder_landing_infrastructure::workflows::{Unreadable, read};
use landing_domain::workflows::{BranchFilter, BranchPattern, FileFilter, Secret, Start};

use super::secrets::named;
use super::{job, read_text};

/// Returns the secrets of each job of the workflow whose file is `text`, by the job's name.
fn given(text: &str) -> Vec<(String, BTreeSet<Secret>)> {
    let mut given: Vec<_> = read_text(text)
        .unwrap()
        .jobs
        .into_iter()
        .map(|job| (job.name.as_str().to_owned(), job.secrets))
        .collect();
    given.sort();
    given
}

/// A file that is not one map of YAML is not read.
///
/// Scenario: a text that holds nothing, one that holds a remark alone, one that is no YAML, a list, a word, two documents, tags that are not YAML's own, on a value and on a key, and bytes that are no text. Then a map that holds the greatest whole number of 64 bits, the least, one past each of these, and a number of 41 digits; a whole number in base 16, in base 8 and in base 2 that 128 bits do not hold, and one in base 16 that 64 bits do not and 128 do; two that are not finite; and a key that is nothing, one that is a list and one that is a map.
///
/// Expected behavior:
/// - a map that holds one of the two numbers of 64 bits is read, and so is one that holds a number that 128 bits do not hold, in another base than ten, as its text;
/// - each of the others is refused as no map.
#[test]
fn a_file_that_is_not_one_map_is_not_read() {
    let whole = "on: push\njobs: {test: {}}\n";
    let with = |env: &str| format!("env: {{{env}}}\n{whole}");
    assert!(read_text(whole).is_ok());
    let (sixteen, eight, two) = ("f".repeat(33), "7".repeat(44), "1".repeat(129));
    for number in [
        "18446744073709551615",
        "-9223372036854775808",
        &format!("0x{sixteen}"),
        &format!("0o{eight}"),
        &format!("0b{two}"),
    ] {
        assert!(
            read_text(&with(&format!("A: {number}"))).is_ok(),
            "{number}"
        );
    }
    for text in [
        String::new(),
        "# on: push\n".to_owned(),
        "on: [push".to_owned(),
        "- on: push".to_owned(),
        "push".to_owned(),
        format!("{whole}---\n{whole}"),
        "on: !mine push\njobs: {test: {}}\n".to_owned(),
        "!mine on: push\njobs: {test: {}}\n".to_owned(),
        with("A: 18446744073709551616"),
        with("A: -9223372036854775809"),
        with("A: 0x1ffffffffffffffff"),
        with("A: 10000000000000000000000000000000000000000"),
        with("A: .inf"),
        with("A: .nan"),
        with("~: a"),
        with("[a]: b"),
        with("{a: b}: c"),
    ] {
        assert_eq!(read_text(&text), Err(Unreadable::NoMap), "{text}");
    }
    let path = ".github/workflows/build.yml".parse().unwrap();
    assert_eq!(read(path, b"on: \xff\xfe"), Err(Unreadable::NoMap));
}

/// A file that holds a letter at which one version of YAML ends a line, and another does not, is not read.
///
/// Scenario: a file with each of U+0085, U+2028 and U+2029, as it is, in a remark with a variable after it that reads a secret, and in a script of several lines; and a script that holds each of them by its escape.
///
/// Expected behavior:
/// - each of the first six is refused as no map, so that what follows the letter is never taken for a remark;
/// - each of the others is read.
#[test]
fn a_letter_that_ends_a_line_in_one_yaml_alone_leaves_the_file_unread() {
    for (letter, escape) in [('\u{85}', "\\N"), ('\u{2028}', "\\L"), ('\u{2029}', "\\P")] {
        let remark = format!(
            "on: push\n# a remark{letter}env: {{A: '${{{{ secrets.KEY }}}}'}}\njobs: {{test: {{}}}}\n"
        );
        assert_eq!(read_text(&remark), Err(Unreadable::NoMap), "{letter:?}");
        let script =
            format!("    steps:\n      - run: |\n          make{letter}          deploy\n");
        assert_eq!(job(&script), Err(Unreadable::NoMap), "{letter:?}");
        let escaped = format!("    steps: [{{run: \"make{escape}deploy\"}}]\n");
        assert!(job(&escaped).is_ok(), "{escape}");
    }
}

/// The byte-order mark is passed over at the head of a file, and leaves the file unread anywhere else.
///
/// Scenario: a file with the mark at its head; with two of them there; before its second key; in a remark; and in a script.
///
/// Expected behavior:
/// - the first is read as the same file without the mark;
/// - each of the others is refused as no map.
#[test]
fn a_byte_order_mark_is_passed_over_at_the_head_alone() {
    let whole = "on: push\njobs: {test: {}}\n";
    assert_eq!(read_text(&format!("\u{feff}{whole}")), read_text(whole));
    for text in [
        format!("\u{feff}\u{feff}{whole}"),
        "on: push\n\u{feff}jobs: {test: {}}\n".to_owned(),
        format!("# a \u{feff}remark\n{whole}"),
        "on: push\njobs: {test: {steps: [{run: 'a \u{feff}b'}]}}\n".to_owned(),
    ] {
        assert_eq!(read_text(&text), Err(Unreadable::NoMap), "{text:?}");
    }
}

/// A key that a map gives twice leaves the file unread, whatever the case of its letters.
///
/// Scenario: a file that gives a key twice at its top, in a job, in a job's variables and in a step's, as a job's name, and by an alias; and one that gives a key of a job's variables, a job's name and a right in two cases of letters. Then one that gives a key of a job's variables as a number and as text, and one that gives it as text and as base 64.
///
/// Expected behavior:
/// - each is refused as no map, so that neither of the two is picked, and no secret that one of them reads goes unsaid.
#[test]
fn a_key_given_twice_leaves_the_file_unread() {
    for text in [
        "on: push\njobs: {test: {}}\non: pull_request\n",
        "on: push\njobs: {test: {permissions: {}, permissions: write-all}}\n",
        "on: push\njobs: {test: {env: {KEY: a, KEY: b}}}\n",
        "on: push\njobs: {test: {steps: [{env: {KEY: a, KEY: b}}]}}\n",
        "on: push\njobs: {test: {}, test: {}}\n",
        "on: push\njobs: {test: {env: {&a KEY: a, *a : b}}}\n",
        "on: push\njobs: {test: {env: {KEY: a, key: b}}}\n",
        "on: push\njobs: {test: {}, Test: {}}\n",
        "on: push\njobs: {test: {permissions: {contents: read, Contents: write}}}\n",
        "on: push\njobs: {test: {env: {7: '${{ secrets.KEY }}', '7': a}}}\n",
        "on: push\njobs: {test: {env: {KEY: '${{ secrets.KEY }}', !!binary S0VZ: a}}}\n",
    ] {
        assert_eq!(read_text(text), Err(Unreadable::NoMap), "{text}");
    }
}

/// A map that is merged into another leaves the file unread, since the forge documents no such merge.
///
/// Scenario: a job, a job's variables and a step into which a map that an anchor names is merged, the last by the tag that YAML has for it.
///
/// Expected behavior:
/// - each is refused as no map, so that no secret of the merged map goes unsaid.
#[test]
fn a_merged_map_leaves_the_file_unread() {
    let shared = "on: push\nenv: &a {A: '${{ secrets.KEY }}'}\n";
    for jobs in [
        "{test: {<<: *a}}",
        "{test: {env: {<<: *a}}}",
        "{test: {steps: [{env: {!!merge <<: *a}}]}}",
    ] {
        let text = format!("{shared}jobs: {jobs}\n");
        assert_eq!(read_text(&text), Err(Unreadable::NoMap), "{text}");
    }
}

/// An alias stands for what its anchor names, as the forge reads it: what the last anchor of that name before it names.
///
/// Scenario: a workflow whose jobs' variables are given an anchor `a` twice, with a job after each that takes them by an alias; one whose job is another's by an alias; and one whose push names its branches by an alias. Then an alias with no anchor, one before its anchor, and one inside what it names.
///
/// Expected behavior:
/// - each job that takes the variables has the secret of the anchor last given before it, and no other;
/// - the job that is another's has its secret, and the push its branches;
/// - each of the last three is refused as no map.
#[test]
fn an_alias_stands_for_what_its_anchor_last_named() {
    let text = "\
on: push
jobs:
  a: {env: &a {A: '${{ secrets.OLD_KEY }}'}}
  b: {steps: [{env: *a}]}
  c: {env: &a {A: '${{ secrets.NEW_KEY }}'}}
  d: {steps: [{env: *a}]}
";
    assert_eq!(
        given(text),
        [
            ("a".to_owned(), named(&["OLD_KEY"])),
            ("b".to_owned(), named(&["OLD_KEY"])),
            ("c".to_owned(), named(&["NEW_KEY"])),
            ("d".to_owned(), named(&["NEW_KEY"])),
        ]
    );
    let text = "on: push\njobs: {a: &a {steps: [{run: '${{ secrets.KEY }}'}]}, b: *a}\n";
    assert_eq!(
        given(text),
        [
            ("a".to_owned(), named(&["KEY"])),
            ("b".to_owned(), named(&["KEY"])),
        ]
    );
    let text = "on: {push: {branches: &b [main]}, pull_request: {branches: *b}}\njobs: {a: {}}\n";
    let main = BranchPattern::read("main").unwrap();
    assert_eq!(
        read_text(text).unwrap().starts,
        [
            Start::Push(BranchFilter::Only(vec![main]), FileFilter::Every),
            Start::Pull(FileFilter::Every),
        ]
    );
    for env in ["*a", "{A: *a, B: &a b}", "&a {A: *a}"] {
        let text = format!("on: push\nenv: {env}\njobs: {{test: {{}}}}\n");
        assert_eq!(read_text(&text), Err(Unreadable::NoMap), "{text}");
    }
}

/// A tag of YAML's own hides nothing of what it stands on.
///
/// Scenario: a push whose one branch is `1.10`, said to be text; and a job whose script is given as base 64, which holds the secret `KEY`.
///
/// Expected behavior:
/// - the branch is read as it is written;
/// - the job is given `KEY`.
#[test]
fn a_tag_of_yamls_own_hides_nothing() {
    let text = "on: {push: {branches: [!!str 1.10]}}\njobs: {test: {}}\n";
    let branch = BranchPattern::read("1.10").unwrap();
    assert_eq!(
        read_text(text).unwrap().starts,
        [Start::Push(
            BranchFilter::Only(vec![branch]),
            FileFilter::Every
        )]
    );
    let hidden = "    steps: [{run: !!binary JHt7IHNlY3JldHMuS0VZIH19}]\n";
    assert_eq!(job(hidden).unwrap().secrets, named(&["KEY"]));
}
