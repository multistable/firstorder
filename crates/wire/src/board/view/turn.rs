// SPDX-License-Identifier: Apache-2.0
//! The card view as a turn is told it: the card that it works on, with the people whom the card names and the last of its lines.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::card::CardView;
use super::people::OnCard;
use crate::board::Seq;
use crate::sample::Sample;

/// A card as the endpoint `GET /v1/orgs/{org}/turns/{card}/{turn}/card` answers it to a turn that works on it, with whom it names and how far it was read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnCard {
    /// The card, as the turn may read it, without its people, who stand beside it, and without what the turn may do on it, which its kind says. Every text of it stands without hidden text, so that a mark that says that one holds some speaks of the text as it was given. A text that has no such mark is told without it too.
    pub card: CardView,
    /// Everyone whom the card names by their actor, each once, in the order of their actors' ids.
    pub people: Vec<OnCard>,
    /// The number of the last line of the log that is about the card, as it was read.
    pub through: Seq,
}

impl Sample for TurnCard {
    /// Returns each card of the card view's samples, the first with the people of [`OnCard`]'s, and the second with the first of them, its reporter, alone.
    fn samples() -> Vec<Self> {
        let whole = OnCard::samples();
        let reporter = whole.first().cloned().into_iter().collect();
        CardView::samples()
            .into_iter()
            .zip([whole, reporter])
            .filter_map(|(card, people)| {
                Some(Self {
                    card: CardView {
                        may: None,
                        people: Vec::new(),
                        ..card
                    },
                    people,
                    through: Seq::new(9)?,
                })
            })
            .collect()
    }
}
