// SPDX-License-Identifier: Apache-2.0
//! What keeps an open pull from merging, of what the forge reports of it, as laws 1 to 3 of landing's page state: a required named status that has not passed, a conflict, being too far behind, an open thread, and a request for changes that stands.

use std::collections::BTreeSet;

use wire::landing::{Account, NamedStatus, OpenPull, StatusName, StatusState};
use wire::policy::{Merge, Repository};
use wire::{Open, Time};

use crate::reviews::changes_asked;
use crate::who_acts::WhoActs;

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
    let mut seen = BTreeSet::new();
    let required = repository
        .required
        .iter()
        .filter(|name| seen.insert(*name))
        .filter_map(|name| required(name, &pull.statuses));
    let conflict = pull.conflict.then_some(Status::Conflict);
    let behind = match repository.merge {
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

/// Returns what keeps the pull of the required status `name`, among `statuses`: it waits where no run of the name has reported, where one runs, or where one stands in a state that the program does not know; else the latest run that ran decides, a run with no time counting as the earliest, and of runs that finished at one time a failed one; and where none ran, it passes where every run was skipped, and fails where one was cancelled.
fn required(name: &StatusName, statuses: &[NamedStatus]) -> Option<Status> {
    let runs: Vec<&NamedStatus> = statuses.iter().filter(|run| run.name == *name).collect();
    if runs.is_empty() {
        return Some(Status::Waiting(name.clone()));
    }
    let mut ran: Vec<(Option<Time>, Ran)> = Vec::new();
    let mut cancelled = false;
    for run in runs {
        match &run.state {
            Open::Unknown(_) => return Some(Status::Waiting(name.clone())),
            Open::Known(state) => match state {
                StatusState::Pending => return Some(Status::Waiting(name.clone())),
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
    failed.then(|| Status::Failed(name.clone()))
}
