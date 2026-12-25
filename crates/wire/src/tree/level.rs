// SPDX-License-Identifier: Apache-2.0
//! A command's level: who meets it first.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Serialize;

/// Says who meets a command of level `0` to `3` first, in the one sentence that the level's doc and the published description of levels both say.
macro_rules! meets {
    (0) => {
        "one person on one machine, who needs nothing but a request, and meets a card and what is done to it"
    };
    (1) => {
        "one person who works on a real repository, and meets the repository and its checks"
    };
    (2) => {
        "a team, which meets its members and how their work is shared"
    };
    (3) => {
        "those who run the program and study it, who meet the policy and the program's own tools, and write everything as code"
    };
}

/// Says what a listing does with levels, in the one sentence that the type's doc and the published description of levels both say.
macro_rules! listed {
    () => {
        "A listing shows the lowest level first, and no level before a lower one."
    };
}

#[doc = concat!("Who meets a command first, from one person on one machine to those who run the program. ", listed!(), " It is published as its number, from 0 to 3, so that a reader orders levels as it orders numbers.")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(into = "u8")]
pub enum Level {
    #[doc = concat!("Level 0: ", meets!(0), ".")]
    Zero,
    #[doc = concat!("Level 1: ", meets!(1), ".")]
    One,
    #[doc = concat!("Level 2: ", meets!(2), ".")]
    Two,
    #[doc = concat!("Level 3: ", meets!(3), ".")]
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

/// A level is published as its number, bounded by the four levels, and described by each level's own sentence and by what a listing does with them, as the type's doc says them.
impl JsonSchema for Level {
    fn schema_name() -> Cow<'static, str> {
        "Level".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": concat!(
                "Who meets a command first, from 0 to 3: 0, ", meets!(0),
                "; 1, ", meets!(1),
                "; 2, ", meets!(2),
                "; 3, ", meets!(3),
                ". ", listed!(),
            ),
            "type": "integer",
            "minimum": 0,
            "maximum": 3,
        })
    }
}
