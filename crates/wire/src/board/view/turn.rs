// SPDX-License-Identifier: Apache-2.0
//! The card view as a turn is told it: the card that it works on, with the people whom the card names and the last of its lines.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::card::CardView;
use crate::board::{ActorId, Seq};
use crate::sample::Sample;
use crate::{Grows, Open};

/// A card as the endpoint `GET /v1/orgs/{org}/turns/{card}/{turn}/card` answers it to a turn that works on it, with whom it names and how far it was read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnCard {
    /// The card, as the turn may read it. Every text of it stands without hidden text, so that a mark that says that one holds some speaks of the text as it was given. A text that has no such mark is told without it too.
    pub card: CardView,
    /// Everyone whom the card names by their actor, each once, in the order of their actors' ids.
    pub people: Vec<OnCard>,
    /// The number of the last line of the log that is about the card, as it was read.
    pub through: Seq,
}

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

impl Sample for TurnCard {
    /// Returns each card of the card view's samples, the first with its reporter, who created it, its engineer and someone whom the policy does not list, and the second with its reporter alone.
    fn samples() -> Vec<Self> {
        let person = |n: u128, name: Option<&str>, parts: &[Part]| OnCard {
            actor: ActorId::numbered(n),
            name: name.map(str::to_owned),
            parts: parts.iter().copied().map(Open::Known).collect(),
        };
        let reporter = person(3, Some("Grace"), &[Part::Reporter, Part::Creator]);
        let people = [
            vec![
                reporter.clone(),
                person(4, Some("Ada"), &[Part::Engineer]),
                person(6, None, &[]),
            ],
            vec![reporter],
        ];
        CardView::samples()
            .into_iter()
            .zip(people)
            .filter_map(|(card, people)| {
                Some(Self {
                    card,
                    people,
                    through: Seq::new(9)?,
                })
            })
            .collect()
    }
}
