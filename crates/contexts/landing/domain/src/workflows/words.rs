// SPDX-License-Identifier: Apache-2.0
//! The words of each warning, in one table: what is so, what it lets a branch or an outsider do, and the change that mends it.
//!
//! They are for whoever owns the repository, who may never have met this program. So they name the keys of the workflow's own file, which is where the mend is made, and no word of landing's that needs explaining.

use std::collections::BTreeSet;

use super::warnings::{NotJudged, Unjudged, Warned, Warning, Writes};
use super::{CodeStart, OutsiderStart, RightName, Secret};

/// The sentences of a warning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// What is so.
    pub found: String,
    /// What it lets an agent's branch do, or people who may not write to the repository.
    pub lets: &'static str,
    /// The change that mends it, and, where a warning may hold and need none, when that is.
    pub mend: &'static str,
}

/// The mend of a secret that a branch reaches, and when there is nothing to mend, since what a job's steps run is not judged.
const KEEP_OR_LEAVE: &str = "Keep the secret in an environment whose rules let in your default branch alone, and in no other place, and name that environment in the job that uses it; or start the workflow on your default branch alone. What the job's steps run was not judged: where none of them runs the branch's own code, there is nothing to change.";

/// The mend of a secret in an environment whose rules were not read.
const KEEP_IN_ENVIRONMENT: &str = "Keep the secret in an environment whose rules let in your default branch alone, and in no other place, and name that environment in the job that uses it; or start the workflow on your default branch alone.";

/// The mend of a secret that a job hands on to the workflow that it calls.
const KEEP_WHERE_CALLED: &str = "Keep the secret in an environment whose rules let in your default branch alone, and in no other place, and name that environment in the job of the called workflow that uses it, since a job that calls a workflow can name none; hand on by name only the secrets that the called workflow needs; or start this workflow on your default branch alone.";

impl Warned {
    /// Returns the warning's sentences.
    #[must_use]
    pub fn words(&self) -> Words {
        let path = &self.path;
        let place = match &self.job {
            Some(job) => format!("The job `{}` of the workflow `{path}`", job.as_str()),
            None => format!("The workflow `{path}`"),
        };
        let (found, lets, mend) = match &self.warning {
            Warning::OutsidersStart(starts) => (
                format!(
                    "starts on {}, and {}.",
                    listed(starts.iter().map(|start| start.words())),
                    opening(starts)
                ),
                "Its run can be given the repository's secrets and a token that may write, whoever starts it.",
                "Start it on `pull_request` where that will do, since by the forge's default a fork's pull request then gets no secret and a token that only reads; otherwise give it no secret, and `permissions` that only read.",
            ),
            Warning::OutsidersCode(starts) => (
                format!(
                    "checks out the code of a pull request, and {}.",
                    opening(starts)
                ),
                "Where a later step runs that code, whoever wrote it can use the job's secrets and its token.",
                "Take the pull request out of the checkout, so that the job has your default branch's code, or do this work in a workflow that starts on `pull_request`.",
            ),
            Warning::TokenWrites(writes) => (
                format!("gives its token {}.", written(writes)),
                "An agent's branch starts the workflow, so code of that branch that the workflow runs can use what the token may do.",
                "Leave only rights to read in `permissions` here, such as `contents: read`, and do what has to write in a workflow that starts on your default branch alone.",
            ),
            Warning::TokenNotSaid => (
                "does not say what the token of each of its jobs may do.".to_owned(),
                "An agent's branch starts it, and the token may do what your repository's settings give by default, which were not read and may let it write.",
                "Write `permissions` at the top of the workflow, with `contents: read` under it, and give a job more only where it needs more.",
            ),
            Warning::SecretReached(secrets) => (
                format!("reads {}, and names no environment.", read(secrets)),
                "An agent's branch starts the workflow, so code of that branch that the workflow runs can read what the job reads.",
                KEEP_OR_LEAVE,
            ),
            Warning::SecretHandedOn(secrets) => (
                format!("calls another workflow and hands it {}.", read(secrets)),
                "An agent's branch starts the workflow, and whether an environment keeps what is handed on out of that branch's reach is said by the called workflow alone, which was not judged.",
                KEEP_WHERE_CALLED,
            ),
            Warning::EnvironmentNotRead {
                environment,
                secrets,
            } => {
                let named = match environment {
                    Some(name) => format!("in the environment `{}`", name.as_str()),
                    None => "in an environment that is known only as the job starts".to_owned(),
                };
                (
                    format!(
                        "reads {} {named}, whose rules were not read.",
                        read(secrets)
                    ),
                    "An agent's branch starts the workflow, and those rules say whether the job then runs.",
                    KEEP_IN_ENVIRONMENT,
                )
            }
            Warning::CacheFilled(starts) => (
                format!(
                    "asks for the right to fill the repository's cache, and {}.",
                    opening(starts)
                ),
                "What such a run puts in the cache can be taken out by later runs on any branch, those with more rights among them.",
                "Write `cache-mode: read` here, or take `cache-mode` out of the workflow and of the job both, and fill the cache from a workflow that starts on a push to your default branch.",
            ),
        };
        Words {
            found: format!("{place} {found}"),
            lets,
            mend,
        }
    }
}

