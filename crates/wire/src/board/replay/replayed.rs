// SPDX-License-Identifier: Apache-2.0
//! What `dev replay` answers of a database whose every card folds as kept, and its refusal of one that holds what does not: `drifted`, where a card as kept differs from the fold of its lines, and `bug`, where a line of a log does not read. Each names every such card and line, with its organisation.
//!
//! A card that holds a line of a newer program is counted, and refuses nothing where the store keeps its row: this program does not fold it, so it cannot say that it differs. Where the store keeps no row of it, it is drifted as any card is.

use schemars::JsonSchema;
use serde::Serialize;

use crate::access::OrganisationId;
use crate::board::{CardId, GREATEST_EXACT, Seq};
use crate::refusal::{Code, Refusal};
use crate::sample::Sample;

/// What `dev replay` answers of a database whose every card folds as kept: how many organisations it read, and, over all of them, how many cards it folded, how many lines it read, and how many cards it left unfolded, since each holds a line of a newer program. Each count is at most 2^53 − 1, as a line's number is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Replayed {
    /// How many organisations it read: each that access lists, those removed among them, and each other whose head says that its log holds a line.
    #[schemars(range(max = 9_007_199_254_740_991_u64))]
    organisations: u64,
    /// How many cards it folded.
    #[schemars(range(max = 9_007_199_254_740_991_u64))]
    cards: u64,
    /// How many lines it read.
    #[schemars(range(max = 9_007_199_254_740_991_u64))]
    lines: u64,
    /// How many cards it left unfolded, since each holds a line of a kind or a shape that this program does not know.
    #[schemars(range(max = 9_007_199_254_740_991_u64))]
    newer: u64,
}

impl Replayed {
    /// Returns what a replay of `organisations` organisations that folded `cards` cards, read `lines` lines and left `newer` cards unfolded answers; none where a count is past [`GREATEST_EXACT`].
    #[must_use]
    pub fn new(organisations: u64, cards: u64, lines: u64, newer: u64) -> Option<Self> {
        let counts = [organisations, cards, lines, newer];
        counts
            .iter()
            .all(|count| *count <= GREATEST_EXACT)
            .then_some(Self {
                organisations,
                cards,
                lines,
                newer,
            })
    }
}

/// A card as kept that differs from the fold of its lines, as a replay names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DriftedCard {
    /// Its organisation.
    pub organisation: OrganisationId,
    /// Its id.
    pub card: CardId,
}

/// A line that does not read, as a replay names it: which it is, and nothing else that its row holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UnreadLine {
    /// The organisation whose log holds it.
    pub organisation: OrganisationId,
    /// Its number in that log. Absent where its row holds none that a line has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seq: Option<Seq>,
    /// The card that it is about. Absent from a line about the organisation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<CardId>,
    /// Its kind, as `events.json` lists the kinds, which may grow.
    pub kind: String,
}

/// What a replay found: its counts, each card as kept that differs from the fold of its lines, and each line that does not read. Where it found a card or a line, it is the `details` of the refusal: `drifted` where every line reads, and `bug` where one does not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ReplayFound {
    /// The replay's counts, written beside the cards and the lines as the answer writes them.
    #[serde(flatten)]
    pub replayed: Replayed,
    /// Each card as kept that differs from the fold of its lines, in the order of their organisations' ids and then of their own. Absent where none does.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(min = 1))]
    pub drifted: Vec<DriftedCard>,
    /// Each line that does not read, in the order of their organisations' ids and then of their numbers, as the rows hold them. The card of one is left unfolded, and is not among the cards folded. Absent where every line reads.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(min = 1))]
    pub unread: Vec<UnreadLine>,
}

impl ReplayFound {
    /// Returns the refusal of what the replay found: `bug` where a line does not read, which names each card that drifted beside it, and `drifted` where only cards did; none where it found neither.
    ///
    /// Its message says how many of each, for a person, and its `details` are this value, for a program.
    #[must_use]
    pub fn refusal(&self) -> Option<Refusal> {
        let cards = match self.drifted.len() {
            0 => None,
            1 => Some("1 card as kept differs from the fold of its lines".to_owned()),
            many => Some(format!(
                "{many} cards as kept differ from the fold of their lines"
            )),
        };
        let lines = match self.unread.len() {
            0 => None,
            1 => Some("1 line does not read".to_owned()),
            many => Some(format!("{many} lines do not read")),
        };
        let (code, found) = match (lines, cards) {
            (None, None) => return None,
            (None, Some(cards)) => (Code::Drifted, cards),
            (Some(lines), None) => (Code::Bug, lines),
            (Some(lines), Some(cards)) => (Code::Bug, format!("{lines}, and {cards}")),
        };
        let message = format!(
            "{found}; `details` says which, each with its organisation, beside the replay's counts."
        );
        Some(Refusal::new(code, &message).with_shape(self))
    }
}

impl Sample for Replayed {
    /// Returns a replay of two organisations that folded three cards of twelve lines and left one unfolded.
    fn samples() -> Vec<Self> {
        vec![Self {
            organisations: 2,
            cards: 3,
            lines: 12,
            newer: 1,
        }]
    }
}

impl Sample for ReplayFound {
    /// Returns what three replays found: two cards that drifted; two lines that do not read, of which one names no card and holds no number that a line has; and all four.
    fn samples() -> Vec<Self> {
        let organisation = OrganisationId::named("acme");
        let drifted = [1, 2].map(|n| DriftedCard {
            organisation: organisation.clone(),
            card: CardId::numbered(n),
        });
        let unread = [
            UnreadLine {
                organisation: organisation.clone(),
                seq: None,
                card: None,
                kind: "org.created".to_owned(),
            },
            UnreadLine {
                organisation: organisation.clone(),
                seq: Seq::new(3),
                card: Some(CardId::numbered(3)),
                kind: "card.created".to_owned(),
            },
        ];
        let mut found = Vec::new();
        for replayed in Replayed::samples() {
            for (cards, lines) in [(&drifted[..], &[][..]), (&[], &unread), (&drifted, &unread)] {
                found.push(Self {
                    replayed,
                    drifted: cards.to_vec(),
                    unread: lines.to_vec(),
                });
            }
        }
        found
    }
}
