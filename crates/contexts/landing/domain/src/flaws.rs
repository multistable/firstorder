// SPDX-License-Identifier: Apache-2.0
//! What keeps the pulls of a card from being one change that may merge, as law 4 of landing's page states.

use std::collections::{BTreeMap, BTreeSet};

use wire::landing::{Account, Login, PullNumber, PullRead, PullRef, PullState, RepositoryName};
use wire::policy::Repositories;

use crate::who_acts::WhoActs;

/// A flaw of a change: what keeps the pulls of a card from being one change that may merge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Flaw {
    /// The card has no pull: none is open, none merged, and none is unread.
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
    /// A pull closed without merging, while no pull is open and another merged.
    Closed(PullRef),
    /// Two or more pulls open in one repository.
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
            | Self::Closed(_) => WhoActs::Person,
        }
    }
}

/// Returns the flaws of the change whose pulls are `reads`, as read, and `unread`, which the read did not reach, under `table`, where the program's own account is `program`. The flaws come in this order: no pull, alone; then each pull's, in the order of its repository's name and its number; then several open in one repository, in the order of the repositories' names. Empty where the pulls are one change that may merge.
#[must_use]
pub fn flaws(
    reads: &[PullRead],
    unread: &[PullRef],
    table: &Repositories,
    program: &Login,
) -> Vec<Flaw> {
    let named: BTreeSet<&RepositoryName> = table.repository.iter().map(|it| &it.name).collect();
    let open = reads.iter().filter(|read| match read.state {
        PullState::Open(_) => true,
        PullState::Merged | PullState::Closed => false,
    });
    let merged = reads.iter().any(|read| match read.state {
        PullState::Merged => true,
        PullState::Open(_) | PullState::Closed => false,
    });
    let opened = open.clone().count();
    if opened == 0 && unread.is_empty() && !merged {
        return vec![Flaw::NoPull];
    }
    let mut each: BTreeMap<&PullRef, Vec<Flaw>> = BTreeMap::new();
    for pull in unread {
        let flaw = if named.contains(&pull.repository) {
            Flaw::Unread(pull.clone())
        } else {
            Flaw::Unnamed(pull.clone())
        };
        each.entry(pull).or_default().push(flaw);
    }
    for read in reads {
        let found = match &read.state {
            PullState::Open(_) if !named.contains(&read.pull.repository) => {
                vec![Flaw::Unnamed(read.pull.clone())]
            }
            PullState::Open(pull) => [
                pull.draft.then(|| Flaw::Draft(read.pull.clone())),
                (pull.base != pull.main).then(|| Flaw::OtherBase(read.pull.clone())),
                pull.fork.then(|| Flaw::Fork(read.pull.clone())),
                match &pull.author {
                    Account::Bot(login) if login != program => {
                        Some(Flaw::OtherBot(read.pull.clone()))
                    }
                    Account::Bot(_) | Account::Person(_) => None,
                },
            ]
            .into_iter()
            .flatten()
            .collect(),
            PullState::Closed if opened == 0 && merged => vec![Flaw::Closed(read.pull.clone())],
            PullState::Closed | PullState::Merged => Vec::new(),
        };
        each.entry(&read.pull).or_default().extend(found);
    }
    let mut several: BTreeMap<&RepositoryName, Vec<PullNumber>> = BTreeMap::new();
    for read in open.filter(|read| named.contains(&read.pull.repository)) {
        several
            .entry(&read.pull.repository)
            .or_default()
            .push(read.pull.number);
    }
    let several = several
        .into_iter()
        .filter(|(_, pulls)| pulls.len() > 1)
        .map(|(repository, mut pulls)| {
            pulls.sort_unstable();
            Flaw::Several {
                repository: repository.clone(),
                pulls,
            }
        });
    each.into_values().flatten().chain(several).collect()
}
