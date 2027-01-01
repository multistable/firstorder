// SPDX-License-Identifier: Apache-2.0
//! The order of a change's repositories, and when one has landed, as law 6 of landing's page states: the first repository in the table's order that has not landed is the one that a verdict judges.

use wire::landing::{OpenPull, PullRead, PullRef, StatusBeginning, StatusName, StatusRun};
use wire::object::RepositorySpec;
use wire::policy::Repositories;

use crate::pulls::{Pulled, Pulls};
use crate::statuses::{Standing, standing};
use crate::who_acts::WhoActs;

/// What keeps a merged pull's repository from having landed: its apply, which has not passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Apply {
    /// No named status whose name begins as the policy's `applied_by` says has reported on the commit that the merge made.
    Unreported(StatusBeginning),
    /// A named status of the apply has not finished, or stands in a state that the program does not know.
    Waiting(StatusName),
    /// A named status of the apply failed.
    Failed(StatusName),
}

impl Apply {
    /// Returns who acts on it: nobody, while the apply has not reported or runs; and a person who may write to the repository, where it failed, since the pull has merged and its author can no longer change it.
    #[must_use]
    pub const fn acts(&self) -> WhoActs {
        match self {
            Self::Unreported(_) | Self::Waiting(_) => WhoActs::Nobody,
            Self::Failed(_) => WhoActs::Person,
        }
    }
}

/// The first repository of a change, in the table's order, that has not landed.
#[derive(Debug)]
pub(crate) enum First<'a> {
    /// It holds an open pull, which the verdict judges.
    Open {
        /// What the repository's entry in the table says of it.
        repository: &'a RepositorySpec,
        /// The open pull.
        pull: &'a OpenPull,
    },
    /// The apply of one of its merged pulls at least has not passed, whatever is open beside it: each such pull, with what keeps its apply.
    Applying(Vec<(PullRef, Apply)>),
}

/// Returns the first repository of the change of `pulls`, in the order of `table`, that has not landed: where the repository names its apply, each merged pull whose apply has not passed, whatever is open beside it; else the open pull with the lowest number, a closed pull beside it being an earlier attempt. None where each repository of the change has landed. A repository that the table does not name is never in the order, and one whose pulls all closed, or one with a pull unread, is a flaw of the change, which the verdict judges first.
pub(crate) fn first<'a>(pulls: &'a Pulls, table: &'a Repositories) -> Option<First<'a>> {
    table.repository.iter().find_map(|entry| {
        let repository = &entry.spec;
        let reads = pulls.each().filter_map(|(pull, pulled)| match pulled {
            Pulled::Read(read) if pull.repository == repository.name => Some(read),
            Pulled::Read(_) | Pulled::Unread => None,
        });
        let mut open: Option<&OpenPull> = None;
        let mut merged: Vec<(&PullRef, &[StatusRun])> = Vec::new();
        for read in reads {
            match read {
                PullRead::Open(pull) => open = open.or(Some(pull)),
                PullRead::Merged { pull, statuses } => merged.push((pull, statuses)),
                PullRead::Closed { pull: _ } => {}
            }
        }
        let applying: Vec<(PullRef, Apply)> = repository
            .applied_by
            .iter()
            .flat_map(|applied_by| {
                merged.iter().flat_map(move |(pull, statuses)| {
                    applies(applied_by, statuses)
                        .into_iter()
                        .map(|apply| ((*pull).clone(), apply))
                })
            })
            .collect();
        if applying.is_empty() {
            open.map(|pull| First::Open { repository, pull })
        } else {
            Some(First::Applying(applying))
        }
    })
}

/// Returns what keeps the apply of a merge whose commit's named statuses are `statuses`, where the apply is reported by the named statuses whose names begin with `applied_by`: that none has reported; or each such name, once, in the order of its first run, that waits or failed, as law 1 reads a required named status. Empty where one at least reported and each passed: a status of the apply that has not reported is not known, and keeps nothing.
fn applies(applied_by: &StatusBeginning, statuses: &[StatusRun]) -> Vec<Apply> {
    let mut names: Vec<&StatusName> = Vec::new();
    for run in statuses {
        if run.name.as_str().starts_with(applied_by.as_str()) && !names.contains(&&run.name) {
            names.push(&run.name);
        }
    }
    if names.is_empty() {
        return vec![Apply::Unreported(applied_by.clone())];
    }
    names
        .into_iter()
        .filter_map(|name| match standing(name, statuses) {
            Standing::Passed => None,
            Standing::Waiting => Some(Apply::Waiting(name.clone())),
            Standing::Failed => Some(Apply::Failed(name.clone())),
        })
        .collect()
}
