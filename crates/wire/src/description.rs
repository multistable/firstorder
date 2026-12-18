// SPDX-License-Identifier: Apache-2.0
//! The program's description: the result of `describe`.

use schemars::JsonSchema;
use serde::Serialize;

use crate::{Context, Layer, Row};

/// What the program says of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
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
}

impl Description {
    /// Returns the description of the program at `version`.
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
            rows: &Row::ALL,
            contexts: &Context::ALL,
            layers: &Layer::ALL,
        }
    }
}
