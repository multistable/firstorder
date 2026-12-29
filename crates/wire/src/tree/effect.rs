// SPDX-License-Identifier: Apache-2.0
//! A command's effect: what it does to what it reaches.

use schemars::JsonSchema;
use serde::Serialize;

/// What a command does to what it reaches, said of the worst that it can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "lowercase")]
pub enum Effect {
    /// It changes nothing.
    Reads,
    /// It makes or changes something, and destroys nothing: what it takes away, a later command can add again.
    Writes,
    /// It takes away something that no later command can add again.
    Destroys,
}
