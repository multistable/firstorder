// SPDX-License-Identifier: Apache-2.0
//! A card's moves, and the acceptance and the decline that a move to waiting to start or to dropped means.
//!
//! What allowed a move is one value of [`Grounds`]: the platform's code (`why`), or the mover's own right; and, in a log that an older program wrote, a person's cited words. Outside it is written as two fields that are never both there, `why` and `cites`.
//!
//! [`Move`], [`Accept`] and [`Decline`], and [`Waive`](crate::board::Waive) beside them, each once took a comment as its leave. They refuse a field that they do not hold, where every other command reads past one, so that an older client which still sends `cites` is told, and its act is never taken as one that cites nobody.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{CommentId, Role};
use crate::sample::Sample;
use crate::{Grows, Open};

/// Why the platform moved a card, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// A person accepted the card.
    Accepted,
    /// A person declined the card.
    Declined,
    /// The card asks what another card asks, and that one goes on.
    Duplicate,
    /// Its reporter or its owner withdrew the card.
    Withdrawn,
    /// Work on the card began.
    Begun,
    /// The card's work needs a person's sign-off.
    SignoffNeeded,
    /// A person signed the card's work off.
    SignedOff,
    /// A person asked for changes to the card's work.
    ChangesAsked,
    /// The card's work changed after its sign-off, which no longer holds.
    SignoffVoided,
    /// The card's work must be built again before it can merge.
    BuildOwed,
    /// The card was handed on to a person.
    HandedOn,
    /// A person answered what the card waited on.
    Answered,
    /// Every pull request of the card merged.
    AllMerged,
    /// A merged pull request of the card was reverted.
    Reverted,
    /// A pull request was opened for a card that a person holds.
    PullOpened,
    /// The last open pull request of a card that a person holds merged.
    LastMerged,
}

impl Why {
    /// Returns the code's name, as an entry writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Declined => "declined",
            Self::Duplicate => "duplicate",
            Self::Withdrawn => "withdrawn",
            Self::Begun => "begun",
            Self::SignoffNeeded => "signoff_needed",
            Self::SignedOff => "signed_off",
            Self::ChangesAsked => "changes_asked",
            Self::SignoffVoided => "signoff_voided",
            Self::BuildOwed => "build_owed",
            Self::HandedOn => "handed_on",
            Self::Answered => "answered",
            Self::AllMerged => "all_merged",
            Self::Reverted => "reverted",
            Self::PullOpened => "pull_opened",
            Self::LastMerged => "last_merged",
        }
    }
}

impl Grows for Why {}

/// What allowed a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Grounds {
    /// The platform moved the card, for this code.
    Platform(Open<Why>),
    /// The mover moved the card on these cited words of a person. No move is written on them any longer: the case is kept because it was published, and a log that holds one reads as it did.
    Cited(CommentId),
    /// The mover moved the card by its own right.
    Own,
}

/// The payload of `card.moved`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(into = "Moved", try_from = "Moved")]
pub struct CardMoved {
    /// The role that the card left.
    pub from: Open<Role>,
    /// The role that the card entered.
    pub to: Open<Role>,
    /// What allowed the move.
    pub grounds: Grounds,
}

/// `card.moved` as it is written, with its grounds as two fields.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
struct Moved {
    /// The role that the card left.
    from: Open<Role>,
    /// The role that the card entered.
    to: Open<Role>,
    /// Why the platform moved the card. Absent from a move that the platform did not make.
    #[serde(skip_serializing_if = "Option::is_none")]
    why: Option<Open<Why>>,
    /// The person's words that allowed the move, which the mover cited. Nothing writes it any longer, and a log that holds one reads as it did. Absent from a move that cited none.
    #[serde(skip_serializing_if = "Option::is_none")]
    cites: Option<CommentId>,
}

