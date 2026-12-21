// SPDX-License-Identifier: Apache-2.0
//! The engine's lease: the right to act for the install, which one engine holds at a time, until a time.

use std::num::NonZeroU64;

use wire::Time;

/// How many seconds a lease holds after the time of the unit that took it or last renewed it.
pub const LEASE_SECONDS: u32 = 45;

/// The number of a lease, from 1, counted for the install: a lease taken later has a greater number, and the number names the engine that holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LeaseNumber(NonZeroU64);

impl LeaseNumber {
    /// The first lease's number.
    pub const FIRST: Self = Self(NonZeroU64::MIN);

    /// Returns the lease numbered `n`.
    #[must_use]
    pub const fn new(n: NonZeroU64) -> Self {
        Self(n)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }
}

/// A lease, as the engine that took it holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lease {
    /// Its number.
    pub number: LeaseNumber,
    /// When it runs out, unless its engine renews it before then.
    pub until: Time,
}
