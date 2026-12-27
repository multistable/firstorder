// SPDX-License-Identifier: Apache-2.0
//! What the bare program and a group (of commands) alone answer: their groups and commands, the lowest level first; and what a search answers: the commands that fit it, the best first.

use schemars::JsonSchema;
use serde::Serialize;

use crate::{Level, Sample};

/// What the program answers when it is run with no command's words, and what a group (of commands) answers alone: each group and each command that it holds, listed once, the lowest level first. A level is listed whole or not at all: the lowest always, and each above it while the listing holds twelve at most; `--detail full` lists every one. A search answers it too, with each command that fits what it was asked, the best first whatever its level, twelve at most.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Listing {
    /// Each group and each command listed, the lowest level first; of a search, each command that fits, the best first.
    pub listed: Vec<Listed>,
    /// How many more there are: 0 where none is left out. `--detail full` lists them, but for a search's, which a search in other words may find.
    pub more: u32,
}

impl Listing {
    /// The most entries that a listing holds where `--detail full` is not given, but for a lowest level that holds more, and the most that a search lists: twelve, as the type's published sentence says.
    pub const MOST: usize = 12;
}

impl Sample for Listing {
    /// Returns one listing that leaves out two entries: a group, which leaves out `says`, and a command, which leaves out `commands`.
    fn samples() -> Vec<Self> {
        vec![Self {
            listed: vec![
                Listed {
                    words: "card".to_owned(),
                    level: Level::Zero,
                    says: None,
                    commands: Some(4),
                },
                Listed {
                    words: "describe".to_owned(),
                    level: Level::Zero,
                    says: Some("Describe the program and the parts that it is made of.".to_owned()),
                    commands: None,
                },
            ],
            more: 2,
        }]
    }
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
