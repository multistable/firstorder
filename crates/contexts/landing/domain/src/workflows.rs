// SPDX-License-Identifier: Apache-2.0
//! A repository's workflows, as values, and what they would hand to an agent's branch, as laws 20 and 21 of landing's page state.
//!
//! A workflow runs outside every boundary of the program: what the team set up for branches that it trusts, an agent's branch gets too. The judgement warns of that, and refuses nothing. Each thing that a workflow may leave unsaid is a case of its own here, never folded into a good one, since the repository's settings then decide, which nobody read.
//!
//! No word of the forge's for a part of a workflow is in a name here: whatever reads a workflow's text turns the forge's words into these values.

mod branches;
mod warnings;
mod words;

use std::collections::BTreeSet;

use wire::landing::FilePath;

use crate::delivery::EnvironmentName;

pub use branches::{BranchFilter, BranchPattern, Reach};
pub use warnings::{NotJudged, Unjudged, Warned, Warning, Warnings, Writes, warnings};
pub use words::Words;

/// The workflows of one repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Workflows {
    /// They were not read, so that nothing is known of them, not even that there is none.
    NotRead,
    /// They were read, one by one; empty where the repository has none.
    Read(Vec<WorkflowRead>),
}

/// One workflow's file, once it was looked at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkflowRead {
    /// It says this.
    Whole(Workflow),
    /// The file at this path did not read, and so nothing is known of what it says.
    Unread(FilePath),
}

/// A workflow (of a repository), as its file says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workflow {
    /// The path of its file.
    pub path: FilePath,
    /// What starts it. One that no push starts has no [`Start::Push`] among them.
    pub starts: Vec<Start>,
    /// What the token of a job that does not say may do.
    pub token: TokenRights,
    /// What a job that does not say may do to the repository's cache.
    pub cache: CacheAccess,
    /// Its jobs.
    pub jobs: Vec<Job>,
}

/// A start (of a workflow): one thing that sets it running.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    /// A push to a branch that the first filter lets through, of files that the second does.
    Push(BranchFilter, FileFilter),
    /// A pull request of files that this filter lets through, or a review of one, run as the pull request has the repository, whatever branches it is limited to: those are the branches that it may go to, and whoever opens it chooses among them.
    Pull(FileFilter),
    /// A branch was made.
    BranchMade,
    /// Something that people who may not write to the repository can do.
    Outsiders(OutsiderStart),
    /// Something whose run has code that the file does not name, with the repository's secrets and its token: whose that code is, an agent's or not, is not judged.
    OfCode(CodeStart),
    /// Anything else that the program knows, such as a timer or a call by another workflow: no branch starts it by itself, and nobody from outside does.
    Other,
}

/// A start whose run has the code that something else picks, which the workflow's file does not name. In the order in which they are said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CodeStart {
    /// Something is deployed, or what became of a deployment is told: the run has the code that is deployed. Where a team deploys each branch that is pushed, for people to look at, that is an agent's too.
    Deployment,
    /// A package is published: the run has the code that it was published from.
    Package,
    /// A release is made or changed: the run has the code that its tag names.
    Release,
    /// Somebody who may write to the repository starts it by hand: the run has the code of the branch that they pick.
    ByHand,
    /// A merge queue tries pull requests: the run has their code, merged with the branch that they go to.
    Queue,
}

/// Whether a workflow narrows a start by the files that are changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFilter {
    /// It names no file, and so a change of any starts it.
    Every,
    /// It names the files that start it, or those that do not. Which they are is not kept: whoever writes to a branch chooses what it changes, and so may start the workflow all the same.
    Narrowed,
}

/// A start that is open to people who may not write to the repository, and that runs the workflow as the default branch has it, with the repository's secrets and its token. Its run may read the default branch's cache, and may fill it only where the workflow, a job of it or a workflow that the job calls asks for that. In the order in which they are said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OutsiderStart {
    /// A pull request, a fork's among them.
    Pull,
    /// The run of another workflow. It is open to people who may not write to the repository where they can start that other one, and what starts that one is not kept here, and so is not judged.
    RunOfAnother,
    /// A comment on an issue or on a pull request.
    Comment,
    /// An issue.
    Issue,
    /// A discussion.
    Discussion,
    /// A comment on a discussion.
    DiscussionComment,
    /// A fork that is made of the repository.
    Fork,
    /// A star that is given to the repository.
    Star,
    /// A page of the repository's wiki that is made or changed. It is open to people who may not write to the repository where the wiki is, which is a setting, and so is not judged.
    WikiPage,
}

