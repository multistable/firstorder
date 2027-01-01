// SPDX-License-Identifier: Apache-2.0
//! The pulls of one change, each named once: those read, and those that the read did not reach.
//!
//! They are made in one place, at the edge, where the reads come in; the maker refuses a pull named twice, read twice or read and unread, so that no rule ever picks one of two reads of a pull.
//!
//! Beside them stands one pull of a card as it goes on: what stands on it, [`OnPull`], and what came on it since it was last told, [`Came`].

mod came;
mod on_pull;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use wire::landing::{PullRead, PullRef};

pub use came::{Came, News, Told, WordKind, came, unsure};
pub use on_pull::{Conflict, OnPull, Reviewed, Runs, Word, WordNumber, Wrote};

/// The pulls of one change, each once, in the order of their repositories' names and their numbers: each with its read, or none where the read did not reach it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pulls(BTreeMap<PullRef, Option<PullRead>>);

/// What is known of one pull of a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pulled<'a> {
    /// It was read.
    Read(&'a PullRead),
    /// The read did not reach it.
    Unread,
}

/// A pull that a change names twice, which the maker of [`Pulls`] refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedTwice {
    /// The pull.
    pub pull: PullRef,
}

impl Pulls {
    /// Returns the pulls of a change whose pulls read are `reads` and whose pulls that the read did not reach are `unread`.
    ///
    /// # Errors
    ///
    /// Refuses a change that names a pull twice, read twice or read and unread, with the pull whose second naming comes first, in the order of `reads` and then of `unread`: of `[1, 2, 2, 1]`, pull 2.
    pub fn new(reads: Vec<PullRead>, unread: Vec<PullRef>) -> Result<Self, NamedTwice> {
        let named = reads
            .into_iter()
            .map(|read| (read.pull().clone(), Some(read)))
            .chain(unread.into_iter().map(|pull| (pull, None)));
        let mut pulls = BTreeMap::new();
        for (pull, pulled) in named {
            match pulls.entry(pull) {
                Entry::Vacant(vacant) => {
                    vacant.insert(pulled);
                }
                Entry::Occupied(occupied) => {
                    return Err(NamedTwice {
                        pull: occupied.key().clone(),
                    });
                }
            }
        }
        Ok(Self(pulls))
    }

    /// Returns each pull with what is known of it, in the order of their repositories' names and their numbers.
    pub(crate) fn each(&self) -> impl Iterator<Item = (&PullRef, Pulled<'_>)> {
        self.0
            .iter()
            .map(|(pull, read)| (pull, read.as_ref().map_or(Pulled::Unread, Pulled::Read)))
    }
}
