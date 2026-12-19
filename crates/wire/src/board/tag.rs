// SPDX-License-Identifier: Apache-2.0
//! A card's tags: the events and commands that add one and take one away.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::TagName;
use crate::sample::Sample;

/// The payload of `tag.added`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TagAdded {
    /// The tag.
    pub name: TagName,
    /// Whether the policy declared no tag of that name when it was added, so that it had no effect then, and keeps none.
    pub plain: bool,
}

/// The payload of `tag.removed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TagRemoved {
    /// The tag.
    pub name: TagName,
}

/// What `tag` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Tag {
    /// The tag to add.
    pub name: TagName,
}

/// What `untag` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Untag {
    /// The tag to take away.
    pub name: TagName,
}

impl Sample for TagAdded {
    fn samples() -> Vec<Self> {
        vec![Self {
            name: TagName::named("channel:manual"),
            plain: false,
        }]
    }
}

impl Sample for TagRemoved {
    fn samples() -> Vec<Self> {
        vec![Self {
            name: TagName::named("needs-data"),
        }]
    }
}

impl Sample for Tag {
    fn samples() -> Vec<Self> {
        vec![Self {
            name: TagName::named("needs-data"),
        }]
    }
}

impl Sample for Untag {
    fn samples() -> Vec<Self> {
        vec![Self {
            name: TagName::named("needs-data"),
        }]
    }
}