/// What a workflow or a job says that the token of its run may do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenRights {
    /// It does not say. For a job, what its workflow says holds; for a workflow, the repository's own default, which is not read.
    NotSaid,
    /// It says each right, and every other is refused: the rights to write are these, none of them where it may read alone or do nothing.
    Stated {
        /// The rights to write that it gives.
        writes: BTreeSet<RightName>,
    },
    /// It gives every right to write.
    WritesEverything,
}

/// What a workflow or a job says that its run may do to the repository's cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheAccess {
    /// It does not say. For a job, what its workflow says holds; for a workflow, what the forge gives by the start.
    NotSaid,
    /// It asks for no right to fill it.
    NotFilled,
    /// It asks for the right to fill it, with or without the right to read it.
    Filled,
}

/// A job (of a workflow).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    /// Its name in the workflow.
    pub name: JobName,
    /// What its token may do. What it states takes the place of what its workflow states, and adds nothing to it.
    pub token: TokenRights,
    /// What it may do to the cache, which takes the place of what its workflow says.
    pub cache: CacheAccess,
    /// The environment that it runs in. A job that calls another workflow can name none, and what is said here of one that does is passed over.
    pub environment: JobEnvironment,
    /// The secrets that it is given, those that its workflow gives to every job among them; of a job that calls another workflow, those that it hands on to that one alone.
    pub secrets: BTreeSet<Secret>,
    /// Whether what it checks out is a pull request's code.
    pub checkout: Checkout,
    /// Whether it calls another workflow, and does no more by itself.
    pub calls: bool,
}

/// Whether a job checks out the code of a pull request, the one that started it or the one that started the run before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checkout {
    /// It names no such code: it checks out nothing, or what its start gives it.
    NotPull,
    /// It names the pull request's code, whatever else it checks out.
    Pull,
    /// It checks out code that is worked out as the job runs, and names none of a pull request's: nobody can say beforehand whose code it is.
    WorkedOut,
}

/// The environment that a job names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobEnvironment {
    /// It names none.
    NotSaid,
    /// It names this one.
    Named(EnvironmentName),
    /// It names one that is worked out as the job starts, and so is not known.
    WorkedOut,
}

/// What a job is given of the secrets (of a repository's CI). In the order in which they are said.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Secret {
    /// The secret of this name.
    Named(SecretName),
    /// One whose name is worked out as the job runs, and so is not known.
    WorkedOut,
    /// Every one, read at once.
    Every,
    /// Every one, handed on to the workflow that the job calls.
    HandedOn,
}

/// A job's name in its workflow: a letter of ASCII or `_`, and then letters and digits of ASCII, `-` and `_`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JobName(String);

impl JobName {
    /// Returns the name `text`, or none where it is of another form.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let opens = text.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_');
        let whole = text
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || ['-', '_'].contains(&letter));
        (opens && whole).then(|| Self(text.to_owned()))
    }

    /// Returns the name as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The name of the token that the forge makes for each run. It is no secret of the repository: what it may do is the token's rights.
const RUN_TOKEN: &str = "GITHUB_TOKEN";

/// A secret's name, in capitals, since the forge keeps it so and takes it in any case: letters and digits of ASCII and `_`, the first no digit.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SecretName(String);

impl SecretName {
    /// Returns the name `text`, or none where it names no secret of the repository: it is of another form, or it is the run's own token, in any case.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let name = text.to_ascii_uppercase();
        let opens = name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_');
        let whole = name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
        (opens && whole && !Self::is_run_token(text)).then_some(Self(name))
    }

    /// Returns whether `text` names the run's own token, in any case. Whatever reads a workflow asks this first, since a name that is none of a secret's for another reason may still stand for one.
    #[must_use]
    pub fn is_run_token(text: &str) -> bool {
        text.eq_ignore_ascii_case(RUN_TOKEN)
    }

    /// Returns the name in capitals.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The name of a right of a run's token, as the forge writes it: small letters of ASCII and `-`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RightName(String);

impl RightName {
    /// Returns the name `text`, or none where it is of another form.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let whole = !text.is_empty()
            && text
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || letter == '-');
        whole.then(|| Self(text.to_owned()))
    }

    /// Returns the name as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
