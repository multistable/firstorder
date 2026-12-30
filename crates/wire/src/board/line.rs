// SPDX-License-Identifier: Apache-2.0
//! What a line of the log names beside its event, which the parts that read the log name too: its number, its spot, the number of the policy that judged it, and the door that its act came through.

use std::num::{NonZeroU32, NonZeroU64};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Grows;
use crate::board::CardId;

/// A line's spot: the card that it is about, and the card's revision after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Spot {
    /// The card that the line is about.
    pub card: CardId,
    /// The card's revision after the line: how many lines the card has, this one the last, from 1.
    pub revision: NonZeroU32,
}

/// The greatest whole number that every reader of JSON holds exactly, 2^53 − 1: a reader that keeps a number as a double, as JavaScript does, rounds one past it. Each whole number wider than 32 bits stops here, in its type and in its schema alike.
pub const GREATEST_EXACT: u64 = (1 << 53) - 1;

/// A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "NonZeroU64")]
pub struct Seq(#[schemars(range(max = 9_007_199_254_740_991_u64))] NonZeroU64);

impl Seq {
    /// Returns the line's number `n`, which is none where `n` is 0 or past [`GREATEST_EXACT`].
    #[must_use]
    pub const fn new(n: u64) -> Option<Self> {
        if n > GREATEST_EXACT {
            return None;
        }
        match NonZeroU64::new(n) {
            Some(n) => Some(Self(n)),
            None => None,
        }
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }
}

impl TryFrom<NonZeroU64> for Seq {
    type Error = String;

    /// Reads a line's number, which is at most [`GREATEST_EXACT`].
    fn try_from(n: NonZeroU64) -> Result<Self, String> {
        Self::new(n.get()).ok_or_else(|| {
            format!("{n} is no line's number: a line's number is at most {GREATEST_EXACT}.")
        })
    }
}

/// A line's number as a store's column holds it, a signed number of 64 bits: a number up to [`GREATEST_EXACT`] is the same number there.
impl From<Seq> for i64 {
    fn from(seq: Seq) -> Self {
        seq.0.get().cast_signed()
    }
}

/// The number of a policy that the install took, from 1. A policy with a greater number was taken later.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct PolicyNumber(NonZeroU32);

impl PolicyNumber {
    /// Returns the policy numbered `n`.
    #[must_use]
    pub const fn new(n: NonZeroU32) -> Self {
        Self(n)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU32 {
        self.0
    }
}

/// The door through which an act came, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Via {
    /// The web page.
    Page,
    /// A person's command line.
    Cli,
    /// An agent on a person's own machine.
    Laptop,
    /// An agent that the program started, in a pod of its own.
    Turn,
    /// The connector to Linear, for the person it heard.
    Linear,
    /// The connector to Slack, for the person it heard.
    Slack,
    /// An extension.
    Extension,
    /// An automation: a program of the organisation's own, such as its CI.
    Automation,
    /// The program itself, on its own account.
    Engine,
}

impl Grows for Via {}
