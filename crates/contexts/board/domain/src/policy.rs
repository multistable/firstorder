// SPDX-License-Identifier: Apache-2.0
//! What the board makes of a policy, as law 18 states it: its judgement of the policy, what it refuses in the policy itself, said as its problems; and the listing of the open cards that carry two tags in effect which disagree under it, which refuses nothing.
//!
//! Both are pure: the policy, the cards and the declared tags come as values, with ids throughout, and nothing here asks a store for them. Whoever checks a policy that reads refuses it by `wire::policy::refusal` of the problems, beside those of the other contexts; a policy that does not read is refused by its reading and never judged here.

mod in_every_policy;

use std::collections::{BTreeMap, BTreeSet};

use hidden_text::hides;
use wire::board::{CardId, PROOF, TagId};
use wire::policy::{
    Acceptance, ActorName, Board, Disagreeing, Email, Policy, PolicyFile, Requirement, Setter, Tag,
    default_board,
};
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

/// Returns what the board refuses in `policy`, as its problems: a board whose id or prefix an earlier board has, the prefix as it is in force where an entry leaves it out, at the later entry, one problem for each key that repeats, in the order of the entries and then of the keys, and after them, for the same entry, its name where that holds hidden text; then each email address that a tag gives as an actor of its `set_by`, as its lead or as an actor of its `accept`, and that no person of the policy has, at that address, in the order of the tags' ids and then of the keys in `tags.toml`; then, for the tag [`PAUSED`](wire::policy::PAUSED) and then for [`QUARANTINED`](wire::policy::QUARANTINED), a problem at the tag where the policy declares none, or else, in the order of the keys in `tags.toml`, at each of its group and its effects but its hold that it declares, at its `set_by` where a kind of session sets it, or anyone sets `quarantined`, and at its `hold` where it is a hold of writes or of landing, or none; then each requirement of a tag whose check is named `proof`, as no check is; and last, the organisation's zone, where `settings.toml` gives a name that no zone of the time zone database has. Empty where the policy names each board once, each address that a tag names is a person's, it declares both tags, each with a hold of turns, no such setter, no group and no effect but its hold, no tag requires the check `proof`, and its zone is one or is left out.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
    boards(policy)
        .into_iter()
        .chain(nobodies(policy))
        .chain(in_every_policy::problems(policy))
        .chain(proofs(policy))
        .chain(no_zone(policy))
        .collect()
}

/// Returns a problem for each requirement of a tag whose check is named [`PROOF`], at that name, in the order of the tags' ids and then of the requirements: the board refuses to set a check of that name, so that nobody could meet such a requirement.
fn proofs(policy: &Policy) -> Vec<Problem> {
    let mut found = Vec::new();
    for (tag, declared) in &policy.tags.tag {
        for (index, requirement) in declared.require.iter().enumerate() {
            let check = match requirement {
                Requirement::Check { check, before: _ } => check,
                Requirement::Status {
                    status: _,
                    repository: _,
                    before: _,
                } => continue,
            };
            if check.as_str() == PROOF {
                found.push(Problem::new(
                    PolicyFile::Tags.name(),
                    Location::value(&["tag", tag.as_str(), "require", &index.to_string(), "check"]),
                    &format!(
                        "The tag `{tag}` requires the check `{PROOF}`, and no check is named `{PROOF}`, so that nobody could set it: require a check of another name, or take the requirement out. What ran on a card's change is said by the command `proof`, which holds up no stage."
                    ),
                ));
            }
        }
    }
    found
}

/// Returns the problem of the organisation's zone, where the policy gives one whose name no zone has, in any case of its letters, in the time zone database that is built into the program. The system's own database is never asked, so that a policy is judged alike wherever the program runs.
fn no_zone(policy: &Policy) -> Option<Problem> {
    let zone = policy.settings.zone.as_deref()?;
    if jiff_tzdb::get(zone).is_some() {
        return None;
    }
    let message = format!(
        "No zone of the time zone database has the name `{zone}`: write a name that one has, as `Europe/London`, or leave `zone` out, and it is `UTC`."
    );
    Some(Problem::new(
        PolicyFile::Settings.name(),
        Location::value(&["zone"]),
        &message,
    ))
}

