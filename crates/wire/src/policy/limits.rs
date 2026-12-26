// SPDX-License-Identifier: Apache-2.0
//! The file `limits.toml`: the policy's limits, which no program obeys yet.
//!
//! The file may be absent, and so may each table and each key of it: a limit that the policy does not say is its type's default, the one place in the code that sets it. What a limit means is the page's of the context that judges by it: the least that a turn may start with is flow's, and law 30 of `docs/spec/flow.md` states it and its default.

use std::fmt::{self, Formatter};

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::flow::UsdMicros;
use crate::policy::dollars::dollars;
use crate::sample::Sample;

/// The file `limits.toml`: the limits, each in the table of what it limits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    /// The limits of a turn. Absent where each is its default.
    #[serde(deserialize_with = "turn")]
    pub turn: TurnLimits,
}

/// The limits of a turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TurnLimits {
    /// The least money that a turn may start with, in US dollars. Absent where it is its default.
    #[serde(rename = "least_dollars")]
    pub least: LeastToStart,
}

/// The least money that a turn may start with, which is more than nothing: under a least of nothing no level would ever be at its budget, and a turn could begin with nothing to spend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeastToStart(UsdMicros);

impl LeastToStart {
    /// Returns `amount` as the least that a turn may start with, which is none where it is nothing.
    #[must_use]
    pub fn new(amount: UsdMicros) -> Option<Self> {
        (amount > UsdMicros::default()).then_some(Self(amount))
    }

    /// Returns the amount.
    #[must_use]
    pub const fn get(self) -> UsdMicros {
        self.0
    }
}

impl Default for LeastToStart {
    /// Returns 1 US dollar: a turn with less would end before it had done anything worth keeping.
    fn default() -> Self {
        // Unwrapped as the program is compiled, so no run of it can meet the panic.
        const DEFAULT: UsdMicros = UsdMicros::new(1_000_000).unwrap();
        Self(DEFAULT)
    }
}

impl<'de> Deserialize<'de> for LeastToStart {
    /// Reads the amount as a policy file writes one, which is more than nothing.
    fn deserialize<D: Deserializer<'de>>(written: D) -> Result<Self, D::Error> {
        dollars(written).map(Self)
    }
}

/// Reads the table `[turn]`, and refuses any other value in its place: a list would else be read by position, with no limit named.
fn turn<'de, D: Deserializer<'de>>(written: D) -> Result<TurnLimits, D::Error> {
    written.deserialize_any(Turn)
}

/// Reads the limits of a turn from a table alone.
struct Turn;

impl<'de> Visitor<'de> for Turn {
    type Value = TurnLimits;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .write_str("the table `[turn]`, with each limit under its key, as `least_dollars = 2`")
    }

    fn visit_map<A: MapAccess<'de>>(self, table: A) -> Result<TurnLimits, A::Error> {
        TurnLimits::deserialize(MapAccessDeserializer::new(table))
    }
}

impl Sample for Limits {
    /// Returns the limits that an absent file gives, each its default; and limits whose least that a turn may start with is a dollar and a half.
    fn samples() -> Vec<Self> {
        let written = UsdMicros::new(1_500_000)
            .and_then(LeastToStart::new)
            .map(|least| Self {
                turn: TurnLimits { least },
            });
        std::iter::once(Self::default()).chain(written).collect()
    }
}
