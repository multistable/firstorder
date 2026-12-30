// SPDX-License-Identifier: Apache-2.0
//! Words on a card: comments, whom they are for, and an agent's notes.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::CommentId;
use crate::sample::Sample;
use crate::{Grows, Open};

/// Whom words or an ask are for: who, never where, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Addressee {
    /// Everyone on the card.
    Everyone,
    /// The card's reporter.
    Reporter,
    /// The card's engineer.
    Engineer,
    /// The reporters of the cards closed as duplicates of this one.
    DuplicateReporters,
}

impl Grows for Addressee {}

/// The payload of `comment.added`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommentAdded {
    /// The comment's id.
    pub comment: CommentId,
    /// The comment that it answers. Absent where it answers none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<CommentId>,
    /// Whom it is for.
    pub to: Open<Addressee>,
    /// Whether it is private: its words are shown to whom it is for, to whoever wrote them and to whoever holds `private.read` on the card's board, and to nobody else.
    pub private: bool,
    /// Its words.
    pub body: String,
}

/// The payload of `comment.edited`: a comment written again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommentEdited {
    /// The comment.
    pub comment: CommentId,
    /// The comment's revision: which writing of it this is, the first being 1.
    pub revision: NonZeroU32,
    /// Its new words.
    pub body: String,
}

/// The payload of `comment.withdrawn`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommentWithdrawn {
    /// The comment.
    pub comment: CommentId,
}

/// The payload of `note.added`: a step that an agent took, for people to see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NoteAdded {
    /// What the agent did, in words.
    pub text: String,
}

/// What `comment` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Comment {
    /// The new comment's id, which the caller makes.
    pub comment: CommentId,
    /// Its words.
    pub body: String,
    /// Whom it is for. Absent where it is for everyone on the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Addressee>,
    /// Whether it is private: its words are shown to whom it is for, to whoever wrote them and to whoever holds `private.read` on the card's board, and to nobody else. Absent where it is not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private: Option<bool>,
    /// The comment that it answers. Absent where it answers none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<CommentId>,
}

/// What `edit-comment` takes: a comment of the caller's, written again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditComment {
    /// The comment.
    pub comment: CommentId,
    /// Its new words.
    pub body: String,
}

/// What `withdraw-comment` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WithdrawComment {
    /// The comment.
    pub comment: CommentId,
}

/// What `note` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Note {
    /// What the agent did, in words.
    pub text: String,
}

impl Sample for CommentAdded {
    /// Returns a private reply, and words for everyone that reply to none.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                comment: CommentId::numbered(22),
                reply_to: Some(CommentId::numbered(21)),
                to: Addressee::Reporter.into(),
                private: true,
                body: "Which columns does the export need?".to_owned(),
            },
            Self {
                comment: CommentId::numbered(24),
                reply_to: None,
                to: Addressee::Everyone.into(),
                private: false,
                body: "The export runs each night.".to_owned(),
            },
        ]
    }
}

impl Sample for CommentEdited {
    fn samples() -> Vec<Self> {
        vec![Self {
            comment: CommentId::numbered(22),
            revision: NonZeroU32::MIN.saturating_add(1),
            body: "Which columns must the export hold?".to_owned(),
        }]
    }
}

impl Sample for CommentWithdrawn {
    fn samples() -> Vec<Self> {
        vec![Self {
            comment: CommentId::numbered(22),
        }]
    }
}

impl Sample for NoteAdded {
    fn samples() -> Vec<Self> {
        vec![Self {
            text: "Read the log's table, and its indexes.".to_owned(),
        }]
    }
}

impl Sample for Comment {
    /// Returns words for the reporters of the card's duplicates, and words that say only their body.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                comment: CommentId::numbered(22),
                body: "Which columns does the export need?".to_owned(),
                to: Some(Addressee::DuplicateReporters),
                private: Some(false),
                reply_to: None,
            },
            Self {
                comment: CommentId::numbered(24),
                body: "The export runs each night.".to_owned(),
                to: None,
                private: None,
                reply_to: None,
            },
        ]
    }
}

impl Sample for EditComment {
    fn samples() -> Vec<Self> {
        vec![Self {
            comment: CommentId::numbered(22),
            body: "Which columns must the export hold?".to_owned(),
        }]
    }
}

impl Sample for WithdrawComment {
    fn samples() -> Vec<Self> {
        vec![Self {
            comment: CommentId::numbered(22),
        }]
    }
}

impl Sample for Note {
    fn samples() -> Vec<Self> {
        vec![Self {
            text: "Read the log's table, and its indexes.".to_owned(),
        }]
    }
}
