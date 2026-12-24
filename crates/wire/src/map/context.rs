// SPDX-License-Identifier: Apache-2.0
//! The contexts, as the program names them.
//!
//! `crates/map.toml` lists the same contexts, in the same order and with the same sentences. A test holds the two together, so that the program never names a part that the map lacks.

use schemars::JsonSchema;
use serde::Serialize;

/// A part of the program that decides, with its own words and its own code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "lowercase")]
pub enum Context {
    /// The analytical store of the work: its files, and the tables published from them.
    Lake,
    /// What happens next to a piece of work.
    Flow,
    /// Whether a change may merge, and merging it.
    Landing,
    /// What the work is, and what people decided about it.
    Board,
    /// Who is asking, and what they may do.
    Access,
}

impl Context {
    /// Every context, in the map's order: from the top down.
    pub const ALL: [Self; 5] = [
        Self::Lake,
        Self::Flow,
        Self::Landing,
        Self::Board,
        Self::Access,
    ];
}
