// SPDX-License-Identifier: Apache-2.0
//! What starts a workflow, as its file says it.

use firstorder_landing_infrastructure::workflows::Unreadable;
use landing_domain::workflows::{
    BranchFilter, BranchPattern, CodeStart, FileFilter, OutsiderStart, Start,
};

use super::read_text;

/// Returns what starts the workflow whose file opens with `on` and has one job.
fn starts(on: &str) -> Result<Vec<Start>, Unreadable> {
    read_text(&format!("{on}\njobs: {{test: {{}}}}\n")).map(|workflow| workflow.starts)
}

/// Returns the one start of the workflow whose push has the filters `filters`.
fn pushed(filters: &str) -> Start {
    let starts = starts(&format!("on: {{push: {filters}}}")).unwrap();
    assert_eq!(starts.len(), 1, "{filters}");
    starts[0].clone()
}

/// Returns the patterns `texts`.
fn patterns(texts: &[&str]) -> Vec<BranchPattern> {
    texts
        .iter()
        .map(|text| BranchPattern::read(text).unwrap())
        .collect()
}

/// What starts a workflow is read as one word, as a list of words and as a map.
///
/// Scenario: a push that starts a workflow, said in each of the three forms, with the key `on` bare and in quotes; and a push and a made branch, as a list and as a map.
///
/// Expected behavior:
/// - the starts are the same in each form, and `on` is never taken for a truth value.
#[test]
fn starts_are_read_in_each_form() {
    let push = Start::Push(BranchFilter::Every, FileFilter::Every);
    for on in [
        "on: push",
        "'on': push",
        "on: [push]",
        "on:\n  push:",
        "on: {push: {}}",
    ] {
        assert_eq!(starts(on), Ok(vec![push.clone()]), "{on}");
    }
    for on in ["on: [create, push]", "on:\n  create:\n  push:"] {
        assert_eq!(
            starts(on),
            Ok(vec![Start::BranchMade, push.clone()]),
            "{on}"
        );
    }
}

/// Each start is read as what it is to an agent's branch and to people from outside.
///
/// Scenario: a workflow for each start that the forge's documentation names, but a push.
///
/// Expected behavior:
/// - a pull request and its reviews are a pull, a made branch is one, a deployment and what is told of one are a deployment, a published package, a release, a run by hand and a merge queue are each that one, each start that people from outside have is that one, and the rest are other starts;
/// - a workflow that no push starts has no push among its starts.
#[test]
fn each_start_is_read_as_what_it_is() {
    let pull = Start::Pull(FileFilter::Every);
    for (word, start) in [
        ("pull_request", pull.clone()),
        ("pull_request_review", pull.clone()),
        ("pull_request_review_comment", pull),
        ("create", Start::BranchMade),
        ("pull_request_target", Start::Outsiders(OutsiderStart::Pull)),
        (
            "workflow_run",
            Start::Outsiders(OutsiderStart::RunOfAnother),
        ),
        ("issue_comment", Start::Outsiders(OutsiderStart::Comment)),
        ("issues", Start::Outsiders(OutsiderStart::Issue)),
        ("discussion", Start::Outsiders(OutsiderStart::Discussion)),
        (
            "discussion_comment",
            Start::Outsiders(OutsiderStart::DiscussionComment),
        ),
        ("fork", Start::Outsiders(OutsiderStart::Fork)),
        ("watch", Start::Outsiders(OutsiderStart::Star)),
        ("gollum", Start::Outsiders(OutsiderStart::WikiPage)),
        ("branch_protection_rule", Start::Other),
        ("check_run", Start::Other),
        ("check_suite", Start::Other),
        ("delete", Start::Other),
        ("deployment", Start::OfCode(CodeStart::Deployment)),
        ("deployment_status", Start::OfCode(CodeStart::Deployment)),
        ("image_version", Start::Other),
        ("label", Start::Other),
        ("merge_group", Start::OfCode(CodeStart::Queue)),
        ("milestone", Start::Other),
        ("page_build", Start::Other),
        ("public", Start::Other),
        ("registry_package", Start::OfCode(CodeStart::Package)),
        ("release", Start::OfCode(CodeStart::Release)),
        ("repository_dispatch", Start::Other),
        ("schedule", Start::Other),
        ("status", Start::Other),
        ("workflow_call", Start::Other),
        ("workflow_dispatch", Start::OfCode(CodeStart::ByHand)),
    ] {
        assert_eq!(starts(&format!("on: {word}")), Ok(vec![start]), "{word}");
    }
}

