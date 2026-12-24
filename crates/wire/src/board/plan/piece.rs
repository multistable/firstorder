// SPDX-License-Identifier: Apache-2.0
//! A plan's pieces: each a promise that becomes a card of its own once what it needs has landed, with what its card will need when it is cut.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Grows;

use crate::board::{CardType, TagName};
use crate::landing::RepositoryName;

crate::board::name!(
    /// The id of a piece or of a milestone, which stays the same across a plan's revisions. A piece's `needs` names pieces and milestones alike, so one id never names both.
    Id,
    "piece's or milestone's id"
);

/// One piece of a plan: a part of the project's work that becomes a card of its own. A piece with no brief is coarse, and is not cut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    /// Its id.
    pub id: Id,
    /// Its title, which its card takes.
    pub title: String,
    /// The pieces that must land, and the milestones that must pass, before it is cut, by their ids. Absent where it needs nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Id>,
    /// Its card's type, one of its board's: `change` where the plan says none.
    #[serde(default = "change")]
    pub r#type: CardType,
    /// How large it is. Absent where the plan does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<Size>,
    /// The repositories that its card's change reaches. Absent where it names none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<RepositoryName>,
    /// The tags that its card will carry, none of the project's among them unless named here. Absent where it names none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<TagName>,
    /// Who will hold its card: the program where the plan says none.
    #[serde(default)]
    pub holder: PieceHolder,
    /// The numbers of the criteria that it proves. Absent where it proves none, and then `done_when` says when it is done.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proves: Vec<NonZeroU32>,
    /// When it is done, in a sentence, where it proves no criterion. Absent where it proves one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_when: Option<String>,
    /// How to take it back, where it is risky. Absent where the plan does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undo: Option<String>,
    /// Its brief, which its card takes when it is cut. Absent while it is coarse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief: Option<String>,
}

/// The size of a piece: one of three steps of one scale, published closed, since a step added would change what the others mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    /// Small.
    S,
    /// Middling.
    M,
    /// Large.
    L,
}

/// The holder (of a piece): who will hold its card once it is cut, by its sort alone, since the person is the project's engineer; from a set that may grow, as a card's holder is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum PieceHolder {
    /// The program, whose agents work its card.
    #[default]
    Program,
    /// A person: the project's engineer holds its card, and no agent works it.
    Person,
}

impl Grows for PieceHolder {}

/// Returns the type of a piece whose plan names none.
fn change() -> CardType {
    CardType::named("change")
}
