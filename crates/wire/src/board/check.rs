// SPDX-License-Identifier: Apache-2.0
//! Checks: a named condition on a card, and the events and commands that set one and waive one.
//!
//! A check is named by its subject and its name, and has no other id.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{CheckName, CommentId};
use crate::sample::Sample;
use crate::{Grows, Open};

/// The name of the check that is a change's sign-off: board keeps it as it keeps any check, and landing reads it as the one fact of whether the change's sign-off was given.
pub const SIGNOFF: &str = "signoff";

/// What a check is said of, from a set that may grow.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    /// The card itself.
    Card,
}

impl Grows for Subject {}

/// Where a check stands, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum CheckState {
    /// It is not judged yet.
    Pending,
    /// It holds.
    Passed,
    /// It does not hold, and the agent looks.
    Failed,
    /// It does not hold, and a person looks.
    Rejected,
    /// A person let it go.
    Waived,
    /// The card does not need it.
    NotNeeded,
}

impl Grows for CheckState {}

/// What a check holds up until it passes, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Handing in the brief.
    Brief,
    /// The first build.
    Build,
    /// The move into landing.
    Landing,
    /// Every merge.
    Merge,
    /// Closing the card.
    Done,
}

impl Grows for Stage {}

/// The payload of `check.set`: a check was set, or its state changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CheckSet {
    /// The check's name.
    pub check: CheckName,
    /// What it is said of.
    pub subject: Open<Subject>,
    /// What it holds up until it passes.
    pub stages: Vec<Open<Stage>>,
    /// Where it stands.
    pub state: Open<CheckState>,
    /// Where to read more of it. Absent where there is no such place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// What its owner says of its state. Absent where they say nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// The payload of `check.waived`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CheckWaived {
    /// The check's name.
    pub check: CheckName,
    /// What it is said of.
    pub subject: Open<Subject>,
    /// Why it was waived.
    pub reason: String,
    /// The person's words that waived it, which an agent cited. Absent where a person waived it themself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cites: Option<CommentId>,
}

/// What `check` takes: the state of a check that the caller owns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Check {
    /// The check's name.
    pub check: CheckName,
    /// What it is said of.
    pub subject: Subject,
    /// Where it stands.
    pub state: CheckState,
    /// What its owner says of its state. Absent where they say nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Where to read more of it. Absent where there is no such place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// What `waive` takes: the check, named by its subject and its name, as `check` names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Waive {
    /// The check's name.
    pub check: CheckName,
    /// What it is said of.
    pub subject: Subject,
    /// Why it is waived.
    pub reason: String,
    /// A person's words that waive it, which an agent cites. Absent where a person waives it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cites: Option<CommentId>,
}

impl Sample for CheckSet {
    /// Returns a check with a place to read more and its owner's words, and one with neither.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                check: CheckName::named("acceptance/1"),
                subject: Subject::Card.into(),
                stages: vec![Stage::Landing.into(), Stage::Done.into()],
                state: CheckState::Pending.into(),
                url: Some("https://example.com/checks/1".to_owned()),
                detail: Some("The export holds every line.".to_owned()),
            },
            Self {
                check: CheckName::named("acceptance/1"),
                subject: Subject::Card.into(),
                stages: vec![Stage::Landing.into(), Stage::Done.into()],
                state: CheckState::Passed.into(),
                url: None,
                detail: None,
            },
        ]
    }
}

impl Sample for CheckWaived {
    /// Returns a waiver that an agent cited, and one that a person gave.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                check: CheckName::named("acceptance/2"),
                subject: Subject::Card.into(),
                reason: "No reader needs the policy column.".to_owned(),
                cites: Some(CommentId::numbered(23)),
            },
            Self {
                check: CheckName::named("acceptance/3"),
                subject: Subject::Card.into(),
                reason: "The export has no reader yet.".to_owned(),
                cites: None,
            },
        ]
    }
}

impl Sample for Check {
    fn samples() -> Vec<Self> {
        vec![Self {
            check: CheckName::named("acceptance/1"),
            subject: Subject::Card,
            state: CheckState::Passed,
            detail: None,
            url: None,
        }]
    }
}

impl Sample for Waive {
    fn samples() -> Vec<Self> {
        vec![Self {
            check: CheckName::named("acceptance/2"),
            subject: Subject::Card,
            reason: "No reader needs the policy column.".to_owned(),
            cites: None,
        }]
    }
}
