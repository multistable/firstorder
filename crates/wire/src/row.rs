// SPDX-License-Identifier: Apache-2.0
//! The rows of the workspace, as the program names them.
//!
//! `crates/map.toml` lists the same rows, in the same order and with the same sentences, and a test holds the two together.

use schemars::JsonSchema;
use serde::Serialize;

/// A folder of crates that import only from the rows below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "lowercase")]
pub enum Row {
    /// The program: it puts the parts together, and decides nothing.
    Hosts,
    /// One outside place each, joined to the published language.
    Connectors,
    /// The web pages: a person's way to the same commands.
    Pages,
    /// The commands, and the typed client.
    Cli,
    /// The four contexts: the parts that decide, each with its own words.
    Contexts,
    /// Closed languages and their readers, which know no word of the program.
    Mechanisms,
    /// The published language: every shape that leaves the program.
    Wire,
    /// Helpers that decide nothing and know no part of the program. Each crate does one thing.
    Utils,
}

impl Row {
    /// Every row, in the map's order: from the top down.
    pub const ALL: [Self; 8] = [
        Self::Hosts,
        Self::Connectors,
        Self::Pages,
        Self::Cli,
        Self::Contexts,
        Self::Mechanisms,
        Self::Wire,
        Self::Utils,
    ];
}
