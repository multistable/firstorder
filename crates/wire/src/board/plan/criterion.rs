// SPDX-License-Identifier: Apache-2.0
//! A plan's criteria: what its project will prove, each numbered, with its oracle, how it will be known.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Grows;

/// One criterion of a plan: a numbered statement of what will be proven, and how it will be known. A piece and a milestone name it by its number, so that what is to be proven is said once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    /// Its number, by which the plan's pieces and milestones name it.
    pub number: NonZeroU32,
    /// What will be true, in a sentence.
    pub says: String,
    /// How it will be known.
    pub oracle: Oracle,
    /// Who will know it, and where, for a trial. Absent where the oracle says enough.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}

/// The oracle of a criterion: how it will be known, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Oracle {
    /// A reference that the outcome is compared with.
    Reference,
    /// Recorded cases that the outcome is run against.
    Cases,
    /// Scenarios that run as a check of a repository that no build is given, so that a build sees their answer and never their text.
    HiddenScenarios,
    /// A trial by a named person in a named place.
    Trial,
}

impl Grows for Oracle {}
