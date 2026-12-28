// SPDX-License-Identifier: Apache-2.0
//! What the board makes of a policy, as law 18 states it: its judgement of the policy, what it refuses in the policy itself, said as its problems; and the listing of the open cards that carry two tags in effect which disagree under it, which refuses nothing.
//!
//! Both are pure: the policy, the cards and the declared tags come as values, with ids throughout, and nothing here asks a store for them. Whoever checks a policy that reads refuses it by `wire::policy::refusal` of the problems, beside those of the other contexts; a policy that does not read is refused by its reading and never judged here.

mod in_every_policy;

use std::collections::{BTreeMap, BTreeSet};

use wire::board::{CardId, TagName};
use wire::policy::{Board, Disagreeing, Policy, PolicyFile};
use wire::{Location, Problem};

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

/// Returns what the board refuses in `policy`, as its problems: a board whose id or prefix an earlier board has, at the later entry, one problem for each key that repeats, in the order of the entries and then of the keys; then a tag whose lead no person of the policy is, at its lead, in the order of the tags' names; then, for the tag [`PAUSED`](wire::policy::PAUSED) and then for [`QUARANTINED`](wire::policy::QUARANTINED), a problem at the tag where the policy declares none, or else, in the order of the keys in `tags.toml`, at each of its group and its effects but its hold that it declares, at its `set_by` where a kind of session sets it, or anyone sets `quarantined`, and at its `hold` where it is a hold of writes or of landing, or none. Empty where the policy names each board once, each lead is a person, and it declares both tags, each with a hold of turns, no such setter, no group and no effect but its hold.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
    boards(policy)
        .into_iter()
        .chain(leads(policy))
        .chain(in_every_policy::problems(policy))
        .collect()
}

/// Returns a problem for each board whose id or prefix an earlier board has, as [`problems`] says.
fn boards(policy: &Policy) -> Vec<Problem> {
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

/// Returns a problem for each tag whose lead no person of the policy is, by the email in any case of its letters `A` to `Z`, at the pointer of its lead, in the order of the tags' names.
fn leads(policy: &Policy) -> Vec<Problem> {
    let people: BTreeSet<String> = policy
        .people
        .person
        .iter()
        .map(|person| person.email.folded())
        .collect();
    policy
        .tags
        .tag
        .iter()
        .filter_map(|(name, tag)| {
            let lead = &tag.route.as_ref()?.lead;
            (!people.contains(&lead.folded())).then(|| {
                let location = Location::value(&["tag", name.as_str(), "route", "lead"]);
                let message = format!(
                    "No person of `people.toml` has the email `{lead}`, and a tag's lead is the person whom the cards that it brings go to."
                );
                Problem::new(PolicyFile::Tags.name(), location, &message)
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
