// SPDX-License-Identifier: Apache-2.0
//! What the caller can run next. It travels with every answer, so that an agent need not guess a command.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A command that can be run next.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NextAction {
    /// The command line. It runs as written or, with `params`, once each placeholder is filled.
    pub command: String,
    /// What running it does, in one sentence.
    pub description: String,
    /// What each placeholder of the command takes, by its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "BTreeMap<String, Param>")]
    pub params: Option<BTreeMap<String, Param>>,
}

impl NextAction {
    /// Returns a command that runs as it is written.
    #[must_use]
    pub fn literal(command: &str, description: &str) -> Self {
        Self {
            command: command.to_owned(),
            description: description.to_owned(),
            params: None,
        }
    }
}

/// What one placeholder of a command takes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Param {
    /// The value to give, known from this answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Scalar")]
    pub value: Option<Scalar>,
    /// What leaving it out means.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Scalar")]
    pub default: Option<Scalar>,
    /// The only values that it takes.
    #[serde(rename = "enum", skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Vec<String>")]
    pub choices: Option<Vec<String>>,
    /// What it means in the command.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub description: Option<String>,
}

/// A value that is written as one word of a command line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Scalar {
    /// A whole number.
    Number(i64),
    /// A text.
    Text(String),
}
