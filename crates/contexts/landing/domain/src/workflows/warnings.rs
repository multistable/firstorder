// SPDX-License-Identifier: Apache-2.0
//! What a repository's workflows would hand to an agent's branch, or to people who may not write to the repository, as law 21 of landing's page states: the warnings, and beside them what could not be judged.

use std::collections::BTreeSet;

use wire::landing::{BranchName, FilePath};

use crate::delivery::EnvironmentName;

use super::{
    CacheAccess, Checkout, CodeStart, FileFilter, Job, JobEnvironment, JobName, OutsiderStart,
    Reach, RightName, Secret, Start, TokenRights, Workflow, WorkflowRead, Workflows,
};

/// What a repository's workflows are warned of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Warnings {
    /// The workflows were not read, so that nothing is said of them, neither that they are well nor that there is none.
    NotRead,
    /// They were read.
    Given {
        /// The warnings, in the order of [`Warned`].
        warnings: Vec<Warned>,
        /// What could not be judged, in the order of [`NotJudged`]: where it is not empty, no warning does not mean that all is well.
        not_judged: Vec<NotJudged>,
    },
}

/// A warning, said with where it holds. In the order of the workflows' paths, then of the jobs' names, what holds of a whole workflow before them, and then of [`Warning`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Warned {
    /// The path of the workflow.
    pub path: FilePath,
    /// The job; none where it holds of the workflow as a whole.
    pub job: Option<JobName>,
    /// What is warned of.
    pub warning: Warning,
}

/// What is warned of, of a closed set. In the order in which they are said.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Warning {
    /// People who may not write to the repository can start the workflow by each of these, or by some only where what was not judged lets them, as [`OutsiderStart`] says of each.
    OutsidersStart(BTreeSet<OutsiderStart>),
    /// People who may not write to the repository can start the workflow, by these starts, and the job checks out a pull request's code, which may be theirs.
    OutsidersCode(BTreeSet<OutsiderStart>),
    /// An agent's branch starts the workflow, and the token may write.
    TokenWrites(Writes),
    /// An agent's branch starts the workflow, and what the token may do is said neither by the workflow nor by a job of it.
    TokenNotSaid,
    /// An agent's branch starts the workflow, and the job is given these secrets and names no environment.
    SecretReached(BTreeSet<Secret>),
    /// An agent's branch starts the workflow, and the job calls another workflow and hands it these secrets. It is no fault: such a job can name no environment, and the workflow that it calls, which was not judged, may name one that keeps the branch out.
    SecretHandedOn(BTreeSet<Secret>),
    /// An agent's branch starts the workflow, and the job is given these secrets in an environment, whose rules were not read. It is no fault: those rules may keep the branch out.
    EnvironmentNotRead {
        /// The environment; none where it is worked out as the job starts.
        environment: Option<EnvironmentName>,
        /// The secrets.
        secrets: BTreeSet<Secret>,
    },
    /// People who may not write to the repository can start the workflow, by these starts, and it asks for the right to fill the repository's cache.
    CacheFilled(BTreeSet<OutsiderStart>),
}

/// What a token that may write may write.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Writes {
    /// What these rights name, one at least.
    These(BTreeSet<RightName>),
    /// Everything.
    Everything,
}

/// Something that could not be judged, said with its workflow. In the order of the workflows' paths, and then of [`Unjudged`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NotJudged {
    /// The path of the workflow.
    pub path: FilePath,
    /// What of it was not judged.
    pub what: Unjudged,
}

/// What of a workflow was not judged, of a closed set. In the order in which they are said.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unjudged {
    /// All of it: its file did not read.
    Whole,
    /// Whether a push to an agent's branch starts it, by the branches that it names, where something is warned of if one does, and the branch sets off no other start that is not narrowed by files.
    Branches,
    /// Whether the code that these starts run it with is an agent's, which its file does not say, where something is warned of if it is, and the branch sets off no other start that is not narrowed by files.
    Code(BTreeSet<CodeStart>),
    /// Which files a branch has to change to start it, where it is warned of for a branch and each start that the branch sets off is narrowed by files: those warnings hold of a branch that changes such a file.
    Files,
    /// Whether what this job checks out is a pull request's code, since it is worked out as the job runs, where people who may not write to the repository can start the workflow, by these starts.
    Checkout(JobName, BTreeSet<OutsiderStart>),
    /// What the workflow that this job calls does with what it is given.
    Called(JobName),
}

