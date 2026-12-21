// SPDX-License-Identifier: Apache-2.0
//! A pull as found: what the forge holds of one pull before any rule judges it, or the failure (of the forge) that says why it was not found, and what `dev read` answers of them.
//!
//! These shapes leave the program, so they are published, and a reader keeps what it does not know: the failure (of the forge) is a set that may grow. A pull as read, [`PullRead`](crate::landing::PullRead), is another shape: what landing judges of a pull, which only enters the program.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Time;
use crate::landing::{Account, BranchName, Commit, Login, PullNumber, PullRef, RepositoryName};
use crate::sample::Sample;

/// What the forge holds of one pull at one moment, before any rule judges it: its state (of a pull), and what says whose it is, where it stands and which cards it is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PullFound {
    /// The pull, by the repository and the number that it was asked by.
    pub pull: PullRef,
    /// Its state (of a pull), written under `state`, with the commit that its merge made beside it where it merged.
    #[serde(flatten)]
    pub state: PullState,
    /// Whether it is a draft, which its author has not yet offered to merge.
    pub draft: bool,
    /// Its latest commit, as the forge holds it for the pull, whether or not its branch still stands.
    pub latest: Commit,
    /// The branch that it was opened from.
    pub branch: BranchName,
    /// Whether its branch stands in another repository, a fork, rather than in its own.
    pub fork: bool,
    /// The account that opened it.
    pub author: Account,
    /// Its text (of a pull), as its author and its editors left it; empty where it has none.
    pub text: String,
}

/// The state (of a pull) as found: open, merged with the commit that its merge made, or closed without merging. A closed set: a pull on any forge is one of the three.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PullState {
    /// Open.
    Open,
    /// Merged into its base.
    Merged {
        /// The commit that its merge made on its base.
        commit: Commit,
    },
    /// Closed without merging.
    Closed,
}

/// Why the forge did not find one pull, from a set that may grow, written under `why`: each case says whether asking again may answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "why", rename_all = "snake_case")]
pub enum ForgeFailure {
    /// The forge knows no such pull, or knows the program and does not show it the pull, which it may answer alike. Asking again answers the same until the pull or the program's rights change.
    Missing,
    /// The forge refused the program's credentials, so that it does not know who asks. Asking again answers the same until they are mended.
    Refused,
    /// The forge takes no more of the program's questions until `until`. Asking again before then answers the same, and after it may answer.
    Limited {
        /// When the forge takes the program's questions again.
        until: Time,
    },
    /// The forge did not answer in time, failed as it answered, or limited the program's questions without saying until when. Asking again later may answer.
    Unreachable,
    /// The forge answered in a form that the program cannot read. Asking again answers the same until the forge or the program changes.
    Unreadable,
}

/// What `dev read` answers: for each pull asked, in the order asked, the pull as found or the failure (of the forge) that says why it was not found.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct ForgeAnswers(pub Vec<ForgeAnswer>);

/// What the forge answered of one pull asked: the pull as found, or the pull and why it was not found. A closed set: a pull asked is found or it is not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ForgeAnswer {
    /// The pull as found.
    Found(PullFound),
    /// The pull was not found.
    NotFound {
        /// The pull, as it was asked.
        pull: PullRef,
        /// Why the forge did not find it.
        failure: ForgeFailure,
    },
}

impl Sample for ForgeAnswers {
    /// Returns one answer that holds a pull of each state (of a pull) as found, the open one a person's draft from a fork with no text, and a pull not found for each failure (of the forge).
    fn samples() -> Vec<Self> {
        let pull = |n: u32| PullRef {
            repository: RepositoryName::named("multistable/firstorder"),
            number: PullNumber::numbered(n),
        };
        let found = |n: u32, state: PullState| PullFound {
            pull: pull(n),
            state,
            draft: false,
            latest: Commit::named("4b825dc642cb6eb9a060e54bf8d69288fbee4904"),
            branch: BranchName::named("reminder"),
            fork: false,
            author: Account::Bot(Login::named("firstorder")),
            text: "Mends the reminder.\n\nCard: FO-12".to_owned(),
        };
        let open = PullFound {
            draft: true,
            fork: true,
            author: Account::Person(Login::named("ada")),
            text: String::new(),
            ..found(12, PullState::Open)
        };
        let merged = PullState::Merged {
            commit: Commit::named("e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"),
        };
        let not_found = |n: u32, failure: ForgeFailure| ForgeAnswer::NotFound {
            pull: pull(n),
            failure,
        };
        vec![Self(vec![
            ForgeAnswer::Found(open),
            ForgeAnswer::Found(found(13, merged)),
            ForgeAnswer::Found(found(14, PullState::Closed)),
            not_found(15, ForgeFailure::Missing),
            not_found(16, ForgeFailure::Refused),
            not_found(
                17,
                ForgeFailure::Limited {
                    until: Time::sample(),
                },
            ),
            not_found(18, ForgeFailure::Unreachable),
            not_found(19, ForgeFailure::Unreadable),
        ])]
    }
}
