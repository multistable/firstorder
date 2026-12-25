// SPDX-License-Identifier: Apache-2.0
//! A command's level: who meets it first.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Serialize;

/// Who meets a command first, from one person on one machine to those who run the program: nothing of a higher level is needed at a lower one, nor shown before it. It is published as its number, from 0 to 3, so that a reader orders levels as it orders numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(into = "u8")]
pub enum Level {
    /// Level 0: one person on one machine, who needs nothing but a request, and meets a card and what is done to it.
    Zero,
    /// Level 1: one person who works on a real repository, and meets the repository and its checks.
    One,
    /// Level 2: a team, which meets its members and how their work is shared.
    Two,
    /// Level 3: those who run the program and study it, who meet the policy and the program's own tools, and write everything as code.
    Three,
}

impl From<Level> for u8 {
    fn from(level: Level) -> Self {
        match level {
            Level::Zero => 0,
            Level::One => 1,
            Level::Two => 2,
            Level::Three => 3,
        }
    }
}

/// A level is published as its number, bounded by the four levels, as each level's own sentence says it.
impl JsonSchema for Level {
    fn schema_name() -> Cow<'static, str> {
        "Level".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "Who meets a command first, from 0 to 3: 0, one person on one machine; 1, one person who works on a real repository; 2, a team; 3, those who run the program and study it. Nothing of a higher level is needed at a lower one, nor shown before it.",
            "type": "integer",
            "minimum": 0,
            "maximum": 3,
        })
    }
}
