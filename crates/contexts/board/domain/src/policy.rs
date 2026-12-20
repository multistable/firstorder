// SPDX-License-Identifier: Apache-2.0
//! The board's judgements of a policy, as law 18 states them: what the board refuses in the policy itself, said as its problems; the declared tags as the board's rules read them; and which open cards carry two tags in effect that disagree under it.
//!
//! All three are pure: the policy, the cards and the declared tags come as values, with ids throughout, the declared tags' from their caller, and nothing here asks a store for them. Whoever checks a policy that reads refuses it by `wire::policy::refusal` of the problems, beside those of the other contexts; a policy that does not read is refused by its reading and never judged here.

use std::collections::BTreeMap;

use wire::board::{ActorId, CardId, TagName};
use wire::policy::{Board, Disagreeing, Location, Policy, PolicyFile, Problem, Requirement};

use crate::card::Card;
use crate::given::{Acceptance, Declared, Required, Route, Setter, TagType};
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

/// Returns what the board refuses in `policy`, as its problems: a board whose id or prefix an earlier board has, at the later entry, one problem for each key that repeats, in the order of the entries and then of the keys; then a tag whose lead no person of the policy is, at its lead, in the order of the tags' names. Empty where the policy names each board once and each lead is a person.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
    boards(policy).into_iter().chain(leads(policy)).collect()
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

/// Returns a problem for each tag whose lead no person of the policy is, by the email as it is written, at the pointer of its lead, in the order of the tags' names.
fn leads(policy: &Policy) -> Vec<Problem> {
    let people = &policy.people.person;
    policy
        .tags
        .tag
        .iter()
        .filter_map(|(name, tag)| {
            let lead = &tag.route.as_ref()?.lead;
            (!people.iter().any(|person| person.email == *lead)).then(|| {
                let location = Location::value(&["tag", name.as_str(), "route", "lead"]);
                let message = format!(
                    "No person of `people.toml` has the email `{lead}`, and a tag's lead is the person whom the cards that it brings go to."
                );
                Problem::new(PolicyFile::Tags.name(), location, &message)
            })
        })
        .collect()
}

/// Returns the declared tags of `policy` as the board's rules read them, with the effects that the board judges. Each name of an actor, a lead's, a setter's and an acceptor's, becomes the id that `id` gives it, and the caller gives one id for each distinct name: so a person's email that names a setter or an acceptor is that person, and any other name of an actor is an actor of its own, since no policy file lists extensions yet. A hold, a scope and a status that a tag requires are the effects of other contexts, and are left out.
#[must_use]
pub fn declared(
    policy: &Policy,
    mut id: impl FnMut(&str) -> ActorId,
) -> BTreeMap<TagName, Declared> {
    let mut declared = BTreeMap::new();
    for (name, tag) in &policy.tags.tag {
        let setters = tag
            .set_by
            .iter()
            .map(|setter| match setter {
                wire::policy::Setter::Kind(kind) => Setter::Kind(*kind),
                wire::policy::Setter::Actor(actor) => Setter::Actor(id(actor.as_str())),
            })
            .collect();
        let route = tag.route.as_ref().map(|route| Route {
            lead: id(route.lead.as_str()),
            cap_per_day: route.cap_per_day,
        });
        let acceptance = tag.accept.as_ref().map(|accept| match accept {
            wire::policy::Acceptance::Engineer => Acceptance::Engineer,
            wire::policy::Acceptance::Creator { actors } => {
                Acceptance::Creator(actors.iter().map(|actor| id(actor.as_str())).collect())
            }
            wire::policy::Acceptance::Nobody => Acceptance::Nobody,
        });
        let requires = tag
            .require
            .iter()
            .filter_map(|requirement| match requirement {
                Requirement::Check { check, before } => Some(Required {
                    check: check.clone(),
                    before: *before,
                }),
                Requirement::Status {
                    status: _,
                    before: _,
                } => None,
            })
            .collect();
        let card_type = tag.card_type.as_ref().map(|typed| TagType {
            is: typed.is.clone(),
            gated: typed.gated,
        });
        declared.insert(
            name.clone(),
            Declared {
                group: tag.group.clone(),
                setters,
                route,
                card_type,
                acceptance,
                runner: tag.runner.clone(),
                requires,
            },
        );
    }
    declared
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
