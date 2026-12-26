// SPDX-License-Identifier: Apache-2.0
//! A command's level: who meets the command first, by which a listing orders commands.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Serialize;

/// Names who meets a command of level `0` to `3` first, in the one phrase that the level's doc and the published description of levels both say. What a level's commands need is held of each command by the command line's census (`crates/cli/cli/tests/cli/census.rs`), under CLI-003: none names a command of a higher level than its own, so the reader who meets a command meets those that it names at its level or below. What one reaches is its own declaration, never its level's.
macro_rules! met {
    (0) => {
        "one person on one machine"
    };
    (1) => {
        "one person on a real repository"
    };
    (2) => {
        "a team"
    };
    (3) => {
        "those who run the program and study it"
    };
}

/// Says what a listing does with levels, in the one sentence that the type's doc and the published description of levels both say.
macro_rules! listed {
    () => {
        "The listing of the program or of a group shows the lowest level first, and no level before a lower one, so that a reader meets nothing of a higher level before a lower one."
    };
}

#[doc = concat!("Who meets a command first, from level 0, ", met!(0), ", to level 3, ", met!(3), ". ", listed!(), " It is published as its number, from 0 to 3, so that a reader orders levels as it orders numbers.")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(into = "u8")]
pub enum Level {
    #[doc = concat!("Level 0: met first by ", met!(0), ".")]
    Zero,
    #[doc = concat!("Level 1: met first by ", met!(1), ".")]
    One,
    #[doc = concat!("Level 2: met first by ", met!(2), ".")]
    Two,
    #[doc = concat!("Level 3: met first by ", met!(3), ".")]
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

/// A level is published as its number, bounded by the four levels, and described by who meets each first and by what a listing does with them, as the type's doc says them.
impl JsonSchema for Level {
    fn schema_name() -> Cow<'static, str> {
        "Level".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": concat!(
                "Who meets a command first, from 0 to 3: 0, ", met!(0),
                "; 1, ", met!(1),
                "; 2, ", met!(2),
                "; 3, ", met!(3),
                ". ", listed!(),
            ),
            "type": "integer",
            "minimum": 0,
            "maximum": 3,
        })
    }
}