impl From<CardMoved> for Moved {
    fn from(moved: CardMoved) -> Self {
        let (why, cites) = match moved.grounds {
            Grounds::Platform(why) => (Some(why), None),
            Grounds::Cited(comment) => (None, Some(comment)),
            Grounds::Own => (None, None),
        };
        Self {
            from: moved.from,
            to: moved.to,
            why,
            cites,
        }
    }
}

impl TryFrom<Moved> for CardMoved {
    type Error = &'static str;

    /// Reads the grounds from the two fields, and refuses a move that has both.
    fn try_from(moved: Moved) -> Result<Self, &'static str> {
        let grounds = match (moved.why, moved.cites) {
            (Some(why), None) => Grounds::Platform(why),
            (None, Some(comment)) => Grounds::Cited(comment),
            (None, None) => Grounds::Own,
            (Some(_), Some(_)) => {
                return Err("a move has the platform's code or a citation, never both");
            }
        };
        Ok(Self {
            from: moved.from,
            to: moved.to,
            grounds,
        })
    }
}

/// The payload of `card.accepted`: a person said yes to the card, and its work may begin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardAccepted {
    /// The revision of the brief that was accepted. Absent where the card had no brief.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brief_revision: Option<NonZeroU32>,
    /// The person's words that accepted it, which an agent cited. Nothing writes it any longer, and a log that holds one reads as it did. Absent where the person accepted it themself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cites: Option<CommentId>,
}

/// The payload of `card.declined`: a person said no to the card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardDeclined {
    /// The revision of the brief that was declined. Absent where the card had no brief.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brief_revision: Option<NonZeroU32>,
    /// The person's words that declined it, which an agent cited. Nothing writes it any longer, and a log that holds one reads as it did. Absent where the person declined it themself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cites: Option<CommentId>,
    /// Why it was declined.
    pub reason: String,
}

/// What `move` takes. A field that it does not hold is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Move {
    /// The role to move the card to.
    pub to: Role,
}

/// What `accept` takes. A field that it does not hold is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Accept {
    /// The revision of the brief that is accepted.
    pub brief_revision: NonZeroU32,
}

/// What `decline` takes. A field that it does not hold is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Decline {
    /// The revision of the brief that is declined.
    pub brief_revision: NonZeroU32,
    /// Why it is declined.
    pub reason: String,
}

impl Sample for CardMoved {
    /// Returns a move on each of the three grounds.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                from: Role::WaitingForYes.into(),
                to: Role::WaitingToStart.into(),
                grounds: Grounds::Platform(Why::Accepted.into()),
            },
            Self {
                from: Role::WaitingForYes.into(),
                to: Role::Dropped.into(),
                grounds: Grounds::Cited(CommentId::numbered(21)),
            },
            Self {
                from: Role::Working.into(),
                to: Role::NeedsPerson.into(),
                grounds: Grounds::Own,
            },
        ]
    }
}

impl Sample for CardAccepted {
    /// Returns an acceptance that an agent cited, of a brief's revision, as an old log may hold one, and one that a person gave with neither.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                brief_revision: Some(NonZeroU32::MIN),
                cites: Some(CommentId::numbered(21)),
            },
            Self {
                brief_revision: None,
                cites: None,
            },
        ]
    }
}

impl Sample for CardDeclined {
    fn samples() -> Vec<Self> {
        vec![Self {
            brief_revision: None,
            cites: None,
            reason: "No one needs the export.".to_owned(),
        }]
    }
}

impl Sample for Move {
    fn samples() -> Vec<Self> {
        vec![Self {
            to: Role::NeedsPerson,
        }]
    }
}

impl Sample for Accept {
    fn samples() -> Vec<Self> {
        vec![Self {
            brief_revision: NonZeroU32::MIN,
        }]
    }
}

impl Sample for Decline {
    fn samples() -> Vec<Self> {
        vec![Self {
            brief_revision: NonZeroU32::MIN,
            reason: "No one needs the export.".to_owned(),
        }]
    }
}
