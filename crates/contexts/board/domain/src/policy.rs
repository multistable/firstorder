// SPDX-License-Identifier: Apache-2.0
//! The board's judgements of a policy, as law 18 states them: what the board refuses in the policy itself, said as its problems, and which open cards carry two tags in effect that disagree under it.
//!
//! Both are pure: the policy, the cards and the declared tags come as values, with ids throughout, and nothing here asks a store for them. Whoever checks a policy that reads refuses it by `wire::policy::refusal` of the problems, beside those of the other contexts; a policy that does not read is refused by its reading and never judged here.

use std::collections::BTreeMap;

use wire::board::{CardId, TagName};
use wire::policy::{Board, Disagreeing, Location, Policy, PolicyFile, Problem};

use crate::card::Card;
use crate::given::Declared;
use crate::tags::{disagreement, in_effect};

/// A key of a board that names it, with what a card reads it for.
struct Naming {
    /// The key, as `board.toml` writes it.
    key: &'static str,
    /// The board's name under the key.
    name: fn(&Board) -> &str,
    /// Why two boards may not share it.
    because: &'static str,
}

/// The keys that name a board, in the order of the keys in `board.toml`.
const NAMINGS: [Naming; 2] = [
    Naming {
        key: "id",
        name: |board| board.id.as_str(),
        because: "a card names its board by its id",
    },
    Naming {
        key: "prefix",
        name: |board| board.prefix.as_str(),
        because: "a card's key opens with its board's prefix",
    },
];

/// Returns what the board refuses in `policy`, as its problems: a board whose id or prefix an earlier board has, at the later entry, one problem for each key that repeats, in the order of the entries and then of the keys. Empty where the policy names each board once.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
    let boards = &policy.boards.board;
    boards
        .iter()
        .enumerate()
        .flat_map(|(index, board)| {
            let earlier = boards.get(..index).unwrap_or_default();
            NAMINGS.iter().filter_map(move |naming| {
                let name = (naming.name)(board);
                earlier
                    .iter()
                    .any(|other| (naming.name)(other) == name)
                    .then(|| {
                        let location = Location::value(&["board", &index.to_string(), naming.key]);
                        let message = format!(
                            "Two boards have the {} `{name}`, and {}.",
                            naming.key, naming.because
                        );
                        Problem::new(PolicyFile::Board.name(), location, &message)
                    })
            })
        })
        .collect()
}

/// Returns each open card among `cards` that carries two tags in effect which disagree under `declared`, the declared tags as the given facts hold them: one entry for each such pair, with every key that the two disagree over. A closed card is never listed, nor a tag carried plain or no longer declared. The entries come in the order of the cards' ids, which is not that of their keys, and then of the tags' names; a card given twice is read once.
#[must_use]
pub fn disagreeing<'a>(
    cards: impl IntoIterator<Item = &'a Card>,
    declared: &BTreeMap<TagName, Declared>,
) -> Vec<Disagreeing> {
    let open: BTreeMap<CardId, &Card> = cards
        .into_iter()
        .filter(|card| card.closed.is_none())
        .map(|card| (card.id, card))
        .collect();
    open.into_values()
        .flat_map(|card| pairs(card, declared))
        .collect()
}

/// Returns each pair of `card`'s tags in effect under `declared` that disagree, in the order of their names.
fn pairs(card: &Card, declared: &BTreeMap<TagName, Declared>) -> Vec<Disagreeing> {
    let carried: Vec<(&TagName, &Declared)> = in_effect(card.tags.values(), declared).collect();
    let mut found = Vec::new();
    let mut rest = carried.as_slice();
    while let Some(((one, its), later)) = rest.split_first() {
        for (other, theirs) in later {
            let over = disagreement(its, theirs);
            if !over.is_empty() {
                found.push(Disagreeing {
                    card: card.id,
                    tags: [(*one).clone(), (*other).clone()],
                    over,
                });
            }
        }
        rest = later;
    }
    found
}
