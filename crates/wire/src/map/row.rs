// SPDX-License-Identifier: Apache-2.0
//! The rows of the workspace, as the program names them.
//!
//! `crates/map.toml` lists the rows of [`Row::ALL`], in the same order and with the same sentences, and a test holds the two together. A row that the map no longer lists stays a case here, out of `ALL`, because it was published.

use schemars::JsonSchema;
use serde::Serialize;

/// A folder of crates that import only from the rows below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "lowercase")]
pub enum Row {
    /// The program: it puts the parts together, and decides nothing.
    Hosts,
    /// The providers, a crate each, and the code that they share. A provider is an outside system where a board's people are met, which the program hears and tells.
    Desks,
    /// No crate stands in this row any longer: it is kept because it was published.
    Connectors,
    /// No crate stands in this row any longer: it is kept because it was published.
    Pages,
    /// The commands, the typed client, and the programs of a pool: its runner, a turn's host and its egress.
    Cli,
    /// The five contexts: the parts that decide, each with its own words.
    Contexts,
    /// Closed languages and their readers, which know no word of the program.
    Mechanisms,
    /// How a request over HTTP is read and its answer written, the same for every endpoint. It holds the form alone: it names no context, asks no store and judges no permission.
    Http,
    /// The published language: every shape that leaves the program.
    Wire,
    /// Helpers that decide nothing and know no part of the program. Each crate does one thing.
    Utils,
}

impl Row {
    /// Every row, in the map's order: from the top down.
    pub const ALL: &[Self] = &[
        Self::Hosts,
        Self::Desks,
        Self::Cli,
        Self::Contexts,
        Self::Mechanisms,
        Self::Http,
        Self::Wire,
        Self::Utils,
    ];
}
