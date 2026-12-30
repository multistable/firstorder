// SPDX-License-Identifier: Apache-2.0
//! What the check is handed of whoever asks: the caller, its grants, what its kind or its object declares, and, where it cites a person's words, that person and their grants.

use std::collections::BTreeSet;

use wire::Open;
use wire::access::{At, Caller, GrantGiven, OrganisationId, Permission, To};
use wire::board::{ActorId, BoardId};

use crate::DefaultRole;

/// A role given at a place. Three sorts are held by no row: a guest's at the board of the desk where a connector admitted them; at the organisation, the one that the policy's people file implies for each person, a guest's for whoever it does not list; and an automation's, `admin` at the organisation, which its being one implies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// The role given.
    pub role: DefaultRole,
    /// Where it is given.
    pub at: At,
}

impl Grant {
    /// Returns the grant that the line `given` gives `whom`, for whom it is read: its role at its place. A line that is to another, or that says whom it is to in a way that the program does not know, gives `whom` nothing, and nor does one whose role's id or whose place the program does not know, as a newer release may write each: the answer is then none.
    ///
    /// This function answers for the line being to `whom`. Its caller answers for `whom` being the one whose grants it hands the check, who asks or whose words are cited, since a grant, once read, names nobody.
    #[must_use]
    pub fn of(given: &GrantGiven, whom: To) -> Option<Self> {
        if given.to != Open::Known(whom) {
            return None;
        }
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
    /// The grants of the caller's person or extension, or the one that an automation holds by being one. A turn's are none: its kind's permissions are what it declares.
    pub grants: Vec<Grant>,
    /// What a turn's kind or an extension's object declares that it may do: the ceiling of each. Read for those two alone.
    pub declared: BTreeSet<Permission>,
    /// The person whose words the caller cites, where it cites some.
    pub cited: Option<Cited>,
    /// The board of a turn's own card, on which it may create a card and search as its kind declares; none for every other caller.
    pub board: Option<BoardId>,
}
