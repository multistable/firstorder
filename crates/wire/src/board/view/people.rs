// SPDX-License-Identifier: Apache-2.0
//! The people of an answer: whoever a card, or a page of the feed, names by their actor, with the name that the policy in force gives them, and never with their address.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::ActorId;
use crate::sample::Sample;
use crate::{Grows, Open};

/// Whoever a card names, with their name and their parts on it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OnCard {
    /// Their actor, as the card names them.
    pub actor: ActorId,
    /// Their name. Absent where the policy in force lists no person of that actor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Their parts on the card, in one order: reporter, engineer, owner, creator, holder. Empty for whoever only wrote on it, or settled or set something there.
    pub parts: Vec<Open<Part>>,
}

/// What a person is to a card, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    /// Asked for it.
    Reporter,
    /// Answers for its work.
    Engineer,
    /// Answers for what it asks, and for whether the outcome is right.
    Owner,
    /// Created it.
    Creator,
    /// Holds it, so that no agent acts on it.
    Holder,
}

impl Grows for Part {}

/// Whoever acted in a line of the feed, with their name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NamedActor {
    /// Their actor, as the line names them.
    pub actor: ActorId,
    /// Their name, as the policy in force gives it.
    pub name: String,
}

impl Sample for OnCard {
    /// Returns a card's reporter, who created it; its engineer; and someone whom the policy does not list, who has no part on it.
    fn samples() -> Vec<Self> {
        let person = |n: u128, name: Option<&str>, parts: &[Part]| Self {
            actor: ActorId::numbered(n),
            name: name.map(str::to_owned),
            parts: parts.iter().copied().map(Open::Known).collect(),
        };
        vec![
            person(3, Some("Grace"), &[Part::Reporter, Part::Creator]),
            person(4, Some("Ada"), &[Part::Engineer]),
            person(6, None, &[]),
        ]
    }
}
