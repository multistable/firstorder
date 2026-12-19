// SPDX-License-Identifier: Apache-2.0
//! A card's links: the events and commands that tie a card to a thing outside it, or to another card, and undo the tie.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{LinkId, LinkKind};
use crate::sample::Sample;

/// The payload of `link.added`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LinkAdded {
    /// The link's id.
    pub link: LinkId,
    /// What sort of thing it ties the card to.
    pub kind: LinkKind,
    /// The thing: its address, or the card's id.
    pub target: String,
}

/// The payload of `link.removed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LinkRemoved {
    /// The link.
    pub link: LinkId,
    /// Why it was taken away, in words.
    pub reason: String,
}

/// What `link` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Link {
    /// The new link's id, which the caller makes.
    pub id: LinkId,
    /// What sort of thing it ties the card to.
    pub kind: LinkKind,
    /// The thing: its address, or the card's id.
    pub target: String,
}

/// What `unlink` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Unlink {
    /// The link.
    pub link: LinkId,
    /// Why it is taken away, in words.
    pub reason: String,
}

impl Sample for LinkAdded {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
            kind: LinkKind::named("related"),
            target: "00000000-0000-0000-0000-00000000000a".to_owned(),
        }]
    }
}

impl Sample for LinkRemoved {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
            reason: "It is about another export.".to_owned(),
        }]
    }
}

impl Sample for Link {
    fn samples() -> Vec<Self> {
        vec![Self {
            id: LinkId::numbered(31),
            kind: LinkKind::named("related"),
            target: "00000000-0000-0000-0000-00000000000a".to_owned(),
        }]
    }
}

impl Sample for Unlink {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
            reason: "It is about another export.".to_owned(),
        }]
    }
}
