// SPDX-License-Identifier: Apache-2.0
//! Who may act on a card, who answers for it and whose it is: the holder, the engineer, the owner, and the events and commands that change them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::board::ActorId;
use crate::sample::Sample;
use crate::{Grows, Open};

/// Who may act on a card, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "who", rename_all = "snake_case")]
pub enum Holder {
    /// The program: its agents may work on the card.
    Program,
    /// A person, and no agent acts on the card.
    Person {
        /// The person.
        actor: ActorId,
    },
    /// No one, and nothing works on the card.
    NoOne,
}

/// The holders that this program knows, by their names alone.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Who {
    /// The program.
    Program,
    /// A person.
    Person,
    /// No one.
    NoOne,
}

/// A holder that this program cannot read is one of another sort where its `who` is a text that names none that it knows.
impl Grows for Holder {
    fn another(value: &Value) -> bool {
        value
            .get("who")
            .is_some_and(|who| who.is_string() && Who::deserialize(who).is_err())
    }
}

/// How a card got its engineer, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Assignment {
    /// By the round robin over the engineers that the policy lists, or to an admin of the organisation where it lists none who can act.
    RoundRobin,
    /// As the engineer who moved the card.
    Mover,
    /// A person named the engineer.
    Person,
}

impl Grows for Assignment {}

/// The payload of `card.taken`: a person took the card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardTaken {
    /// Who held the card before.
    pub from: Open<Holder>,
}

/// The payload of `card.handed_back`, which says nothing more than its kind: the program may work on the card again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardHandedBack {}

/// The payload of `card.assigned`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardAssigned {
    /// The card's new engineer.
    pub engineer: ActorId,
    /// How it got that engineer.
    pub how: Open<Assignment>,
}

/// The payload of `card.owner_set`, whose line says by its actor who set the owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardOwnerSet {
    /// The person who owns the card from this line on.
    pub owner: ActorId,
}

/// What `take` takes, which is nothing: the caller holds the card, and the program stops acting on it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Take {}

/// What `hand-back` takes, which is nothing: the program may work on the card again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HandBack {}

/// What `assign` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Assign {
    /// The engineer to answer for the card.
    pub engineer: ActorId,
}

/// What `set-owner` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SetOwner {
    /// The person to own the card, who may own one on its board.
    pub owner: ActorId,
}

impl Sample for CardTaken {
    /// Returns a card taken from each holder that one can be taken from.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                from: Holder::Program.into(),
            },
            Self {
                from: Holder::Person {
                    actor: ActorId::numbered(4),
                }
                .into(),
            },
            Self {
                from: Holder::NoOne.into(),
            },
        ]
    }
}

impl Sample for CardHandedBack {
    fn samples() -> Vec<Self> {
        vec![Self {}]
    }
}

impl Sample for CardAssigned {
    fn samples() -> Vec<Self> {
        vec![Self {
            engineer: ActorId::numbered(4),
            how: Assignment::RoundRobin.into(),
        }]
    }
}

impl Sample for CardOwnerSet {
    fn samples() -> Vec<Self> {
        vec![Self {
            owner: ActorId::numbered(4),
        }]
    }
}

impl Sample for Take {
    fn samples() -> Vec<Self> {
        vec![Self {}]
    }
}

impl Sample for HandBack {
    fn samples() -> Vec<Self> {
        vec![Self {}]
    }
}

impl Sample for Assign {
    fn samples() -> Vec<Self> {
        vec![Self {
            engineer: ActorId::numbered(4),
        }]
    }
}

impl Sample for SetOwner {
    fn samples() -> Vec<Self> {
        vec![Self {
            owner: ActorId::numbered(4),
        }]
    }
}
