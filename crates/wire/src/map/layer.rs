// SPDX-License-Identifier: Apache-2.0
//! The layers of a context, as the program names them.
//!
//! `crates/map.toml` lists the same layers, in the same order and with the same sentences, and a test holds the two together.

use schemars::JsonSchema;
use serde::Serialize;

/// A level inside a context, whose code imports only from the layers below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    /// What callers come in by. It adapts a transport, and never decides.
    Api,
    /// Long coordination that keeps state.
    Processes,
    /// The use cases: they apply what the domain decides, and talk to ports.
    Application,
    /// The adapters: they implement the ports, and speak to outside systems.
    Infrastructure,
    /// The traits that the layers above call and infrastructure implements.
    Ports,
    /// The pure core: no clock, no network, no file and no randomness.
    Domain,
}

impl Layer {
    /// Every layer, in the map's order: from the top down.
    pub const ALL: [Self; 6] = [
        Self::Api,
        Self::Processes,
        Self::Application,
        Self::Infrastructure,
        Self::Ports,
        Self::Domain,
    ];
}
