// SPDX-License-Identifier: Apache-2.0
//! The engine's place in an organisation: how far it has followed the organisation's log, and how far it has taken what arrived for it.

use std::num::NonZeroU64;

use wire::board::Seq;

/// The number of the last arrival that the engine took, or set aside, in an organisation's inbox. Board numbers the arrivals; the store keeps the number as it is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Taken(NonZeroU64);

impl Taken {
    /// Returns the arrival numbered `number` as the last taken.
    #[must_use]
    pub const fn new(number: NonZeroU64) -> Self {
        Self(number)
    }

    /// Returns the arrival's number.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }
}

/// The engine's place in one organisation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The `seq` of the last line (of the log) that the engine followed. None where it has followed none.
    pub followed: Option<Seq>,
    /// The last arrival that the engine took, or set aside. None where there is none.
    pub taken: Option<Taken>,
}
