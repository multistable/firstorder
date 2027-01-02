// SPDX-License-Identifier: Apache-2.0
//! What is told of a repository's workflows among its guards: each warning of them, as law 21 of landing's page gives it, at the level that law 37 gives it.

use std::collections::BTreeSet;

use wire::LineLevel;
use wire::landing::{BranchName, Commit, FilePath, GuardLine, RepositoryName};

use crate::workflows::{
    Job, OutsiderStart, TokenRights, Unjudged, Warned, Warning, Warnings, Workflow, WorkflowRead,
    Workflows, Writes, warnings,
};

/// The one right to write that an agent's own session holds too, by its name: a workflow that gives it to an agent's branch gives that branch nothing new.
const HELD: &str = "contents";

/// How many characters of a commit a person is told it by.
const SHORT: usize = 7;

/// Where a warning is told.
enum Place<'a> {
    /// By a line of its own, at this level.
    Line(LineLevel),
    /// In the count of the workflows that people who may not write to the repository can start, by these starts, and that are given nothing.
    Counted(&'a BTreeSet<OutsiderStart>),
    /// Nowhere, since it is no more than an agent has without the workflow.
    Nowhere,
}

/// What a workflow gives a run of it, whoever starts it. In the order of what weighs more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Given {
    /// No secret, and no token that may write.
    Nothing,
    /// No secret, and a token of which nobody says what it may do.
    TokenNotSaid,
    /// A secret, or a token that may write.
    Something,
}

/// Returns what is told of `workflows`, those of `repository` at `commit`, where an agent's branch is `branch`, one line at least. That they are well is told only where nothing else is; how many of them people who may not write to the repository can start, and are given nothing, is told wherever there is one.
pub(super) fn told(
    workflows: &Workflows,
    repository: &RepositoryName,
    commit: &Commit,
    branch: &BranchName,
) -> Vec<GuardLine> {
    let all: &[WorkflowRead] = match workflows {
        Workflows::NotRead => &[],
        Workflows::Read(all) => all,
    };
    let (warned, not_judged) = match warnings(workflows, branch) {
        Warnings::NotRead => return vec![not_read(repository)],
        Warnings::Given {
            warnings,
            not_judged,
        } => (warnings, not_judged),
    };
    let (mut told, mut counted) = (Vec::new(), Vec::new());
    for one in &warned {
        match place(one, all) {
            Place::Line(level) => told.push(line(one, level)),
            Place::Counted(starts) => counted.push(starts),
            Place::Nowhere => {}
        }
    }
    told.extend(not_judged.iter().map(|one| GuardLine {
        level: LineLevel::NotKnown,
        says: one.words(),
        mend: look(&one.what).map(str::to_owned),
    }));
    let count = all.len();
    let opens = if told.is_empty() {
        Some(quiet(repository, commit, count))
    } else {
        (!counted.is_empty()).then(|| has(repository, commit, count))
    };
    told.extend(opens.map(|opens| {
        let mut says = vec![opens];
        says.extend(given_nothing(&counted, count));
        GuardLine {
            level: LineLevel::Ok,
            says: says.join(" "),
            mend: None,
        }
    }));
    told
}

/// Returns the line that tells `warned`, at `level`.
fn line(warned: &Warned, level: LineLevel) -> GuardLine {
    let words = warned.words();
    GuardLine {
        level,
        says: format!("{} {}", words.found, words.lets),
        mend: Some(words.mend.to_owned()),
    }
}

/// Returns what to look at by hand where `what` of a workflow was not judged; none of the files that start it, since the warnings that it speaks of each have a mend of their own.
const fn look(what: &Unjudged) -> Option<&'static str> {
    Some(match what {
        Unjudged::Whole => {
            "Look at the file by hand: a run that an agent's branch or somebody from outside can start should be given no secret, and no token that may write."
        }
        Unjudged::Branches => {
            "Look at the branches that it names and at those that it leaves out: a push to an agent's branch, which is named as `fo/FO-1` is, should not start it."
        }
        Unjudged::Code(_) => {
            "Look at who or what makes that start. Where it can run an agent's branch, keep each secret in an environment whose rules let in only branches and tags that no agent makes, and leave only rights to read in `permissions`. Where it never does, there is nothing to change."
        }
        Unjudged::Files => return None,
        Unjudged::Checkout(_, _) => {
            "Look at what the job checks out: it should never be the code of a pull request."
        }
        Unjudged::Called(_) => {
            "Look at the workflow that it calls: it can use whatever it is given here."
        }
    })
}

