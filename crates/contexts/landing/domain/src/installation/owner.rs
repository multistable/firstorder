// SPDX-License-Identifier: Apache-2.0
//! Whether a person is the owner (of an account), from what the forge says of them: the one place where it is judged.

use super::{AccountId, AccountSort, InstallationAccount};

/// What the forge says that a person is in one organisation of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Membership {
    /// The organisation, by its number, which the forge says beside the rest, so that an organisation that took another's name is told from it.
    pub organisation: AccountId,
    /// Whether the membership stands.
    pub state: MembershipState,
    /// What it lets the person do there.
    pub role: MembershipRole,
}

/// Whether a membership stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MembershipState {
    /// It does.
    Active,
    /// It does not: the person was invited and has not accepted, or the program does not know the forge's word for it.
    Inactive,
}

/// What a membership lets a person do in the organisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MembershipRole {
    /// Everything: an owner's.
    Owner,
    /// Less than that, or something that the program does not know.
    Lesser,
}

impl InstallationAccount {
    /// Returns whether it is the own account of the person whom the forge numbers `person`. An organisation's is nobody's own.
    #[must_use]
    pub fn is_own_of(&self, person: AccountId) -> bool {
        match self.sort {
            AccountSort::Person => self.id == person,
            AccountSort::Organisation => false,
        }
    }

    /// Returns whether it is an organisation's that the person owns whose membership is `membership`: of that very organisation, by its number, standing, and an owner's. A person's own account is owned by no membership.
    #[must_use]
    pub fn is_owned_by(&self, membership: Membership) -> bool {
        match self.sort {
            AccountSort::Person => false,
            AccountSort::Organisation => self.id == membership.organisation && membership.owns(),
        }
    }
}

impl Membership {
    /// Returns whether the person owns the organisation that the membership is of.
    const fn owns(self) -> bool {
        match self.state {
            MembershipState::Active => match self.role {
                MembershipRole::Owner => true,
                MembershipRole::Lesser => false,
            },
            MembershipState::Inactive => false,
        }
    }
}
