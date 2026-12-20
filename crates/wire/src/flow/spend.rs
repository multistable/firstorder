// SPDX-License-Identifier: Apache-2.0
//! A turn's spend: what it cost, in millionths of a US dollar.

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

/// What a turn is known to have cost, over all of its attempts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Spend {
    /// The cost, in millionths of a US dollar.
    pub usd_micros: UsdMicros,
}