/// Returns where `warned`, of one of the workflows `all`, is told: warned of where the file shows the risk, and not known where what decides it was not read or not judged. That people who may not write to the repository can start a workflow is a risk by what the workflow is given.
fn place<'a>(warned: &'a Warned, all: &[WorkflowRead]) -> Place<'a> {
    match &warned.warning {
        Warning::OutsidersStart(starts) => match given(all, &warned.path) {
            Given::Nothing => Place::Counted(starts),
            Given::TokenNotSaid => Place::Line(LineLevel::NotKnown),
            Given::Something => Place::Line(LineLevel::Warn),
        },
        Warning::TokenWrites(Writes::These(rights))
            if rights.iter().all(|right| right.as_str() == HELD) =>
        {
            Place::Nowhere
        }
        Warning::OutsidersCode(_)
        | Warning::TokenWrites(_)
        | Warning::SecretReached(_)
        | Warning::CacheFilled(_) => Place::Line(LineLevel::Warn),
        Warning::TokenNotSaid
        | Warning::SecretHandedOn(_)
        | Warning::EnvironmentNotRead {
            environment: _,
            secrets: _,
        } => Place::Line(LineLevel::NotKnown),
    }
}

/// Returns what the workflow at `path`, one of `all`, gives a run of it: the most that it gives one of its jobs.
fn given(all: &[WorkflowRead], path: &FilePath) -> Given {
    let workflows = all.iter().filter_map(|one| match one {
        WorkflowRead::Whole(workflow) => (workflow.path == *path).then_some(workflow),
        WorkflowRead::Unread(_) => None,
    });
    let jobs =
        workflows.flat_map(|workflow| workflow.jobs.iter().map(|job| given_to(workflow, job)));
    jobs.max().unwrap_or(Given::Nothing)
}

/// Returns what `workflow` gives its job `job`, whose own word on its token takes the place of the workflow's. In which environment it reads a secret changes nothing, since the run is the default branch's, which the rules of one are there to let in.
fn given_to(workflow: &Workflow, job: &Job) -> Given {
    if !job.secrets.is_empty() {
        return Given::Something;
    }
    let token = match &job.token {
        TokenRights::NotSaid => &workflow.token,
        TokenRights::Stated { writes: _ } | TokenRights::WritesEverything => &job.token,
    };
    match token {
        TokenRights::NotSaid => Given::TokenNotSaid,
        TokenRights::Stated { writes } if writes.is_empty() => Given::Nothing,
        TokenRights::Stated { writes: _ } | TokenRights::WritesEverything => Given::Something,
    }
}

/// Returns the line that says that the workflows of `repository` were not read.
fn not_read(repository: &RepositoryName) -> GuardLine {
    GuardLine {
        level: LineLevel::NotKnown,
        says: format!(
            "What the workflows of `{repository}` give to an agent's branch is not known: they could not be read. This is no sign that all is well."
        ),
        mend: Some("Ask with a token that may read the repository's contents, or look at each file of `.github/workflows`.".to_owned()),
    }
}

/// Returns the sentence that says that the `count` workflows of `repository` at `commit` gave no warning.
fn quiet(repository: &RepositoryName, commit: &Commit, count: usize) -> String {
    let commit = short(commit);
    match count {
        0 => format!("`{repository}` has no workflow, at commit `{commit}`."),
        1 => format!("The one workflow of `{repository}`, at commit `{commit}`, gave no warning."),
        _ => format!(
            "The {count} workflows of `{repository}`, at commit `{commit}`, gave no warning."
        ),
    }
}

/// Returns the sentence that says how many workflows `repository` has at `commit`, `count`, one at least, beside what was told of them.
fn has(repository: &RepositoryName, commit: &Commit, count: usize) -> String {
    let commit = short(commit);
    if count == 1 {
        format!("`{repository}` has one workflow, at commit `{commit}`.")
    } else {
        format!("`{repository}` has {count} workflows, at commit `{commit}`.")
    }
}

/// Returns the first characters of `commit`, as a person is told it.
fn short(commit: &Commit) -> &str {
    let commit = commit.as_str();
    commit.get(..SHORT).unwrap_or(commit)
}

/// Returns the sentences that say how many of `count` workflows are given nothing and are started by what people who may not write to the repository can do, each of `counted` being the starts of one: those that they can start, and then those of which that was not judged. There is none where `counted` is empty.
fn given_nothing(counted: &[&BTreeSet<OutsiderStart>], count: usize) -> Vec<String> {
    let open = counted.iter().filter(|starts| opened(starts)).count();
    let unsure = counted.len() - open;
    let which = |some: usize| {
        let is = if some == 1 { "is" } else { "are" };
        if count == 1 {
            ("It".to_owned(), is)
        } else {
            (format!("Of them, {some}"), is)
        }
    };
    let mut says = Vec::new();
    says.extend((open > 0).then(|| {
        let (which, is) = which(open);
        format!(
            "{which} can be started by people who may not write to the repository, and {is} given no secret and no token that may write."
        )
    }));
    says.extend((unsure > 0).then(|| {
        let (which, is) = which(unsure);
        let them = if unsure == 1 { "it" } else { "them" };
        format!(
            "{which} {is} given no secret and no token that may write, and whether people who may not write to the repository can start {them} was not judged."
        )
    }));
    says
}

/// Returns whether one of `starts` is open, as it is, to people who may not write to the repository.
fn opened(starts: &BTreeSet<OutsiderStart>) -> bool {
    starts.iter().any(|start| start.hangs_on().is_none())
}
