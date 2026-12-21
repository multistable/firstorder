// SPDX-License-Identifier: Apache-2.0
//! A pull as found: what the forge holds of one pull, as landing reads it to tell its state and the cards that it is for.

use wire::landing::{Account, BranchName, Commit, PullRef};

/// What the forge holds of one pull at one moment, before any rule judges it: its state (of a pull), and what says whose it is, where it stands and which cards it is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The pull, by the repository and the number that it was asked by.
    pub pull: PullRef,
    /// Its state (of a pull).
    pub state: State,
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
    /// Its text, as its author and its editors left it; empty where it has none.
    pub text: String,
}

/// The state (of a pull) as found: open, merged with the commit that its merge made, or closed without merging.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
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
