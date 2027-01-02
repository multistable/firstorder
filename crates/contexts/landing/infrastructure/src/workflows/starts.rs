// SPDX-License-Identifier: Apache-2.0
//! What starts a workflow, read from its `on`: one word, a list of words, or a map from each word to its filters.

use landing_domain::workflows::{
    BranchFilter, BranchPattern, CodeStart, FileFilter, OutsiderStart, Start,
};
use serde_json::{Map, Value};

use super::{Unreadable, each_of};

/// The filters that a push may have. One of another name may narrow its branches in a way that the program does not know.
const PUSH_FILTERS: [&str; 6] = [
    "branches",
    "branches-ignore",
    "tags",
    "tags-ignore",
    "paths",
    "paths-ignore",
];

/// The filters that a pull request may have.
const PULL_FILTERS: [&str; 5] = [
    "types",
    "branches",
    "branches-ignore",
    "paths",
    "paths-ignore",
];

/// Returns what starts a workflow whose `on` is `on`.
///
/// # Errors
///
/// [`Unreadable::Misshapen`] where it is of another form, or names nothing; [`Unreadable::UnknownStart`] where it names what the program does not know.
pub(super) fn read(on: &Value) -> Result<Vec<Start>, Unreadable> {
    let misshapen = Unreadable::Misshapen("on");
    let starts: Vec<Start> = match on {
        Value::String(word) => vec![start(word, &Value::Null)?],
        Value::Array(words) => words
            .iter()
            .map(|word| start(word.as_str().ok_or(misshapen)?, &Value::Null))
            .collect::<Result<_, _>>()?,
        Value::Object(starts) => starts
            .iter()
            .map(|(word, filters)| start(word, filters))
            .collect::<Result<_, _>>()?,
        Value::Null | Value::Bool(_) | Value::Number(_) => return Err(misshapen),
    };
    if starts.is_empty() {
        return Err(misshapen);
    }
    Ok(starts)
}

/// Returns the start that GitHub names `word`, whose filters are `filters`.
fn start(word: &str, filters: &Value) -> Result<Start, Unreadable> {
    Ok(match word {
        "push" => {
            let filters = map(filters, "on.push")?;
            Start::Push(
                filters.map_or(BranchFilter::Every, branches),
                files(filters),
            )
        }
        "pull_request" => {
            let filters = map(filters, "on.pull_request")?;
            if filters.is_some_and(|filters| !each_of(filters, &PULL_FILTERS)) {
                return Err(Unreadable::Misshapen("on.pull_request"));
            }
            Start::Pull(files(filters))
        }
        "pull_request_review" | "pull_request_review_comment" => Start::Pull(FileFilter::Every),
        "create" => Start::BranchMade,
        "pull_request_target" => Start::Outsiders(OutsiderStart::Pull),
        "workflow_run" => Start::Outsiders(OutsiderStart::RunOfAnother),
        "issue_comment" => Start::Outsiders(OutsiderStart::Comment),
        "issues" => Start::Outsiders(OutsiderStart::Issue),
        "discussion" => Start::Outsiders(OutsiderStart::Discussion),
        "discussion_comment" => Start::Outsiders(OutsiderStart::DiscussionComment),
        "fork" => Start::Outsiders(OutsiderStart::Fork),
        "watch" => Start::Outsiders(OutsiderStart::Star),
        "gollum" => Start::Outsiders(OutsiderStart::WikiPage),
        "deployment" | "deployment_status" => Start::OfCode(CodeStart::Deployment),
        "registry_package" => Start::OfCode(CodeStart::Package),
        "release" => Start::OfCode(CodeStart::Release),
        "workflow_dispatch" => Start::OfCode(CodeStart::ByHand),
        "merge_group" => Start::OfCode(CodeStart::Queue),
        "branch_protection_rule"
        | "check_run"
        | "check_suite"
        | "delete"
        | "image_version"
        | "label"
        | "milestone"
        | "page_build"
        | "public"
        | "repository_dispatch"
        | "schedule"
        | "status"
        | "workflow_call" => Start::Other,
        _ => return Err(Unreadable::UnknownStart),
    })
}

/// Returns the filters at `place`, none where nothing is said there.
fn map<'a>(
    filters: &'a Value,
    place: &'static str,
) -> Result<Option<&'a Map<String, Value>>, Unreadable> {
    match filters {
        Value::Null => Ok(None),
        Value::Object(filters) => Ok(Some(filters)),
        Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Err(Unreadable::Misshapen(place))
        }
    }
}

/// Returns whether `filters` narrow a start by the files that are changed.
fn files(filters: Option<&Map<String, Value>>) -> FileFilter {
    let named = filters.is_some_and(|filters| {
        filters.contains_key("paths") || filters.contains_key("paths-ignore")
    });
    if named {
        FileFilter::Narrowed
    } else {
        FileFilter::Every
    }
}

/// Returns the branches that a push's `filters` let through. Two lists of branches at once, which GitHub refuses, are not read, and neither is a list that holds anything but text.
fn branches(filters: &Map<String, Value>) -> BranchFilter {
    if !each_of(filters, &PUSH_FILTERS) {
        return BranchFilter::Unread;
    }
    let named = |name| filters.get(name).map(patterns);
    match (named("branches"), named("branches-ignore")) {
        (Some(Some(only)), None) => BranchFilter::Only(only),
        (None, Some(Some(but))) => BranchFilter::AllBut(but),
        (None, None) => match (named("tags"), named("tags-ignore")) {
            (None, None) => BranchFilter::Every,
            (Some(Some(tags)), None) | (None, Some(Some(tags))) if !tags.is_empty() => {
                BranchFilter::NoBranch
            }
            _ => BranchFilter::Unread,
        },
        _ => BranchFilter::Unread,
    }
}

/// Returns the patterns that `named` lists, or none where one is no text. A bare `1.10` is a number, and what name GitHub makes of it is not known.
fn patterns(named: &Value) -> Option<Vec<BranchPattern>> {
    match named {
        Value::String(one) => Some(vec![BranchPattern::read(one)?]),
        Value::Array(several) => several
            .iter()
            .map(|one| BranchPattern::read(one.as_str()?))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Object(_) => None,
    }
}
