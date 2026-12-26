// SPDX-License-Identifier: Apache-2.0
//! What keeps an open pull from merging, of what the forge reports of it, as laws 1 to 3 of landing's page state: a required named status that has not passed, a conflict, being too far behind, an open thread, and a request for changes that stands.

mod reviews;

use std::collections::BTreeSet;

use wire::landing::{Account, OpenPull, StatusName, StatusRun, StatusState};
use wire::policy::{Merge, Repository};
use wire::{Open, Time};

use crate::who_acts::WhoActs;

use reviews::changes_asked;

/// The most commits that a pull's base may hold that the pull does not, where no queue tests the pull on the latest base.
pub const BEHIND_MOST: u32 = 20;

/// A status that keeps an open pull from merging now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// A required named status failed: the latest of its runs that ran failed, or none ran and one was cancelled.
    Failed(StatusName),
    /// A required named status has not reported, runs, or stands in a state that the program does not know.
    Waiting(StatusName),
    /// The pull conflicts with its base.
    Conflict,
    /// The pull is this many commits behind its base, more than [`BEHIND_MOST`], and no queue tests it.
    Behind(u32),
    /// A thread is open, by the account that opened it.
    Thread(Account),
    /// A person's request for changes stands, by their account.
    ChangesAsked(Account),
}

impl Status {
    /// Returns who acts on it: nobody, while a required status has not reported or runs; the thread's opener, on an open thread; and the pull's author, on every other.
    #[must_use]
    pub const fn acts(&self) -> WhoActs {
        match self {
            Self::Waiting(_) => WhoActs::Nobody,
            Self::Thread(_) => WhoActs::Opener,
            Self::Failed(_) | Self::Conflict | Self::Behind(_) | Self::ChangesAsked(_) => {
                WhoActs::Author
            }
        }
    }
}

/// Returns the statuses that keep `pull`, an open pull of `repository`, from merging, in this order: each required named status that has not passed, once, in the order of `required`; a conflict; being behind; each open thread, in the read's order; and each request for changes that stands, in the order of its reviewer's first review. Empty where nothing that the forge reports keeps it.
#[must_use]
pub fn statuses(pull: &OpenPull, repository: &Repository) -> Vec<Status> {
    kept(pull, &repository.required, repository.merge)
}

/// Returns the statuses that keep `pull` from merging, in [`statuses`]' order, where it owes the named statuses `required`, in their order, and its repository merges by `merge`.
pub(crate) fn kept(pull: &OpenPull, required: &[StatusName], merge: Merge) -> Vec<Status> {
    let mut seen = BTreeSet::new();
    let required = required
        .iter()
        .filter(|name| seen.insert(*name))
        .filter_map(|name| match standing(name, &pull.statuses) {
            Standing::Passed => None,
            Standing::Waiting => Some(Status::Waiting(name.clone())),
            Standing::Failed => Some(Status::Failed(name.clone())),
        });
    let conflict = pull.conflict.then_some(Status::Conflict);
    let behind = match merge {
        Merge::Direct => (pull.behind > BEHIND_MOST).then_some(Status::Behind(pull.behind)),
        Merge::Queue => None,
    };
    let threads = pull
        .threads
        .iter()
        .map(|thread| Status::Thread(thread.by.clone()));
    let asked = changes_asked(&pull.reviews)
        .into_iter()
        .map(Status::ChangesAsked);
    required
        .chain(conflict)
        .chain(behind)
        .chain(threads)
        .chain(asked)
        .collect()
}

/// How a run that ran ended, ordered so that, of two that finished at one time, the failed one is the greater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ran {
    /// It passed.
    Passed,
    /// It failed.
    Failed,
}

/// Where a named status stands, as law 1 reads a required one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    /// It passed.
    Passed,
    /// It has not reported, it runs, or one of its runs stands in a state that the program does not know.
    Waiting,
    /// It failed.
    Failed,
}

/// Returns where the named status `name` stands, among `statuses`: it waits where no run of the name has reported, where one runs, or where one stands in a state that the program does not know; else the latest run that ran decides, a run with no time counting as the earliest, and of runs that finished at one time a failed one; and where none ran, it passes where every run was skipped, and fails where one was cancelled.
pub(crate) fn standing(name: &StatusName, statuses: &[StatusRun]) -> Standing {
    let runs: Vec<&StatusRun> = statuses.iter().filter(|run| run.name == *name).collect();
    if runs.is_empty() {
        return Standing::Waiting;
    }
    let mut ran: Vec<(Option<Time>, Ran)> = Vec::new();
    let mut cancelled = false;
    for run in runs {
        match &run.state {
            Open::Unknown(_) => return Standing::Waiting,
            Open::Known(state) => match state {
                StatusState::Pending => return Standing::Waiting,
                StatusState::Passed => ran.push((run.at, Ran::Passed)),
                StatusState::Failed => ran.push((run.at, Ran::Failed)),
                StatusState::Skipped => {}
                StatusState::Cancelled => cancelled = true,
            },
        }
    }
    let failed = match ran.into_iter().max() {
        Some((_, Ran::Failed)) => true,
        Some((_, Ran::Passed)) => false,
        None => cancelled,
    };
    if failed {
        Standing::Failed
    } else {
        Standing::Passed
    }
}
