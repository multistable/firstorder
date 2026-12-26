// SPDX-License-Identifier: Apache-2.0
//! A grant: a role given to a member (of an organisation) at the organisation or at one board; and its two lines, a grant given and a grant revoked, which name no card.
//!
//! Who gave a grant and when are its line's own actor and time, and who revoked it and when are the revoking line's: neither payload copies them. A grant is revoked, never deleted, and a reader of a revocation finds whom and what it gave from the line that gave it, which its id names.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use schemars::JsonSchema;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::board::{ActorId, BoardId, id};
use crate::object::Id;
use crate::sample::Sample;
use crate::{Code, Grows, Open, Refusal};

id!(
    /// A grant's id, which its giver makes, and by which it is revoked.
    GrantId,
    "grant"
);

/// A role, by its id: the default roles' today, and an organisation's own later. A role is an object of the policy, so its id is an object's id: a slug of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most. It is a type of its own, so that a role's id is never taken for a board's.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "String")]
pub struct RoleId(#[schemars(pattern(r"^[a-z]([a-z0-9-]{0,61}[a-z0-9])?$"))] String);

impl RoleId {
    /// Returns the id as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RoleId {
    type Error = Refusal;

    /// Reads a role's id as an object's id is read, and refuses any text that is not a slug of 1 to 63 characters, ending with a letter or a digit.
    fn try_from(text: String) -> Result<Self, Refusal> {
        let id = Id::try_from(text).map_err(|_| {
            Refusal::new(
                Code::BadRef,
                "A role's id is a slug, as an object's id is: a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most.",
            )
        })?;
        Ok(Self(id.as_str().to_owned()))
    }
}

impl FromStr for RoleId {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        Self::try_from(text.to_owned())
    }
}

/// Where a grant gives its role, from a set that may grow: at the organisation, and so on every board of it, or at one board alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(transform = crate::open::open_keyed)]
pub enum At {
    /// The organisation, and so every board of it.
    Organisation,
    /// One board, and no other.
    Board(BoardId),
}

/// Reads the organisation from its word alone, and a board from one field named `board`, and refuses every other value, so that [`Open`] keeps as unknown each place that the published form leaves to a newer program. The reader that serde derives would take `{"organisation": null}` for the word.
impl<'de> Deserialize<'de> for At {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        if value == "organisation" {
            return Ok(Self::Organisation);
        }
        match Keyed::deserialize(value).map_err(D::Error::custom)? {
            Keyed::Board(board) => Ok(Self::Board(board)),
        }
    }
}

/// A place as it is written where it is one field named for its case, as each case but the organisation is.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Keyed {
    /// One board, by its id.
    Board(BoardId),
}

/// A place that this program cannot read is a case that it does not know where it is a word, or one field whose name is not `board`.
impl Grows for At {
    fn another(value: &Value) -> bool {
        value.is_string() || another_field(value, "board")
    }
}

/// Whether `value` is one field, whose name is not `known`, the one name that this program knows.
fn another_field(value: &Value, known: &str) -> bool {
    value
        .as_object()
        .is_some_and(|fields| fields.len() == 1 && !fields.contains_key(known))
}

/// Whom a grant gives its role to, from a set that may grow, written as one field named for the case: a member (of an organisation), by their actor's id, alone today.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(transform = crate::open::open_keyed)]
pub enum To {
    /// A member of the organisation, by their actor's id.
    Member(ActorId),
}

/// Whom a grant is to, that this program cannot read, is a case that it does not know where it is one field whose name is not `member`.
impl Grows for To {
    fn another(value: &Value) -> bool {
        another_field(value, "member")
    }
}

/// The payload of `grant.given`: a role was given to a member at a place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GrantGiven {
    /// The grant's id.
    pub grant: GrantId,
    /// Whom the role is given to.
    pub to: Open<To>,
    /// The role given, by its id.
    pub role: RoleId,
    /// Where the role is given.
    pub at: Open<At>,
}

/// The payload of `grant.revoked`: a grant was revoked, and gives nothing from its line on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GrantRevoked {
    /// The grant revoked.
    pub grant: GrantId,
}

impl Sample for GrantGiven {
    /// Returns a grant at each place: a board's role at one board, and the organisation's administrator at the organisation.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                grant: GrantId::numbered(41),
                to: To::Member(ActorId::numbered(4)).into(),
                role: RoleId("engineer".to_owned()),
                at: At::Board(BoardId::named("factory")).into(),
            },
            Self {
                grant: GrantId::numbered(42),
                to: To::Member(ActorId::numbered(3)).into(),
                role: RoleId("admin".to_owned()),
                at: At::Organisation.into(),
            },
        ]
    }
}

impl Sample for GrantRevoked {
    fn samples() -> Vec<Self> {
        vec![Self {
            grant: GrantId::numbered(41),
        }]
    }
}
