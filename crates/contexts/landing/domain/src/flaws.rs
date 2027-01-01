// SPDX-License-Identifier: Apache-2.0
//! What keeps the pulls of a card from being one change that may merge, as laws 4 and 27 of landing's page state.

use std::collections::{BTreeMap, BTreeSet};

use wire::landing::{Account, Login, OpenPull, PullNumber, PullRead, PullRef, RepositoryName};
use wire::policy::Repositories;

use crate::account::ours;
use crate::policy::{naming, requires_unknown};
use crate::pulls::{Pulled, Pulls};
use crate::who_acts::WhoActs;

/// A flaw of a change: what keeps the pulls of a card from being one change that may merge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Flaw {
    /// The card has no pull: the change names none.
    NoPull,
    /// A pull that the read did not reach.
    Unread(PullRef),
    /// An open or unread pull in a repository that `repositories.toml` does not name.
    Unnamed(PullRef),
    /// An open pull that is a draft.
    Draft(PullRef),
    /// An open pull that merges into another branch than its repository's main one.
    OtherBase(PullRef),
    /// An open pull whose branch stands in a fork.
    Fork(PullRef),
    /// An open pull that a bot opened, and not the program.
    OtherBot(PullRef),
    /// An open pull in a repository of which `repositories.toml` does not say which statuses it requires, so that what the pull must pass is not known.
    RequiredUnknown(PullRef),
    /// A pull closed without merging, in a repository that holds no other pull of the change that is open, merged or unread.
    Closed(PullRef),
    /// Two or more pulls open in one repository that `repositories.toml` names.
    Several {
        /// The repository.
        repository: RepositoryName,
        /// The open pulls' numbers, from the lowest.
        pulls: Vec<PullNumber>,
    },
}

impl Flaw {
    /// Returns who acts on it: nobody, on a pull that the read did not reach; the pulls' author, on several open in one repository; and a person who may write to the repository, on every other.
    #[must_use]
    pub const fn acts(&self) -> WhoActs {
        match self {
            Self::Unread(_) => WhoActs::Nobody,
            Self::Several {
                repository: _,
                pulls: _,
            } => WhoActs::Author,
            Self::NoPull
            | Self::Unnamed(_)
            | Self::Draft(_)
            | Self::OtherBase(_)
            | Self::Fork(_)
            | Self::OtherBot(_)
            | Self::RequiredUnknown(_)
            | Self::Closed(_) => WhoActs::Person,
        }
    }
}

/// Returns the flaws of the change whose pulls are `pulls`, under `table`, where the program's own account is `program`. The flaws come in this order: no pull, alone; then each pull's, in the order of its repository's name and its number, each closed pull on its own; then several open in one repository, in the order of the repositories' names. Empty where the pulls are one change that may merge.
#[must_use]
pub fn flaws(pulls: &Pulls, table: &Repositories, program: &Login) -> Vec<Flaw> {
    let open: Vec<&OpenPull> = pulls
        .each()
        .filter_map(|(_, pulled)| match pulled {
            Pulled::Read(PullRead::Open(open)) => Some(open),
            Pulled::Read(
                PullRead::Merged {
                    pull: _,
                    statuses: _,
                }
                | PullRead::Closed { pull: _ },
            )
            | Pulled::Unread => None,
        })
        .collect();
    let holding: BTreeSet<&RepositoryName> = pulls
        .each()
        .filter_map(|(pull, pulled)| match pulled {
            Pulled::Read(
                PullRead::Open(_)
                | PullRead::Merged {
                    pull: _,
                    statuses: _,
                },
            )
            | Pulled::Unread => Some(&pull.repository),
            Pulled::Read(PullRead::Closed { pull: _ }) => None,
        })
        .collect();
    if pulls.each().next().is_none() {
        return vec![Flaw::NoPull];
    }
    let each = pulls.each().flat_map(|(pull, pulled)| {
        let unnamed = naming(table, &pull.repository).next().is_none();
        match pulled {
            Pulled::Unread | Pulled::Read(PullRead::Open(_)) if unnamed => {
                vec![Flaw::Unnamed(pull.clone())]
            }
            Pulled::Unread => vec![Flaw::Unread(pull.clone())],
            Pulled::Read(PullRead::Open(open)) => marks(open, table, program),
            Pulled::Read(PullRead::Closed { pull: _ }) if !holding.contains(&pull.repository) => {
                vec![Flaw::Closed(pull.clone())]
            }
            Pulled::Read(
                PullRead::Closed { pull: _ }
                | PullRead::Merged {
                    pull: _,
                    statuses: _,
                },
            ) => Vec::new(),
        }
    });
    let mut several: BTreeMap<&RepositoryName, Vec<PullNumber>> = BTreeMap::new();
    for pull in open
        .iter()
        .filter(|open| naming(table, &open.pull.repository).next().is_some())
    {
        several
            .entry(&pull.pull.repository)
            .or_default()
            .push(pull.pull.number);
    }
    let several = several
        .into_iter()
        .filter(|(_, pulls)| pulls.len() > 1)
        .map(|(repository, pulls)| Flaw::Several {
            repository: repository.clone(),
            pulls,
        });
    each.chain(several).collect()
}

/// Returns the flaws of `open`, an open pull in a repository that `table` names, in this order: a draft, another base, a fork, another bot's, and one of which what it must pass is not known.
fn marks(open: &OpenPull, table: &Repositories, program: &Login) -> Vec<Flaw> {
    let pull = &open.pull;
    [
        open.draft.then(|| Flaw::Draft(pull.clone())),
        (open.base != open.main).then(|| Flaw::OtherBase(pull.clone())),
        open.fork.then(|| Flaw::Fork(pull.clone())),
        match &open.author {
            Account::Bot(_) => (!ours(&open.author, program)).then(|| Flaw::OtherBot(pull.clone())),
            Account::Person(_) => None,
        },
        requires_unknown(table, &pull.repository).then(|| Flaw::RequiredUnknown(pull.clone())),
    ]
    .into_iter()
    .flatten()
    .collect()
}
