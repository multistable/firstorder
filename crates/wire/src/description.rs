// SPDX-License-Identifier: Apache-2.0
//! The program's description, and one command's, whole: the result of `describe`.

use schemars::JsonSchema;
use serde::Serialize;

use crate::{CommandWhole, Context, Layer, Row, Sample};

/// What the program says of itself, and of the command that it is asked about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Description {
    /// The program's name.
    pub name: &'static str,
    /// The program's version.
    pub version: &'static str,
    /// The rows that the program's code is laid out in, from the top down. One is listed before it has code.
    pub rows: &'static [Row],
    /// The contexts that the program is designed in, from the top down. One is listed before it has code.
    pub contexts: &'static [Context],
    /// The layers that each context's code is laid out in, from the top down. One is listed before it has code. Absent from the answer of an older program.
    #[serde(skip_serializing_if = "<[Layer]>::is_empty")]
    pub layers: &'static [Layer],
    /// The command asked about, whole. Absent where none was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<CommandWhole>,
}

impl Description {
    /// Returns the description of the program at `version`, with no command.
    ///
    /// # Examples
    ///
    /// ```
    /// let described = firstorder_wire::Description::of("1.2.3");
    /// assert_eq!((described.name, described.version), ("firstorder", "1.2.3"));
    /// ```
    #[must_use]
    pub const fn of(version: &'static str) -> Self {
        Self {
            name: "firstorder",
            version,
            rows: Row::ALL,
            contexts: Context::ALL,
            layers: Layer::ALL,
            command: None,
        }
    }
}

impl Sample for Description {
    /// Returns the program described, and the program with one command whole.
    fn samples() -> Vec<Self> {
        let program = Self::of("0.1.0");
        let command = Self {
            command: Some(CommandWhole::sample()),
            ..program.clone()
        };
        vec![program, command]
    }
}
