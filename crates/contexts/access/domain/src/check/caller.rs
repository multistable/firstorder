// SPDX-License-Identifier: Apache-2.0
//! What the check is handed of whoever asks: the caller, its grants, what its kind or its object declares, and, where it cites a person's words, that person and their grants.

use std::collections::BTreeSet;

use wire::Open;
use wire::access::{At, Caller, GrantGiven, OrganisationId, Permission};
use wire::board::{ActorId, BoardId};

use crate::DefaultRole;

/// A role given at a place. A guest's is given at the board of the desk where a connector admitted them, by a grant that no row holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// The role given.
    pub role: DefaultRole,
    /// Where it is given.
    pub at: At,
}

impl Grant {
    /// Returns the grant that the line `given` gave: its role at its place. A role whose id the program does not know, or a place that it does not know, as one that a newer release gives, gives nothing, so the answer is none.
    #[must_use]
    pub fn of(given: &GrantGiven) -> Option<Self> {
        let role = DefaultRole::read(&given.role)?;
        match &given.at {
            Open::Known(at) => Some(Self {
                role,
                at: at.clone(),
            }),
            Open::Unknown(_) => None,
        }
    }
}

/// A person whose own words a caller cites, as a turn cites them to accept, to waive or to withdraw: the caller is then checked as that person, for those three acts alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cited {
    /// The person whose words they are.
    pub actor: ActorId,
    /// The person's grants.
    pub grants: Vec<Grant>,
}

/// Whoever asks, as the check is handed them: the caller, the organisation that its credential names, its grants, and what its kind or its object declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallerGrants {
    /// The caller.
    pub caller: Caller,
    /// The organisation that the caller's credential names.
    pub organisation: OrganisationId,
    /// The grants of the caller's person or extension. A turn's are none: its kind's permissions are what it declares.
    pub grants: Vec<Grant>,
    /// What a turn's kind or an extension's object declares that it may do: the ceiling of each. Read for those two alone.
    pub declared: BTreeSet<Permission>,
    /// The person whose words the caller cites, where it cites some.
    pub cited: Option<Cited>,
    /// The board of a turn's own card, on which it may create a card and search as its kind declares; none for every other caller.
    pub board: Option<BoardId>,
}