/// The branches that a push is limited to are read as the file writes them.
///
/// Scenario: a push with branches, as a list in its order and as one word; with branches left out; with tags alone, named and left out; and with branches and tags.
///
/// Expected behavior:
/// - the patterns are those of the file, in its order;
/// - tags alone let no branch through, and beside branches they change nothing.
#[test]
fn the_branches_of_a_push_are_read_as_written() {
    for (filters, filter) in [
        (
            "{branches: ['robots/**', '!robots/old', main]}",
            BranchFilter::Only(patterns(&["robots/**", "!robots/old", "main"])),
        ),
        ("{branches: main}", BranchFilter::Only(patterns(&["main"]))),
        (
            "{branches-ignore: ['robots/**']}",
            BranchFilter::AllBut(patterns(&["robots/**"])),
        ),
        ("{tags: ['v*']}", BranchFilter::NoBranch),
        ("{tags-ignore: ['v*']}", BranchFilter::NoBranch),
        (
            "{branches: ['1.10'], tags: ['v*']}",
            BranchFilter::Only(patterns(&["1.10"])),
        ),
    ] {
        assert_eq!(
            pushed(filters),
            Start::Push(filter, FileFilter::Every),
            "{filters}"
        );
    }
}

/// Branches that a file names in no form that is known are never taken for a filter that is.
///
/// Scenario: a push with both lists of branches; with a list that holds a bare `1.10`, which is a number; with a list that holds nothing at all, an empty text, and a map; with tags of no value and an empty list of them; and with a filter that no push has.
///
/// Expected behavior:
/// - each filter is not read, and the push stays a start.
#[test]
fn branches_in_no_known_form_are_not_read() {
    for filters in [
        "{branches: [main], branches-ignore: [old]}",
        "{branches: [main, 1.10]}",
        "{branches: }",
        "{branches: ['']}",
        "{branches: {main: }}",
        "{branches-ignore: }",
        "{tags: }",
        "{tags: []}",
        "{branch: [main]}",
    ] {
        assert_eq!(
            pushed(filters),
            Start::Push(BranchFilter::Unread, FileFilter::Every),
            "{filters}"
        );
    }
}

/// A push and a pull request that are limited to some files are read as limited.
///
/// Scenario: a push and a pull request, each with files named, and each with files left out.
///
/// Expected behavior:
/// - each is narrowed by files, and lets every branch through.
#[test]
fn a_start_limited_to_some_files_is_read_as_narrowed() {
    for files in ["paths: ['src/**']", "paths-ignore: ['docs/**']"] {
        assert_eq!(
            pushed(&format!("{{{files}}}")),
            Start::Push(BranchFilter::Every, FileFilter::Narrowed),
            "{files}"
        );
        assert_eq!(
            starts(&format!("on: {{pull_request: {{{files}}}}}")),
            Ok(vec![Start::Pull(FileFilter::Narrowed)]),
            "{files}"
        );
    }
}

/// A start that the program does not know leaves the workflow unread.
///
/// Scenario: a start of a name that the forge has not documented, alone, beside a push and in a map; no start, an empty list, a number, and a list of one; a push whose filters are a word; and a pull request whose filters are a list, and one with a filter that no pull request has.
///
/// Expected behavior:
/// - the first three are refused as a start that is not known, and the others by their place.
#[test]
fn a_start_that_is_not_known_leaves_the_workflow_unread() {
    for (on, why) in [
        ("on: moonrise", Unreadable::UnknownStart),
        ("on: [push, moonrise]", Unreadable::UnknownStart),
        ("on: {moonrise: }", Unreadable::UnknownStart),
        ("on:", Unreadable::Misshapen("on")),
        ("on: []", Unreadable::Misshapen("on")),
        ("on: 7", Unreadable::Misshapen("on")),
        ("on: [7]", Unreadable::Misshapen("on")),
        ("on: {push: main}", Unreadable::Misshapen("on.push")),
        (
            "on: {pull_request: [main]}",
            Unreadable::Misshapen("on.pull_request"),
        ),
        (
            "on: {pull_request: {branch: [main]}}",
            Unreadable::Misshapen("on.pull_request"),
        ),
    ] {
        assert_eq!(starts(on), Err(why), "{on}");
    }
}
