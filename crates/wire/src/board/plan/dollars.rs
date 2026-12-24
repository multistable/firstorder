// SPDX-License-Identifier: Apache-2.0
//! An amount of a plan's money, in whole US dollars: its budget, and the ceiling that a policy sets on one.

use std::fmt::{self, Display, Formatter};
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An amount of money in whole US dollars, from 1, which a plan's budget and a policy's ceiling on one are written in.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
#[schemars(inline)]
pub struct Dollars(NonZeroU32);

impl Dollars {
    /// Returns the amount of `n` US dollars, which is none where `n` is 0.
    #[must_use]
    pub const fn new(n: u32) -> Option<Self> {
        match NonZeroU32::new(n) {
            Some(n) => Some(Self(n)),
            None => None,
        }
    }
}

impl Display for Dollars {
    /// Writes the whole number of dollars, as `400`.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}
