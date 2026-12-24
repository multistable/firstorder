// SPDX-License-Identifier: Apache-2.0
//! A plan's milestones: each a check on the project that the pieces naming it wait for, with the criteria that it asks, its evidence and its signer.

use std::fmt::{self, Display, Formatter};
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::ActorId;
use crate::board::plan::Id;
use crate::{Code, Refusal};

/// One milestone of a plan: a point where evidence is gathered and a person signs before the pieces that name it are cut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Milestone {
    /// Its id, in the same set as the pieces' ids.
    pub id: Id,
    /// Its title.
    pub title: String,
    /// The pieces whose landing makes it due, by their ids. Absent where it follows none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<Id>,
    /// The numbers of the criteria that must be met by then. Absent where it asks none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criteria: Vec<NonZeroU32>,
    /// What its signer is shown, in a sentence. Absent where the plan does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    /// Its signer: the project's owner where the plan says none.
    #[serde(default)]
    pub signs: Signer,
    /// What to try there, in a sentence; where is found out, never written. Absent where the plan does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#try: Option<String>,
}

/// The signer of a milestone: always a person, written `owner` or as a member's id. The project's engineer may sign too, whoever is named.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub enum Signer {
    /// The project's owner, written `owner`.
    #[default]
    Owner,
    /// A member, written as their id.
    Member(ActorId),
}

impl TryFrom<String> for Signer {
    type Error = Refusal;

    /// Reads `owner`, or a member's id, and refuses anything else.
    fn try_from(text: String) -> Result<Self, Refusal> {
        if text == "owner" {
            return Ok(Self::Owner);
        }
        text.parse().map(Self::Member).map_err(|_| {
            Refusal::new(
                Code::BadRef,
                &format!("`{text}` is no signer: a signer is `owner`, or a member's id."),
            )
        })
    }
}

impl From<Signer> for String {
    fn from(signer: Signer) -> Self {
        signer.to_string()
    }
}

impl Display for Signer {
    /// Writes `owner`, or the member's id.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Owner => formatter.write_str("owner"),
            Self::Member(member) => Display::fmt(member, formatter),
        }
    }
}
