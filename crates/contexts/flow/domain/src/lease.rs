// SPDX-License-Identifier: Apache-2.0
//! The engine's lease: the right to act as the engine, which one engine of the fleet has at a time, until a time.

use std::num::NonZeroU64;

use wire::Time;

/// How many seconds a lease lasts after the time of the unit that claimed it or last renewed it.
pub const LEASE_SECONDS: u32 = 45;

/// How many seconds apart the engine's beats begin at most, each renewing its lease, and how long after it last asked for the lease a beat that runs long renews it: an engine whose renewals fail three times in a row, each within its period, still holds its lease at the fourth.
pub const RENEW_SECONDS: u32 = 10;

/// The number of a lease, from 1: a lease claimed later has a greater number, and no number is given twice, so that a number names one engine's lease.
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

/// A lease, as the engine that claimed it knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lease {
    /// Its number.
    pub number: LeaseNumber,
    /// When it runs out, unless its engine renews it or gives it back before then.
    pub until: Time,
}
