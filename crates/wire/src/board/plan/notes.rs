// SPDX-License-Identifier: Apache-2.0
//! What a plan says beside its proof, its pieces and its milestones: the decisions (of a plan) that it rests on, what is still open, and what the work taught.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::plan::Id;

/// A decision (of a plan): an answered ask of the project's card that the plan rests on, by the ask's number among the card's asks, with the earlier decisions that it replaces.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanDecision {
    /// The ask's number on the project's card.
    pub ask: NonZeroU32,
    /// The numbers of the asks of the earlier decisions that it reverses. Absent where it reverses none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reverses: Vec<NonZeroU32>,
}

/// A question that the plan cannot answer yet, and the piece that will find out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpenQuestion {
    /// The question.
    pub question: String,
    /// The piece that will find out, by its id. Absent where none is planned yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found_by: Option<Id>,
}

/// What the work taught that changed the plan, with the piece that it came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Learned {
    /// The piece that taught it, by its id.
    pub from: Id,
    /// What it taught, in a sentence.
    pub says: String,
}
