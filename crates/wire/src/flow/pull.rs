// SPDX-License-Identifier: Apache-2.0
//! A card's pull lines (of the log): the engine found that a pull that a link ties to the card opened, merged, or closed without merging.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::LinkId;
use crate::landing::{Account, BranchName, Commit, Login, PullNumber, PullRef, RepositoryName};
use crate::sample::Sample;

/// The payload of `pull.opened`: the engine found open a pull that a link ties to the card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PullOpened {
    /// The link that ties the pull to the card.
    pub link: LinkId,
    /// The pull.
    pub pull: PullRef,
    /// The branch that it merges from.
    pub branch: BranchName,
    /// The account that opened it.
    pub author: Account,
}

/// The payload of `pull.merged`: the engine found merged a pull that a link ties to the card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PullMerged {
    /// The link that ties the pull to the card.
    pub link: LinkId,
    /// The commit that its merge made.
    pub commit: Commit,
}

/// The payload of `pull.closed`: the engine found closed without merging a pull that a link ties to the card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PullClosed {
    /// The link that ties the pull to the card.
    pub link: LinkId,
}

impl Sample for PullOpened {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
            pull: PullRef {
                repository: RepositoryName::named("multistable/firstorder"),
                number: PullNumber::numbered(12),
            },
            branch: BranchName::named("the-engines-lease"),
            author: Account::Person(Login::named("ada")),
        }]
    }
}

impl Sample for PullMerged {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
            commit: Commit::named("4b825dc642cb6eb9a060e54bf8d69288fbee4904"),
        }]
    }
}

impl Sample for PullClosed {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
        }]
    }
}
