// SPDX-License-Identifier: Apache-2.0
//! A command's level: where it stands in the order in which a listing shows commands.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Serialize;

/// Says where a listing shows a command of level `0` to `3` among the other levels, in the one sentence that the level's doc and the published description of levels both say. It says only that order. What a level's commands need is held of each command by the command line's census (`crates/cli/cli/tests/cli/census.rs`), under CLI-003: none names a command of a higher level than its own. What one reaches is its own declaration, never its level's.
macro_rules! placed {
    (0) => {
        "listed first, before every level above it"
    };
    (1) => {
        "listed after level 0, and before levels 2 and 3"
    };
    (2) => {
        "listed after levels 0 and 1, and before level 3"
    };
    (3) => {
        "listed last, after every level below it"
    };
}

/// Says what a listing does with levels, in the one sentence that the type's doc and the published description of levels both say.
macro_rules! listed {
    () => {
        "A listing shows the lowest level first, and no level before a lower one."
    };
}

#[doc = concat!("Where a command stands in the order in which a listing shows commands, from level 0, listed first, to level 3, listed last. ", listed!(), " It is published as its number, from 0 to 3, so that a reader orders levels as it orders numbers.")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(into = "u8")]
pub enum Level {
    #[doc = concat!("Level 0: ", placed!(0), ".")]
    Zero,
    #[doc = concat!("Level 1: ", placed!(1), ".")]
    One,
    #[doc = concat!("Level 2: ", placed!(2), ".")]
    Two,
    #[doc = concat!("Level 3: ", placed!(3), ".")]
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
                "Where a command stands in the order in which a listing shows commands, from 0 to 3: 0, ", placed!(0),
                "; 1, ", placed!(1),
                "; 2, ", placed!(2),
                "; 3, ", placed!(3),
                ". ", listed!(),
            ),
            "type": "integer",
            "minimum": 0,
            "maximum": 3,
        })
    }
}
