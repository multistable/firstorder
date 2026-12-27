// SPDX-License-Identifier: Apache-2.0
//! The numbers by which a card's turns and sessions are named, each counted for its card from 1, and a turn's attempts, counted for their turn from 1: so the program names each without drawing an id, and names the same one when it asks again.

use std::fmt::{self, Display, Formatter};
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The number of a turn on its card, from 1. A turn with a greater number began later.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct TurnNumber(NonZeroU32);

impl TurnNumber {
    /// The first turn of a card.
    pub const FIRST: Self = Self(NonZeroU32::MIN);

    /// Returns the turn numbered `n`.
    #[must_use]
    pub const fn new(n: NonZeroU32) -> Self {
        Self(n)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU32 {
        self.0
    }

    /// Returns the number of the turn after this one, which stays at the greatest number once it is reached.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl Display for TurnNumber {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}

/// The number of an attempt at its turn, from 1. Each attempt after the first has the number after the one before it.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct AttemptNumber(NonZeroU32);

impl AttemptNumber {
    /// The first attempt of a turn, which begins with the turn.
    pub const FIRST: Self = Self(NonZeroU32::MIN);

    /// Returns the attempt numbered `n`.
    #[must_use]
    pub const fn new(n: NonZeroU32) -> Self {
        Self(n)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU32 {
        self.0
    }

    /// Returns the number of the attempt after this one, which stays at the greatest number once it is reached.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl Display for AttemptNumber {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}

/// The number of a session on its card, from 1. A session with a greater number opened later.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct SessionNumber(NonZeroU32);

impl SessionNumber {
    /// The first session of a card.
    pub const FIRST: Self = Self(NonZeroU32::MIN);

    /// Returns the session numbered `n`.
    #[must_use]
    pub const fn new(n: NonZeroU32) -> Self {
        Self(n)
    }

    /// Returns the number of the session after this one, which stays at the greatest number once it is reached.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}
