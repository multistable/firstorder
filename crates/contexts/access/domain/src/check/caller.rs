// SPDX-License-Identifier: Apache-2.0
//! What the check is handed of whoever asks: the caller, its grants, what its kind or its object declares, and, where it cites a person's words, that person and their grants.

use std::collections::BTreeSet;

use wire::access::{Caller, OrganisationId, Permission};
use wire::board::{ActorId, BoardId};

use crate::DefaultRole;

/// Where a grant gives its role: at the organisation, so on every board, or at one board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    /// The organisation, and so every board of it.
    Organisation,
    /// One board, and no other.
    Board(BoardId),
}

/// A role given at a place. A guest's is given at the board of the desk where a connector admitted them, by a grant that no row holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// The role given.
    pub role: DefaultRole,
    /// Where it is given.
    pub at: At,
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
