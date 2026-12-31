// SPDX-License-Identifier: Apache-2.0
//! A workflow's file, read into the value that landing's domain judges, or not read, with why. Every file here is written by hand, with invented names.

use std::fmt::Write as _;

use firstorder_landing_infrastructure::workflows::{LONGEST, Unreadable, read};
use landing_domain::workflows::{
    BranchFilter, BranchPattern, CacheAccess, FileFilter, Job, JobEnvironment, JobName, Start,
    TokenRights, Workflow,
};
use proptest::prelude::*;

mod jobs;
mod secrets;
mod starts;

/// Reads the file whose text is `text`, at a path of its own.
fn read_text(text: &str) -> Result<Workflow, Unreadable> {
    read(
        ".github/workflows/build.yml".parse().unwrap(),
        text.as_bytes(),
    )
}

/// Returns the one job of a workflow that every pull request starts, where the job's own lines are `lines`, each with four spaces before it.
fn job(lines: &str) -> Result<Job, Unreadable> {
    read_text(&format!("on: pull_request\njobs:\n  test:\n{lines}")).map(|workflow| {
        assert_eq!(workflow.jobs.len(), 1);
        workflow.jobs[0].clone()
    })
}

/// A workflow is read whole: its path, its starts, its token, its cache and its jobs.
///
/// Scenario: a file whose workflow is started by a pull request and by a push to `main`, says that its token may read and that its cache may not be filled, and has one job, which says nothing of its own.
///
/// Expected behavior:
/// - each is in the value as the file says it, and what the job leaves unsaid is not said.
#[test]
fn a_workflow_is_read_whole() {
    let text = "\
name: Build
on:
  pull_request:
  push:
    branches: [main]
permissions:
  contents: read
cache-mode: read
jobs:
  test:
    runs-on: any
    steps:
      - run: make test
";

    let workflow = read_text(text).unwrap();

    let main = BranchPattern::read("main").unwrap();
    assert_eq!(workflow.path.as_str(), ".github/workflows/build.yml");
    assert_eq!(
        workflow.starts,
        [
            Start::Pull(FileFilter::Every),
            Start::Push(BranchFilter::Only(vec![main]), FileFilter::Every),
        ]
    );
    assert_eq!(workflow.token, TokenRights::Stated { writes: [].into() });
    assert_eq!(workflow.cache, CacheAccess::NotFilled);
    assert_eq!(
        workflow.jobs,
        [Job {
            name: JobName::read("test").unwrap(),
            token: TokenRights::NotSaid,
            cache: CacheAccess::NotSaid,
            environment: JobEnvironment::NotSaid,
            secrets: [].into(),
            takes_pull: false,
            calls: false,
        }]
    );
}

/// A file that is not one map of YAML is not read.
///
/// Scenario: a text that is no YAML, a list, a word, two documents, a key given twice at the top and one given twice in a job, a map merged into another, a tag of its own, and bytes that are no text.
///
/// Expected behavior:
/// - each is refused as no map.
#[test]
fn a_file_that_is_not_one_map_is_not_read() {
    let whole = "on: push\njobs: {test: {}}\n";
    for text in [
        "on: [push".to_owned(),
        "- on: push".to_owned(),
        "push".to_owned(),
        format!("{whole}---\n{whole}"),
        format!("{whole}on: pull_request\n"),
        "on: push\njobs: {test: {env: {}, env: {}}}\n".to_owned(),
        "on: push\njobs: {test: &a {}, more: {<<: *a}}\n".to_owned(),
        "on: !mine push\njobs: {test: {}}\n".to_owned(),
    ] {
        assert_eq!(read_text(&text), Err(Unreadable::NoMap), "{text}");
    }
    let path = ".github/workflows/build.yml".parse().unwrap();
    assert_eq!(read(path, b"on: \xff\xfe"), Err(Unreadable::NoMap));
}

