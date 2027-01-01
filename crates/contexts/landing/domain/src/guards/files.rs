// SPDX-License-Identifier: Apache-2.0
//! What is told of a repository's workflows among its guards: each warning of them, as law 21 of landing's page gives it, at the level that law 37 gives it.

use std::collections::BTreeSet;

use wire::LineLevel;
use wire::landing::{BranchName, Commit, GuardLine, RepositoryName};

use crate::workflows::{OutsiderStart, Warned, Warning, Warnings, Workflows, Writes, warnings};

/// The one right to write that an agent's own session holds too, by its name: a workflow that gives it to an agent's branch gives that branch nothing new.
const HELD: &str = "contents";

/// How many characters of a commit a person is told it by.
const SHORT: usize = 7;

/// Returns what is told of `workflows`, those of `repository` at `commit`, where an agent's branch is `branch`, one line at least. That they are well is told only where nothing else is.
pub(super) fn told(
    workflows: &Workflows,
    repository: &RepositoryName,
    commit: &Commit,
    branch: &BranchName,
) -> Vec<GuardLine> {
    let count = match workflows {
        Workflows::NotRead => 0,
        Workflows::Read(all) => all.len(),
    };
    let (warned, not_judged) = match warnings(workflows, branch) {
        Warnings::NotRead => return vec![not_shown(repository)],
        Warnings::Given {
            warnings,
            not_judged,
        } => (warnings, not_judged),
    };
    let mut told: Vec<GuardLine> = warned.iter().filter_map(line).collect();
    told.extend(not_judged.iter().map(|one| GuardLine {
        level: LineLevel::NotKnown,
        says: one.words(),
        mend: None,
    }));
    if told.is_empty() {
        told.push(well(repository, commit, count, &warned));
    }
    told
}

/// Returns the line that tells `warned`, or none where it is no more than an agent has without the workflow, or is counted where all is well.
fn line(warned: &Warned) -> Option<GuardLine> {
    let level = level(&warned.warning)?;
    let words = warned.words();
    Some(GuardLine {
        level,
        says: format!("{} {}", words.found, words.lets),
        mend: Some(words.mend.to_owned()),
    })
}

/// Returns how what `warning` says stands: warned of where the file shows the risk, and not known where what decides it was not read; none where it is no line of its own.
fn level(warning: &Warning) -> Option<LineLevel> {
    match warning {
        Warning::OutsidersStart(_) => None,
        Warning::TokenWrites(Writes::These(rights)) => {
            let new = rights.iter().any(|right| right.as_str() != HELD);
            new.then_some(LineLevel::Warn)
        }
        Warning::OutsidersCode(_)
        | Warning::TokenWrites(Writes::Everything)
        | Warning::SecretReached(_)
        | Warning::CacheFilled(_) => Some(LineLevel::Warn),
        Warning::TokenNotSaid
        | Warning::SecretHandedOn(_)
        | Warning::EnvironmentNotRead {
            environment: _,
            secrets: _,
        } => Some(LineLevel::NotKnown),
    }
}

/// Returns the line that says that the workflows of `repository` were not shown.
fn not_shown(repository: &RepositoryName) -> GuardLine {
    GuardLine {
        level: LineLevel::NotKnown,
        says: format!(
            "What the workflows of `{repository}` give to an agent's branch is not known: GitHub did not show them. This is no sign that all is well."
        ),
        mend: Some("Ask with a token that may read the repository's contents, or look at each file of `.github/workflows`.".to_owned()),
    }
}

/// Returns the line that says that the `count` workflows of `repository`, as they stand at `commit`, gave no line of their own, and how many of them people who may not write to the repository can start, as `warned` says.
fn well(
    repository: &RepositoryName,
    commit: &Commit,
    count: usize,
    warned: &[Warned],
) -> GuardLine {
    let commit = commit.as_str();
    let commit = commit.get(..SHORT).unwrap_or(commit);
    let mut says = vec![match count {
        0 => format!("`{repository}` has no workflow, at commit `{commit}`."),
        1 => format!("The one workflow of `{repository}`, at commit `{commit}`, gave no warning."),
        count => {
            format!(
                "The {count} workflows of `{repository}`, at commit `{commit}`, gave no warning."
            )
        }
    }];
    let starts = || {
        warned.iter().filter_map(|warned| match &warned.warning {
            Warning::OutsidersStart(starts) => Some(starts),
            Warning::OutsidersCode(_)
            | Warning::TokenWrites(_)
            | Warning::TokenNotSaid
            | Warning::SecretReached(_)
            | Warning::SecretHandedOn(_)
            | Warning::EnvironmentNotRead {
                environment: _,
                secrets: _,
            }
            | Warning::CacheFilled(_) => None,
        })
    };
    let open = starts().filter(|starts| opened(starts)).count();
    let unsure = starts().count() - open;
    let which = |some: usize| {
        if count == 1 {
            "it".to_owned()
        } else {
            format!("{some} of them")
        }
    };
    says.extend((open > 0).then(|| {
        let which = which(open);
        format!("People who may not write to the repository can start {which}.")
    }));
    says.extend((unsure > 0).then(|| {
        let which = which(unsure);
        format!(
            "Whether people who may not write to the repository can start {which} was not judged."
        )
    }));
    GuardLine {
        level: LineLevel::Ok,
        says: says.join(" "),
        mend: None,
    }
}

/// Returns whether one of `starts` is open, as it is, to people who may not write to the repository.
fn opened(starts: &BTreeSet<OutsiderStart>) -> bool {
    starts.iter().any(|start| start.hangs_on().is_none())
}
