// SPDX-License-Identifier: Apache-2.0
//! What `doctor --replay` answers of a log whose every card folds as kept, and its refusal `drifted`, which names each card as kept that differs from the fold of its lines.
//!
//! A card that holds a line of a newer program is counted, and refuses nothing where the store keeps its row: this program does not fold it, so it cannot say that it differs. Where the store keeps no row of it, it is drifted as any card is.

use schemars::JsonSchema;
use serde::Serialize;

use crate::board::{CardId, GREATEST_EXACT};
use crate::refusal::{Code, Refusal};
use crate::sample::Sample;

/// What `doctor --replay` answers of a log whose every card folds as kept: how many cards it folded, how many lines it read, and how many cards it left unfolded, since each holds a line of a newer program. Each count is at most 2^53 − 1, as a line's number is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Replayed {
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
    /// Returns what a replay that folded `cards` cards, read `lines` lines and left `newer` cards unfolded answers; none where a count is past [`GREATEST_EXACT`].
    #[must_use]
    pub const fn new(cards: u64, lines: u64, newer: u64) -> Option<Self> {
        if cards > GREATEST_EXACT || lines > GREATEST_EXACT || newer > GREATEST_EXACT {
            return None;
        }
        Some(Self {
            cards,
            lines,
            newer,
        })
    }
}

/// The `details` of the refusal `drifted`: the replay's counts, under the answer's names, and each card as kept that differs from the fold of its lines, by id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Drifted {
    /// How many cards it folded.
    #[schemars(range(max = 9_007_199_254_740_991_u64))]
    cards: u64,
    /// How many lines it read.
    #[schemars(range(max = 9_007_199_254_740_991_u64))]
    lines: u64,
    /// How many cards it left unfolded, since each holds a line of a newer program.
    #[schemars(range(max = 9_007_199_254_740_991_u64))]
    newer: u64,
    /// Each card as kept that differs from the fold of its lines, by id, in the order of their ids. Never empty.
    #[schemars(length(min = 1))]
    pub drifted: Vec<CardId>,
}

/// Returns the refusal `drifted` that names each of `drifted`, the cards as kept that differ from the fold of their lines, beside what `replayed` counts; none where none differs.
///
/// Its message says how many differ, for a person, and its `details` are [`Drifted`], for a program.
#[must_use]
pub fn drifted(replayed: Replayed, drifted: &[CardId]) -> Option<Refusal> {
    let Replayed {
        cards,
        lines,
        newer,
    } = replayed;
    let message = match drifted {
        [] => return None,
        [_] => "1 card as kept differs from the fold of its lines; `details` names it by its id, beside the replay's counts.".to_owned(),
        _ => format!(
            "{} cards as kept differ from the fold of their lines; `details` names each by its id, beside the replay's counts.",
            drifted.len()
        ),
    };
    let details = Drifted {
        cards,
        lines,
        newer,
        drifted: drifted.to_vec(),
    };
    // A shape of whole numbers and texts is always written as an object, so the default is never taken.
    let details = serde_json::to_value(details)
        .ok()
        .and_then(|written| written.as_object().cloned())
        .unwrap_or_default();
    Some(Refusal::new(Code::Drifted, &message).with_details(details))
}

impl Sample for Replayed {
    /// Returns a replay that folded three cards of twelve lines and left one unfolded.
    fn samples() -> Vec<Self> {
        vec![Self {
            cards: 3,
            lines: 12,
            newer: 1,
        }]
    }
}

impl Sample for Drifted {
    /// Returns the details of a replay that found two cards that drifted.
    fn samples() -> Vec<Self> {
        vec![Self {
            cards: 3,
            lines: 12,
            newer: 1,
            drifted: vec![CardId::numbered(1), CardId::numbered(2)],
        }]
    }
}