/// Returns what is warned of the workflows of a repository, where an agent's branch is `branch`, a card's as [`BranchName::of_card`] names it, and what of them could not be judged. The answer is the same whatever the order of the workflows, of their starts and of their jobs.
///
/// An agent's branch starts a workflow, with its own code in reach, by a push that its filter lets through, by a pull request, and by being made; whether it does by a start whose code the file does not name, such as a deployment, is not judged. Nothing here says what a job's script does with what it is given, whether a job's own condition keeps it from running, or what the settings of the repository add or take away.
#[must_use]
pub fn warnings(workflows: &Workflows, branch: &BranchName) -> Warnings {
    let read = match workflows {
        Workflows::NotRead => return Warnings::NotRead,
        Workflows::Read(read) => read,
    };
    let (mut warnings, mut not_judged) = (Vec::new(), Vec::new());
    for one in read {
        match one {
            WorkflowRead::Whole(workflow) => {
                let (warned, unjudged) = judge(workflow, branch);
                warnings.extend(warned);
                not_judged.extend(unjudged);
            }
            WorkflowRead::Unread(path) => not_judged.push(NotJudged {
                path: path.clone(),
                what: Unjudged::Whole,
            }),
        }
    }
    warnings.sort();
    not_judged.sort();
    Warnings::Given {
        warnings,
        not_judged,
    }
}

/// Returns what is warned of `workflow`, and what of it could not be judged, in no order.
fn judge(workflow: &Workflow, branch: &BranchName) -> (Vec<Warned>, Vec<NotJudged>) {
    let (mut warned, mut unjudged) = to_outsiders(workflow);
    let to_branch = to_branch(workflow);
    let starts = workflow.starts.iter();
    let whatever_files = reach(starts.clone().filter(|start| !narrowed(start)), branch);
    let open = left_open(starts.clone(), branch);
    let reach = reach(starts, branch);
    let started = !warned.is_empty() || reach != Reach::NotReached;
    // Whether something said of the branch hangs on what could not be judged: nothing does where the branch starts the workflow whatever files it changes.
    let hangs = !to_branch.is_empty() && whatever_files != Reach::Reached;
    unjudged.extend(open.into_iter().filter(|_| hangs));
    unjudged.extend((hangs && reach == Reach::Reached).then_some(Unjudged::Files));
    if reach == Reach::Reached {
        warned.extend(to_branch);
    }
    if started {
        let calling = workflow.jobs.iter().filter(|job| job.calls);
        unjudged.extend(calling.map(|job| Unjudged::Called(job.name.clone())));
    }
    let not_judged = unjudged.into_iter().map(|what| NotJudged {
        path: workflow.path.clone(),
        what,
    });
    (warned, not_judged.collect())
}

/// Returns whether an agent's branch `branch` starts a workflow by one of `starts`. Where one does, what could not be judged of another changes nothing.
fn reach<'a>(starts: impl Iterator<Item = &'a Start>, branch: &BranchName) -> Reach {
    let each = starts.map(|start| match start {
        Start::Push(filter, _) => filter.reaches(branch),
        Start::Pull(_) | Start::BranchMade => Reach::Reached,
        Start::OfCode(_) => Reach::NotJudged,
        Start::Outsiders(_) | Start::Other => Reach::NotReached,
    });
    each.max().unwrap_or(Reach::NotReached)
}

/// Returns what could not be judged of whether the branch `branch` makes one of `starts`, each thing once.
fn left_open<'a>(
    starts: impl Iterator<Item = &'a Start>,
    branch: &BranchName,
) -> BTreeSet<Unjudged> {
    let (mut open, mut codes) = (BTreeSet::new(), BTreeSet::new());
    for start in starts {
        match start {
            Start::Push(filter, _) => {
                let unread = filter.reaches(branch) == Reach::NotJudged;
                open.extend(unread.then_some(Unjudged::Branches));
            }
            Start::OfCode(code) => {
                codes.insert(*code);
            }
            Start::Pull(_) | Start::BranchMade | Start::Outsiders(_) | Start::Other => {}
        }
    }
    open.extend((!codes.is_empty()).then_some(Unjudged::Code(codes)));
    open
}

