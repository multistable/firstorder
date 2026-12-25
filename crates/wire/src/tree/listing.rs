// SPDX-License-Identifier: Apache-2.0
//! What the bare program and a group (of commands) alone answer: their groups and commands, the lowest level first.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Level;

/// What the program answers when it is run with no command's words, and what a group (of commands) answers alone: each group and each command that it holds, listed once, the lowest level first. A level is listed whole or not at all: the lowest always, and each above it while the listing holds twelve at most; `--detail full` lists every one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Listing {
    /// Each group and each command listed, the lowest level first.
    pub listed: Vec<Listed>,
    /// How many more `--detail full` lists: 0 where none is left out.
    pub more: u32,
}

impl Listing {
    /// The most entries that a listing holds where `--detail full` is not given, but for a lowest level that holds more: twelve, as the type's published sentence says.
    pub const MOST: usize = 12;
}

/// One group (of commands) or one command of a listing: a group, which `commands` counts, or a command, which `says` tells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Listed {
    /// The words that a caller types after the program's name to list the group, or to run the command.
    pub words: String,
    /// Who meets it first; a group's is the lowest of its commands'.
    pub level: Level,
    /// What the command does, in one sentence. Absent for a group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    /// How many commands the group holds. Absent for a command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commands: Option<u32>,
}