/// Returns a problem for each board whose id or prefix an earlier board has, and for each whose name holds hidden text, as [`problems`] says.
fn boards(policy: &Policy) -> Vec<Problem> {
    let boards = policy.boards.in_force(default_board());
    let entries = policy.boards.board.iter().zip(&boards).enumerate();
    entries
        .flat_map(|(index, (entry, board))| {
            let problem = move |key: &str, message: &str| {
                let location = Location::value(&["board", &index.to_string(), key]);
                Problem::new(PolicyFile::Board.name(), location, message)
            };
            let earlier = boards.get(..index).unwrap_or_default();
            let twice = NAMINGS.iter().filter_map(move |naming| {
                let name = (naming.name)(board);
                let message = format!(
                    "Two boards have the {} `{name}`, and {}.",
                    naming.key, naming.because
                );
                let mut others = earlier.iter().map(naming.name);
                others
                    .any(|other| other == name)
                    .then(|| problem(naming.key, &message))
            });
            let name = entry.spec.name.as_ref();
            let hiding = name.filter(|name| hides(name.as_str())).map(|_| {
                let message = format!(
                    "The name of the board `{}` holds hidden text, which a reader does not see: type the name anew, without it.",
                    entry.id
                );
                problem("name", &message)
            });
            twice.chain(hiding)
        })
        .collect()
}

/// A person whom a tag names by their email address.
struct Named {
    /// The address, as the tag writes it.
    email: Email,
    /// Where the policy writes it.
    at: Location,
    /// What the tag names them for, as the end of a sentence.
    naming: String,
}

/// Returns a problem for each email address that a tag names and that no person of the policy has, in any case of its letters `A` to `Z`: at its own pointer, in the order of the tags' ids, and then of [`named`]. One rule for every person whom a tag names.
fn nobodies(policy: &Policy) -> Vec<Problem> {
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
        .flat_map(|(id, tag)| named(id, tag))
        .filter(|named| !people.contains(&named.email.folded()))
        .map(|Named { email, at, naming }| {
            let message =
                format!("No person of `people.toml` has the email `{email}`, and {naming}.");
            Problem::new(PolicyFile::Tags.name(), at, &message)
        })
        .collect()
}

/// Returns each person whom `tag`, declared under `id`, names by their address, in the order of the keys in `tags.toml`: each actor of its `set_by` that is one, as [`address`] tells, its lead, and each such actor of its `accept`.
fn named(id: &TagId, tag: &Tag) -> Vec<Named> {
    let at = |steps: &[&str]| Location::value(&[["tag", id.as_str()].as_slice(), steps].concat());
    let setters = tag.set_by.iter().enumerate().filter_map(|(index, setter)| {
        let actor = match setter {
            Setter::Kind(_) => return None,
            Setter::Actor(actor) => actor,
        };
        Some(Named {
            email: address(actor)?,
            at: at(&["set_by", &index.to_string()]),
            naming: format!("the tag `{id}` names them in its `set_by`, as one who may set it"),
        })
    });
    let lead = tag.route.iter().map(|route| Named {
        email: route.lead.clone(),
        at: at(&["route", "lead"]),
        naming: "a tag's lead is the person whom the cards that it brings go to".to_owned(),
    });
    let accepting: &[ActorName] = match &tag.accept {
        Some(Acceptance::Creator { actors }) => actors,
        Some(Acceptance::Engineer | Acceptance::Nobody) | None => &[],
    };
    let creators = accepting.iter().enumerate().filter_map(|(index, actor)| {
        Some(Named {
            email: address(actor)?,
            at: at(&["accept", "actors", &index.to_string()]),
            naming: format!(
                "the tag `{id}` names them in its `accept.actors`, as one whose creating a card accepts it"
            ),
        })
    });
    setters.chain(lead).chain(creators).collect()
}

/// Returns the email address by which `name` names a person, or none where it is no address, as no name without an `@` is: such a name may be an extension's.
#[must_use]
pub fn address(name: &ActorName) -> Option<Email> {
    name.as_str().parse().ok()
}

/// Returns each open card among `cards` that carries two tags in effect which disagree under `declared`, the declared tags as the given facts hold them: one entry for each such pair, with every key that the two disagree over. A closed card is never listed, nor a tag carried plain or no longer declared. The entries come in the order of the cards' ids, which is not that of their keys, and then of the tags' ids; a card given twice is read once.
#[must_use]
pub fn disagreeing<'a>(
    cards: impl IntoIterator<Item = &'a Card>,
    declared: &BTreeMap<TagId, Declared>,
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

/// Returns each pair of `card`'s tags in effect under `declared` that disagree, in the order of their ids.
fn pairs(card: &Card, declared: &BTreeMap<TagId, Declared>) -> Vec<Disagreeing> {
    let carried: Vec<(&TagId, &Declared)> = in_effect(card.tags.values(), declared).collect();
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
