// SPDX-License-Identifier: Apache-2.0
//! Words on a card: comments, whom they are for and were meant for, those that pass an agent's held words on, and an agent's notes.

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

/// Whom an agent meant held words for. They are kept private, for the card's engineer, because the agent may have read private data as it wrote them; this is what the agent asked for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HeldFor {
    /// Whom the agent meant the words for.
    pub to: Open<Addressee>,
    /// Whether the agent sent them as private.
    pub private: bool,
}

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
    /// Whom its words were meant for, where they are held: the words of an agent that may have read private data, kept private for the card's engineer. Absent where they are not held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_for: Option<HeldFor>,
    /// The held comment whose words it passes on, as they were held or changed: which of the two, no line says. Absent where it passes none on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passes: Option<CommentId>,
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
    /// Whether it is private, since the agent may have read private data as it wrote it: it is shown to the card's engineer, to whoever wrote it and to whoever holds `private.read` on the card's board, and to nobody else. Absent where it is not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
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

/// What `pass` takes: an agent's held words, sent on by a comment of the caller's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Pass {
    /// The new comment's id, which the caller makes.
    pub comment: CommentId,
    /// The held comment whose words it passes on.
    pub passes: CommentId,
    /// The words that are sent on: those of the held comment, or those that the caller puts in their place.
    pub body: String,
    /// Whom the new comment is for. Absent where it is for whom the agent meant the words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Addressee>,
    /// Whether the new comment is private, as `comment` takes it. Absent where it is not, and where `to` is absent too, where it is private if the agent sent the words so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private: Option<bool>,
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
    /// Returns a private reply, words for everyone that reply to none, words that were meant for the reporter and are held for the card's engineer, and the comment that passes those on.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                comment: CommentId::numbered(22),
                reply_to: Some(CommentId::numbered(21)),
                to: Addressee::Reporter.into(),
                private: true,
                held_for: None,
                passes: None,
                body: "Which columns does the export need?".to_owned(),
            },
            Self {
                comment: CommentId::numbered(24),
                reply_to: None,
                to: Addressee::Everyone.into(),
                private: false,
                held_for: None,
                passes: None,
                body: "The export runs each night.".to_owned(),
            },
            Self {
                comment: CommentId::numbered(25),
                reply_to: None,
                to: Addressee::Engineer.into(),
                private: true,
                held_for: HeldFor::samples().into_iter().next(),
                passes: None,
                body: "The export is empty where a customer has no policy.".to_owned(),
            },
            Self {
                comment: CommentId::numbered(26),
                reply_to: None,
                to: Addressee::Reporter.into(),
                private: false,
                held_for: None,
                passes: Some(CommentId::numbered(25)),
                body: "The export is empty where a customer has no policy.".to_owned(),
            },
        ]
    }
}

impl Sample for HeldFor {
    fn samples() -> Vec<Self> {
        vec![Self {
            to: Addressee::Reporter.into(),
            private: false,
        }]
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
    /// Returns a note that every reader of the card is shown, and a private one.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                text: "Read the log's table, and its indexes.".to_owned(),
                private: false,
            },
            Self {
                text: "Read the customer's last export.".to_owned(),
                private: true,
            },
        ]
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

impl Sample for Pass {
    /// Returns words passed on to the reporter alone, and words passed on to whom the agent meant them for.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                comment: CommentId::numbered(26),
                passes: CommentId::numbered(25),
                body: "The export is empty where a customer has no policy.".to_owned(),
                to: Some(Addressee::Reporter),
                private: Some(true),
            },
            Self {
                comment: CommentId::numbered(27),
                passes: CommentId::numbered(25),
                body: "The export leaves out a customer with no policy.".to_owned(),
                to: None,
                private: None,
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
