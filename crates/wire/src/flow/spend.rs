// SPDX-License-Identifier: Apache-2.0
//! The spend of a turn, or of one attempt of it: what it cost, in millionths of a US dollar.

use std::num::NonZeroU64;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::GREATEST_EXACT;

/// An amount of money, in whole millionths of a US dollar, from 0 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
)]
#[serde(try_from = "u64")]
pub struct UsdMicros(#[schemars(range(max = 9_007_199_254_740_991_u64))] u64);

impl UsdMicros {
    /// Returns the amount of `n` millionths of a US dollar, which is none past [`GREATEST_EXACT`].
    #[must_use]
    pub const fn new(n: u64) -> Option<Self> {
        if n > GREATEST_EXACT {
            return None;
        }
        Some(Self(n))
    }

    /// Returns the sum of this amount and `other`, which stays at the greatest amount once it reaches it.
    #[must_use]
    pub const fn saturating_add(self, other: Self) -> Self {
        let sum = self.0.saturating_add(other.0);
        if sum > GREATEST_EXACT {
            return Self(GREATEST_EXACT);
        }
        Self(sum)
    }

    /// Returns this amount less `other`, which stays at nothing once it reaches it.
    #[must_use]
    pub const fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    /// Returns this amount times `by`, divided by `over` and rounded down to a whole millionth, which stays at the greatest amount once it reaches it. The product is taken whole before the division, so nothing is lost to rounding but the last millionth.
    #[must_use]
    pub fn scaled(self, by: u64, over: NonZeroU64) -> Self {
        let quotient = u128::from(self.0) * u128::from(by) / u128::from(over.get());
        match u64::try_from(quotient) {
            Ok(n) if n <= GREATEST_EXACT => Self(n),
            Ok(_) | Err(_) => Self(GREATEST_EXACT),
        }
    }
}

impl TryFrom<u64> for UsdMicros {
    type Error = String;

    /// Reads an amount, which is at most [`GREATEST_EXACT`] millionths of a US dollar.
    fn try_from(n: u64) -> Result<Self, String> {
        Self::new(n).ok_or_else(|| {
            format!(
                "{n} is no amount: an amount is at most {GREATEST_EXACT} millionths of a US dollar."
            )
        })
    }
}

/// An amount as a store's column holds it, a signed number of 64 bits: an amount up to [`GREATEST_EXACT`] is the same number there.
impl From<UsdMicros> for i64 {
    fn from(amount: UsdMicros) -> Self {
        amount.0.cast_signed()
    }
}

/// What a turn, or one attempt of it, is known to have cost. In `turn.ended` it is the whole turn's, over all of its attempts. In `attempt.lost`, and in what an attempt's end tells the program, it is that attempt's alone, and holds nothing of what the attempts before it spent, since the program adds those.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Spend {
    /// The cost, in millionths of a US dollar.
    pub usd_micros: UsdMicros,
}
