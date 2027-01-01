// SPDX-License-Identifier: Apache-2.0
//! A log whose chain is broken, as a replay names it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::OrganisationId;
use crate::board::Seq;
use crate::open::{Grows, Open};
use crate::sample::Sample;

/// A log whose chain is broken, as a replay names it: the first line where it is, and how, and nothing else that the log holds. No line after that one is judged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct BrokenChain {
    /// The organisation whose log it is.
    pub organisation: OrganisationId,
    /// The number of the first line where the chain is broken.
    pub seq: Seq,
    /// How it is broken there.
    pub how: Open<HowBroken>,
}

/// How a log's chain is broken at a line, from a set that may grow. What a reader does with one that it does not know: takes the chain for broken at that line, and reports it as it came.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum HowBroken {
    /// The line's number is not the one after that of the line before it, or 1 where it starts the log: a line is missing before it.
    Number,
    /// The digest that the line carries of the line before it is not that line's.
    Prev,
    /// The digest that the line carries of itself is not that of what it says.
    Digest,
    /// The line's row holds a value that no line has.
    Unreadable,
    /// Every line that the log holds fits the one before it, and the last of them is not the one that the log's head names: a line was taken from the log's end, or its head was moved. The line named is the first that only one of the two reaches.
    Head,
}

impl Grows for HowBroken {}

impl Sample for BrokenChain {
    /// Returns a log with a line that was changed, and one with its last line taken away.
    fn samples() -> Vec<Self> {
        let named = |id, seq, how| {
            Some(Self {
                organisation: OrganisationId::named(id),
                seq: Seq::new(seq)?,
                how: Open::Known(how),
            })
        };
        let broken = [
            named("acme", 7, HowBroken::Digest),
            named("beta", 12, HowBroken::Head),
        ];
        broken.into_iter().flatten().collect()
    }
}
