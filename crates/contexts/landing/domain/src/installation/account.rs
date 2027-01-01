// SPDX-License-Identifier: Apache-2.0
//! The account (of an installation): whose repositories an installation covers, and which of them.

use wire::landing::Login;

/// An account of the forge, a person's or an organisation's, by the number that the forge gives it, which it keeps when it is renamed, and which is no other's when another takes its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountId(u64);

impl AccountId {
    /// Returns the account that the forge numbers `number`.
    #[must_use]
    pub const fn numbered(number: u64) -> Self {
        Self(number)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// The sort of an account (of an installation), which says what the forge is asked of whoever may own it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountSort {
    /// A person's own.
    Person,
    /// An organisation's of the forge's, which has owners of its own.
    Organisation,
}

/// The account (of an installation), as the forge says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallationAccount {
    /// Its number.
    pub id: AccountId,
    /// Its name there, for a person to read: nothing is found by it but the forge's own answer of who its members are.
    pub name: Login,
    /// Its sort.
    pub sort: AccountSort,
}

/// Which repositories of its account an installation covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Covers {
    /// Every one, those that the account makes later among them.
    All,
    /// Those that were chosen at the forge.
    Chosen,
}