/// Returns whether the workflow narrows `start` by the files that are changed.
fn narrowed(start: &Start) -> bool {
    match start {
        Start::Push(_, files) | Start::Pull(files) => *files == FileFilter::Narrowed,
        Start::BranchMade | Start::Outsiders(_) | Start::OfCode(_) | Start::Other => false,
    }
}

/// Returns what `workflow` hands to people who may not write to the repository, and what of that could not be judged: nothing where none of its starts is open to them.
fn to_outsiders(workflow: &Workflow) -> (Vec<Warned>, Vec<Unjudged>) {
    let starts: BTreeSet<OutsiderStart> = workflow
        .starts
        .iter()
        .filter_map(|start| match start {
            Start::Outsiders(start) => Some(*start),
            Start::Push(_, _)
            | Start::Pull(_)
            | Start::BranchMade
            | Start::OfCode(_)
            | Start::Other => None,
        })
        .collect();
    if starts.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let jobs = &workflow.jobs;
    let own = workflow.cache == CacheAccess::Filled
        && jobs.iter().any(|job| job.cache == CacheAccess::NotSaid);
    let filled = || Warning::CacheFilled(starts.clone());
    let mut warned = vec![at(workflow, None, Warning::OutsidersStart(starts.clone()))];
    warned.extend(own.then(|| at(workflow, None, filled())));
    let mut unjudged = Vec::new();
    for job in jobs {
        let code = match job.checkout {
            Checkout::NotPull => None,
            Checkout::Pull => Some(Warning::OutsidersCode(starts.clone())),
            Checkout::WorkedOut => {
                unjudged.push(Unjudged::Checkout(job.name.clone(), starts.clone()));
                None
            }
        };
        let cache = (job.cache == CacheAccess::Filled).then(filled);
        let each = code.into_iter().chain(cache);
        warned.extend(each.map(|warning| at(workflow, Some(job), warning)));
    }
    (warned, unjudged)
}

/// Returns what `workflow` hands to a branch that starts it.
fn to_branch(workflow: &Workflow) -> Vec<Warned> {
    let jobs = &workflow.jobs;
    let holds = jobs.iter().any(|job| job.token == TokenRights::NotSaid);
    let own = match &workflow.token {
        TokenRights::NotSaid => Some(Warning::TokenNotSaid),
        TokenRights::Stated { writes: _ } | TokenRights::WritesEverything => {
            written(&workflow.token)
        }
    };
    let own = own.filter(|_| holds);
    let mut warned = Vec::from_iter(own.map(|warning| at(workflow, None, warning)));
    for job in jobs {
        let each = written(&job.token).into_iter().chain(given(job));
        warned.extend(each.map(|warning| at(workflow, Some(job), warning)));
    }
    warned
}

/// Returns what is warned of a token that may do what `rights` say, none where they give no right to write or do not say.
fn written(rights: &TokenRights) -> Option<Warning> {
    match rights {
        TokenRights::NotSaid => None,
        TokenRights::Stated { writes } => {
            (!writes.is_empty()).then(|| Warning::TokenWrites(Writes::These(writes.clone())))
        }
        TokenRights::WritesEverything => Some(Warning::TokenWrites(Writes::Everything)),
    }
}

/// Returns what is warned of the secrets that `job` is given, none where it is given none.
fn given(job: &Job) -> Option<Warning> {
    let secrets = job.secrets.clone();
    if secrets.is_empty() {
        return None;
    }
    if job.calls {
        return Some(Warning::SecretHandedOn(secrets));
    }
    Some(match &job.environment {
        JobEnvironment::NotSaid => Warning::SecretReached(secrets),
        JobEnvironment::Named(name) => Warning::EnvironmentNotRead {
            environment: Some(name.clone()),
            secrets,
        },
        JobEnvironment::WorkedOut => Warning::EnvironmentNotRead {
            environment: None,
            secrets,
        },
    })
}

/// Returns `warning` of `workflow`, at `job` where it holds of one.
fn at(workflow: &Workflow, job: Option<&Job>, warning: Warning) -> Warned {
    Warned {
        path: workflow.path.clone(),
        job: job.map(|job| job.name.clone()),
        warning,
    }
}