/// A file that would keep the program busy is not read.
///
/// Scenario: a file one byte longer than the longest; one that repeats a text of 100,000 letters by 90 aliases, fewer than the YAML reader refuses by their count; one that repeats a letter by 1,000 aliases of one anchor; one of nine lists, each but the first of nine aliases of the one before; one whose map holds itself; and one that lists 101,000 names.
///
/// Expected behavior:
/// - the first is refused for its length;
/// - each of the others is refused as no map within the program's limits, and the first of them is read where it has 9 aliases.
#[test]
fn a_file_that_would_keep_the_program_busy_is_not_read() {
    let long = format!("on: push\n#{}", "x".repeat(LONGEST - 9));
    assert_eq!(read_text(&long), Err(Unreadable::TooLong));

    let repeated = |letters: usize, aliases: usize| {
        format!(
            "on: push\nenv: {{a: &a {}, b: [{}]}}\njobs: {{test: {{}}}}\n",
            "x".repeat(letters),
            "*a,".repeat(aliases)
        )
    };
    assert!(read_text(&repeated(100_000, 9)).is_ok());
    let text = repeated(100_000, 90);
    let aliases = repeated(1, 1_000);
    let mut lists = String::from("on: push\njobs: {test: {}}\nenv:\n  l0: &l0 [x]\n");
    for level in 1..9 {
        let before = format!("*l{},", level - 1).repeat(9);
        writeln!(lists, "  l{level}: &l{level} [{before}]").unwrap();
    }
    let itself = "on: push\njobs: {test: {}}\nenv: &a {b: *a}\n".to_owned();
    let names = "one,".repeat(101_000);
    let names = format!("on: push\njobs: {{test: {{}}}}\nenv: [{names}]\n");
    for text in [text, aliases, lists, itself, names] {
        assert!(text.len() <= LONGEST);
        assert_eq!(read_text(&text), Err(Unreadable::NoMap));
    }
}

/// A file that holds one secret's name as often as it can is read in its time, and the name is kept once.
///
/// Scenario: a file of nearly the longest length, whose one script reads the secret `KEY` again and again.
///
/// Expected behavior:
/// - the job is given one secret.
#[test]
fn a_name_given_again_and_again_is_kept_once() {
    let reads = "${{secrets.KEY}}".repeat(32_000);
    let job = job(&format!("    steps: [{{run: '{reads}'}}]\n")).unwrap();

    assert_eq!(job.secrets, secrets::named(&["KEY"]));
}

/// What the program does not know at the top of a workflow is never passed over.
///
/// Scenario: a workflow with a key that no workflow has, one with no start, one with no job, and one whose jobs are an empty map, a list, and a job of a name that no job has.
///
/// Expected behavior:
/// - each is refused, by its place where it has one.
#[test]
fn what_is_not_known_at_the_top_is_not_passed_over() {
    for (text, why) in [
        (
            "on: push\npermission: {}\njobs: {test: {}}",
            Unreadable::UnknownKey,
        ),
        ("jobs: {test: {}}", Unreadable::Missing("on")),
        ("on: push", Unreadable::Missing("jobs")),
        ("on: push\njobs: {}", Unreadable::Misshapen("jobs")),
        ("on: push\njobs: [test]", Unreadable::Misshapen("jobs")),
        (
            "on: push\njobs: {1: {}}",
            Unreadable::Misshapen("jobs.<job>"),
        ),
        (
            "on: push\njobs: {test: }",
            Unreadable::Misshapen("jobs.<job>"),
        ),
    ] {
        assert_eq!(read_text(text), Err(why), "{text}");
    }
}

/// Why a file did not read is one sentence, which quotes nothing of the file.
///
/// Scenario: each reason, said.
///
/// Expected behavior:
/// - each is the sentence of its case.
#[test]
fn why_a_file_did_not_read_is_one_sentence() {
    for (why, sentence) in [
        (
            Unreadable::TooLong,
            "The workflow's file is longer than 524288 bytes.",
        ),
        (
            Unreadable::NoMap,
            "The workflow's file is not one map of YAML that the program reads within its limits.",
        ),
        (
            Unreadable::UnknownKey,
            "The workflow has a key at its top that the program does not know.",
        ),
        (
            Unreadable::UnknownStart,
            "Something that the program does not know starts the workflow.",
        ),
        (
            Unreadable::Missing("jobs"),
            "The workflow's `jobs` is missing.",
        ),
        (
            Unreadable::Misshapen("on.push"),
            "The workflow's `on.push` is not of a form that the program reads.",
        ),
    ] {
        assert_eq!(why.to_string(), sentence);
    }
}

proptest! {
    /// No file makes the reader panic.
    ///
    /// Scenario: files of any bytes; and files made of the parts that a workflow has, in any order.
    ///
    /// Expected behavior:
    /// - each is read or refused.
    #[test]
    fn no_file_makes_the_reader_panic(
        bytes in prop::collection::vec(any::<u8>(), 0..200),
        parts in prop::collection::vec(prop::sample::select(vec![
            "on: ", "push", "jobs:", "\n", "  ", "test:", "- ", "{", "}", "[", "]", "&a ", "*a", "'", "${{", "}}",
            "secrets", ".", "KEY", "['", "']", "branches: ", "permissions: ", "uses: ", "with: ", "ref: ", "é",
        ]), 0..40),
    ) {
        let _ = read(".github/workflows/build.yml".parse().unwrap(), &bytes);
        let _ = read_text(&parts.concat());
        let _ = job(&format!("    steps: [{{run: \"{}\"}}]\n", parts.concat()));
    }
}
