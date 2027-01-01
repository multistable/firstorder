// SPDX-License-Identifier: Apache-2.0
//! A card's tags: the events and commands that add one and take one away, and a card's pause, which is the tag `paused`: its commands, and who paused the card, as the card's view tells it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{ActorId, TagId, Via};
use crate::policy::PAUSED;
use crate::sample::Sample;
use crate::{Open, Time};

/// The payload of `tag.added`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TagAdded {
    /// The tag.
    pub tag: TagId,
    /// Whether the policy declared no tag of that id when it was added, so that it had no effect then, and keeps none.
    pub plain: bool,
    /// Why, in words, as the `pause` that added it gave. Absent from the line of any other command, and of a pause that gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub reason: Option<String>,
}

/// The payload of `tag.removed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TagRemoved {
    /// The tag.
    pub tag: TagId,
    /// Why, in words, as the `resume` that removed it gave. Absent from the line of any other command, and of a resume that gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub reason: Option<String>,
}

/// What `tag` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Tag {
    /// The tag to add.
    pub tag: TagId,
}

/// What `untag` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Untag {
    /// The tag to take away.
    pub tag: TagId,
}

/// What `pause` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Pause {
    /// Why the card is paused. Absent where the person says nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// What `resume` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Resume {
    /// Why the card is resumed. Absent where the person says nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Who paused a card first, and when, and who paused it as well. Why the first did, where they said it, is the `reason` of the card's tag `paused`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PausedView {
    /// Who paused it first: the person, where an agent on their laptop did. An agent on a laptop resumes the card where this is its own person and nobody paused it as well, and is refused otherwise; a person resumes it, whoever paused it.
    pub by: ActorId,
    /// The door that they came through: `engine` where the program paused the card by itself.
    pub via: Open<Via>,
    /// When.
    pub at: Time,
    /// Who paused it as well, while it stood paused, each once and in their order. One resume ends every pause of the card. Absent where nobody did.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<AlsoPausedView>,
}

/// Who paused a card that stood paused already, when and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AlsoPausedView {
    /// Who paused it: the person, where an agent on their laptop did.
    pub by: ActorId,
    /// The door that they came through: `engine` where the program paused the card by itself.
    pub via: Open<Via>,
    /// When.
    pub at: Time,
    /// Why, in words, as their pause gave. Absent where it gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub reason: Option<String>,
}

impl Sample for TagAdded {
    /// Returns a tag that a create adds, and a pause's, with its reason.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                tag: TagId::named("channel-manual"),
                plain: false,
                reason: None,
            },
            Self {
                tag: TagId::named(PAUSED),
                plain: false,
                reason: Some("The brief names the wrong table.".to_owned()),
            },
        ]
    }
}

impl Sample for TagRemoved {
    /// Returns a tag that an untag takes away, and a resume's, with its reason.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                tag: TagId::named("needs-data"),
                reason: None,
            },
            Self {
                tag: TagId::named(PAUSED),
                reason: Some("The brief is written again.".to_owned()),
            },
        ]
    }
}

impl Sample for Pause {
    /// Returns a pause that says why, and one that does not.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                reason: Some("The brief names the wrong table.".to_owned()),
            },
            Self { reason: None },
        ]
    }
}

impl Sample for Resume {
    /// Returns a resume that says why, and one that does not.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                reason: Some("The brief is written again.".to_owned()),
            },
            Self { reason: None },
        ]
    }
}

impl Sample for PausedView {
    /// Returns a card's pause by an agent on a person's laptop, beside which each pause of [`AlsoPausedView`]'s samples stands, and one that stands alone.
    fn samples() -> Vec<Self> {
        [AlsoPausedView::samples(), Vec::new()]
            .map(|also| Self {
                by: ActorId::numbered(4),
                via: Via::Laptop.into(),
                at: Time::sample(),
                also,
            })
            .into()
    }
}

impl Sample for AlsoPausedView {
    /// Returns a second person's pause, which says why, and a third's, which does not.
    fn samples() -> Vec<Self> {
        let why = "It writes to the table that we drop today.";
        [(5, Some(why)), (6, None)]
            .map(|(n, reason)| Self {
                by: ActorId::numbered(n),
                via: Via::Page.into(),
                at: Time::sample(),
                reason: reason.map(str::to_owned),
            })
            .into()
    }
}

impl Sample for Tag {
    fn samples() -> Vec<Self> {
        vec![Self {
            tag: TagId::named("needs-data"),
        }]
    }
}

impl Sample for Untag {
    fn samples() -> Vec<Self> {
        vec![Self {
            tag: TagId::named("needs-data"),
        }]
    }
}
