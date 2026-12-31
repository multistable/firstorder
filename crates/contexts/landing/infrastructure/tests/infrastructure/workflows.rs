// SPDX-License-Identifier: Apache-2.0
//! A workflow's file, read into the value that landing's domain judges, or not read, with why. Every file here is written by hand, with invented names.

use firstorder_landing_infrastructure::workflows::{Unreadable, read};
use landing_domain::workflows::{
    BranchFilter, BranchPattern, CacheAccess, Checkout, FileFilter, Job, JobEnvironment, JobName,
    Start, TokenRights, Workflow,
};
use proptest::prelude::*;

mod bounds;
mod jobs;
mod secrets;
mod starts;
mod steps;
mod yaml;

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
            checkout: Checkout::NotPull,
            calls: false,
        }]
    );
}

/// What the program does not know at the top of a workflow is never passed over.
///
/// Scenario: a workflow with a key that no workflow has, and one with a known key in capitals; a file that holds nothing, and one that holds a remark alone; a workflow with no start, one with no job, and one whose jobs are an empty map, a list, a job of a name that no job has, and a job that says nothing.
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
        (
            "on: push\nPermissions: write-all\njobs: {test: {}}",
            Unreadable::UnknownKey,
        ),
        ("", Unreadable::Missing("on")),
        ("# on: push\n", Unreadable::Missing("on")),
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
