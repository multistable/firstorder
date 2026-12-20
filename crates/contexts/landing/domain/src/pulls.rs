// SPDX-License-Identifier: Apache-2.0
//! The pulls of one change, each named once: those read, and those that the read did not reach.
//!
//! They are made in one place, at the edge, where the reads come in; the maker refuses a pull named twice, read twice or read and unread, so that no rule ever picks one of two reads of a pull.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use wire::landing::{PullRead, PullRef};

/// The pulls of one change, each once, in the order of their repositories' names and their numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pulls(BTreeMap<PullRef, Pulled>);

/// What is known of one pull of a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Pulled {
    /// It was read.
    Read(PullRead),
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
    /// Refuses a change that names a pull twice, read twice or read and unread, with the first such pull in the order of `reads` and then of `unread`.
    pub fn new(reads: Vec<PullRead>, unread: Vec<PullRef>) -> Result<Self, NamedTwice> {
        let named = reads
            .into_iter()
            .map(|read| (read.pull().clone(), Pulled::Read(read)))
            .chain(unread.into_iter().map(|pull| (pull, Pulled::Unread)));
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
    pub(crate) fn each(&self) -> impl Iterator<Item = (&PullRef, &Pulled)> {
        self.0.iter()
    }
}