impl NotJudged {
    /// Returns the sentence that says what was not judged.
    #[must_use]
    pub fn words(&self) -> String {
        let path = &self.path;
        match &self.what {
            Unjudged::Whole => format!(
                "The workflow `{path}` could not be read, so nothing is known of what it gives to a branch."
            ),
            Unjudged::Branches => format!(
                "Whether a push to an agent's branch starts the workflow `{path}` is not known, since the branches that it names could not be made out; if one does, it may be given a secret, or a token that may write."
            ),
            Unjudged::Code(starts) => format!(
                "The workflow `{path}` starts on {}. Its file does not say whose code that is, so whether it is an agent's was not judged; where it is, the run may be given a secret, or a token that may write.",
                listed(starts.iter().map(|start| start.words()))
            ),
            Unjudged::Files => format!(
                "The workflow `{path}` starts by the files that are changed, and those that it names were not made out; each warning here that says that an agent's branch starts it holds of a branch that changes a file that starts it."
            ),
            Unjudged::Checkout(job, starts) => format!(
                "What the job `{}` of the workflow `{path}` checks out is known only as the job runs, so whether it is the code of a pull request was not judged, and {}.",
                job.as_str(),
                opening(starts)
            ),
            Unjudged::Called(job) => format!(
                "The job `{}` of the workflow `{path}` calls another workflow, and what that one does with what it is given was not judged.",
                job.as_str()
            ),
        }
    }
}

impl CodeStart {
    /// Returns the start, and the code that its run has, as a sentence says them, with the word that the workflow's file has for it.
    const fn words(self) -> &'static str {
        match self {
            Self::Deployment => {
                "a deployment, with the code that is deployed (`deployment` or `deployment_status`)"
            }
            Self::Package => {
                "a published package, with the code that it was published from (`registry_package`)"
            }
            Self::Release => "a release, with the code that is released (`release`)",
            Self::ByHand => {
                "a run by hand, with the code of the branch that is picked (`workflow_dispatch`)"
            }
            Self::Queue => {
                "a merge queue, with the code of the pull requests in it (`merge_group`)"
            }
        }
    }
}

impl OutsiderStart {
    /// Returns the start as a warning says it, with the word that the workflow's file has for it.
    const fn words(self) -> &'static str {
        match self {
            Self::Pull => {
                "a pull request, with the rights of the default branch (`pull_request_target`)"
            }
            Self::RunOfAnother => "the run of another workflow (`workflow_run`)",
            Self::Comment => "a comment on an issue or a pull request (`issue_comment`)",
            Self::Issue => "an issue (`issues`)",
            Self::Discussion => "a discussion (`discussion`)",
            Self::DiscussionComment => "a comment on a discussion (`discussion_comment`)",
            Self::Fork => "a fork of the repository (`fork`)",
            Self::Star => "a star given to the repository (`watch`)",
            Self::WikiPage => "a page of the wiki that is made or changed (`gollum`)",
        }
    }

    /// Returns what has to be so for people who may not write to the repository to make this start, none where they can make it as it is.
    pub(crate) const fn hangs_on(self) -> Option<&'static str> {
        match self {
            Self::RunOfAnother => Some(
                "where they can start the workflow that it follows, and what starts that one was not judged",
            ),
            Self::WikiPage => Some("where its wiki is open to them"),
            Self::Pull
            | Self::Comment
            | Self::Issue
            | Self::Discussion
            | Self::DiscussionComment
            | Self::Fork
            | Self::Star => None,
        }
    }
}

/// Returns the words that say who can start a workflow that `starts` start: people who may not write to the repository, as a fact where one of these is open to them as it is, and else with what each hangs on. The run of another workflow comes last, since its words go on to what was not judged.
fn opening(starts: &BTreeSet<OutsiderStart>) -> String {
    let opens = "people who may not write to the repository can start it";
    let hangs: Option<Vec<&str>> = starts.iter().rev().map(|start| start.hangs_on()).collect();
    hangs.map_or_else(
        || opens.to_owned(),
        |each| format!("{opens} {}", each.join(", or ")),
    )
}

/// Returns the rights of `writes` as a warning says them.
fn written(writes: &Writes) -> String {
    match writes {
        Writes::These(rights) => {
            let named = rights.iter().map(RightName::as_str);
            format!("the right to write {}", listed(named.map(quoted)))
        }
        Writes::Everything => "every right to write".to_owned(),
    }
}

/// Returns `secrets` as a warning says what a job reads or hands on.
fn read(secrets: &BTreeSet<Secret>) -> String {
    listed(secrets.iter().map(|secret| match secret {
        Secret::Named(name) => format!("the secret {}", quoted(name.as_str())),
        Secret::WorkedOut => "a secret whose name is known only as the job runs".to_owned(),
        Secret::Every => "every secret".to_owned(),
        Secret::HandedOn => "every secret by `secrets: inherit`".to_owned(),
    }))
}

/// Returns `name` in backticks.
fn quoted(name: &str) -> String {
    format!("`{name}`")
}

/// Returns `parts` as a list in a sentence: parted by commas, the last by `and`.
fn listed<T: Into<String>>(parts: impl Iterator<Item = T>) -> String {
    let mut parts: Vec<String> = parts.map(Into::into).collect();
    let last = parts.pop().unwrap_or_default();
    if parts.is_empty() {
        last
    } else {
        format!("{} and {last}", parts.join(", "))
    }
}
