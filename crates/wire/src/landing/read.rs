// SPDX-License-Identifier: Apache-2.0
//! A pull as the forge was read: its state (of a pull), and of an open one what landing judges of it.
//!
//! A pull is one value, so that a merged pull carries no statuses and a closed one no reviews. Each field is one that a law of landing's page reads; the forge's own words stop at the reader that fills these types.

use serde::{Deserialize, Serialize};

use crate::Time;
use crate::landing::{BranchName, Login, PullNumber, PullRef, RepositoryName, StatusName};
use crate::open::{Grows, Open};
use crate::sample::Sample;

/// What the forge says of one pull at one moment: which pull, and its state with what holds in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRead {
    /// The pull.
    pub pull: PullRef,
    /// Its state (of a pull), under the key `state`, with the fields that hold in it beside it.
    #[serde(flatten)]
    pub state: PullState,
}

/// Where a pull stands: open, merged, or closed without merging.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PullState {
    /// Open, with what landing judges of it.
    Open(OpenPull),
    /// Merged into its base.
    Merged,
    /// Closed without merging.
    Closed,
}

/// What landing judges of an open pull.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenPull {
    /// The account that opened it.
    pub author: Account,
    /// Whether it is a draft, which its author has not yet offered to merge.
    pub draft: bool,
    /// Whether its branch stands in another repository, a fork, rather than in its own.
    pub fork: bool,
    /// The branch that it merges into.
    pub base: BranchName,
    /// Its repository's main branch, as the forge names it.
    pub main: BranchName,
    /// How many commits its base holds that it does not.
    pub behind: u32,
    /// Whether it conflicts with its base, so that the forge cannot merge it as it stands.
    pub conflict: bool,
    /// Its named statuses at its latest commit: each run of a name, as the forge reports it.
    pub statuses: Vec<NamedStatus>,
    /// Its open threads; a thread that was resolved is not read.
    pub threads: Vec<Thread>,
    /// Its reviews, oldest first; a comment that gives no review is not read.
    pub reviews: Vec<Review>,
}

/// An account of the forge: a person's, or a bot's, which is a program's account.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Account {
    /// A person, by their login.
    Person(Login),
    /// A program, by its login.
    Bot(Login),
}

/// One run of a named status, as the forge reports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedStatus {
    /// Its name.
    pub name: StatusName,
    /// Its state (of a status), from a set that may grow.
    pub state: Open<StatusState>,
    /// When it finished. Absent while it runs, and where the forge gives no time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Time>,
}

/// Where a run of a named status stands, from a set that may grow: a state that the program does not know is read as one that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusState {
    /// It has not finished.
    Pending,
    /// It finished, and found nothing wrong.
    Passed,
    /// It was passed over, by the rule that runs it.
    Skipped,
    /// It was stopped before it finished.
    Cancelled,
    /// It finished, and found something wrong.
    Failed,
}

impl Grows for StatusState {}

/// An open thread: a conversation on a pull, by the account that opened it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thread {
    /// The account that opened it.
    pub by: Account,
}

/// A review: an account's word on a pull as a whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Review {
    /// The account that gave it.
    pub by: Account,
    /// What it says, under the key `said`, with what holds in it beside it.
    #[serde(flatten)]
    pub said: Said,
}

/// What a review says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "said", rename_all = "snake_case")]
pub enum Said {
    /// The pull may merge, as far as the reviewer is concerned.
    Approved,
    /// The pull needs changes first.
    ChangesAsked,
    /// The reviewer's earlier review was taken back.
    Dismissed {
        /// What was taken back, and by whom. Absent where the forge did not say.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dismissal: Option<Dismissal>,
    },
}

/// A dismissal: what it took back, and the account that took it back, with that account's rights.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dismissal {
    /// What the dismissed review had said.
    pub was: Was,
    /// The account that dismissed it.
    pub by: Account,
    /// That account's rights in the pull's repository.
    pub rights: Rights,
}

/// What a dismissed review had said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Was {
    /// An approval.
    Approved,
    /// A request for changes.
    ChangesAsked,
}

/// What an account may do in a repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rights {
    /// One of the owner's own people, who may write to it.
    Write,
    /// One of the owner's own people, who may only read it.
    Read,
    /// A collaborator from outside, who is none of the owner's own people, whatever they may do.
    Outside,
}

impl Sample for PullRead {
    /// Returns an open pull of the program's, with a status of each state, an open thread and a dismissed request for changes; one whose dismissal the forge did not say; a merged pull; and a closed one.
    fn samples() -> Vec<Self> {
        let pull = PullRef {
            repository: RepositoryName::named("multistable/firstorder"),
            number: PullNumber::numbered(12),
        };
        let person = Account::Person(Login::named("ada"));
        let status = |state: StatusState, at: Option<Time>| NamedStatus {
            name: StatusName::named("ci-ok"),
            state: Open::Known(state),
            at,
        };
        let open = OpenPull {
            author: Account::Bot(Login::named("firstorder")),
            draft: false,
            fork: false,
            base: BranchName::named("main"),
            main: BranchName::named("main"),
            behind: 3,
            conflict: false,
            statuses: vec![
                status(StatusState::Pending, None),
                status(StatusState::Passed, Some(Time::sample())),
                status(StatusState::Skipped, Some(Time::sample())),
                status(StatusState::Cancelled, Some(Time::sample())),
                status(StatusState::Failed, Some(Time::sample())),
            ],
            threads: vec![Thread { by: person.clone() }],
            reviews: vec![
                Review {
                    by: person.clone(),
                    said: Said::ChangesAsked,
                },
                Review {
                    by: person.clone(),
                    said: Said::Dismissed {
                        dismissal: Some(Dismissal {
                            was: Was::ChangesAsked,
                            by: person.clone(),
                            rights: Rights::Write,
                        }),
                    },
                },
            ],
        };
        let unsaid = OpenPull {
            reviews: vec![Review {
                by: person,
                said: Said::Dismissed { dismissal: None },
            }],
            ..open.clone()
        };
        [
            PullState::Open(open),
            PullState::Open(unsaid),
            PullState::Merged,
            PullState::Closed,
        ]
        .into_iter()
        .map(|state| Self {
            pull: pull.clone(),
            state,
        })
        .collect()
    }
}
