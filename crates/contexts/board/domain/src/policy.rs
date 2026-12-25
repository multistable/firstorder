// SPDX-License-Identifier: Apache-2.0
//! What the board makes of a policy, as law 18 states it: its judgement of the policy, what it refuses in the policy itself, said as its problems; and the listing of the open cards that carry two tags in effect which disagree under it, which refuses nothing.
//!
//! Both are pure: the policy, the cards and the declared tags come as values, with ids throughout, and nothing here asks a store for them. Whoever checks a policy that reads refuses it by `wire::policy::refusal` of the problems, beside those of the other contexts; a policy that does not read is refused by its reading and never judged here.

use std::collections::BTreeMap;

use wire::board::{CardId, TagName};
use wire::policy::{Board, Disagreeing, Hold, PAUSED, Policy, PolicyFile, Setter, Stops, Tag};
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

/// Returns what the board refuses in `policy`, as its problems: a board whose id or prefix an earlier board has, at the later entry, one problem for each key that repeats, in the order of the entries and then of the keys; then a tag whose lead no person of the policy is, at its lead, in the order of the tags' names; then a problem at the tag [`PAUSED`] where the policy declares none, or else, in the order of the keys in `tags.toml`, at each of its group and its effects but its hold that it declares, at its `set_by` where a kind of session sets it, and at its `hold` where it is a hold of writes or of landing, or none. Empty where the policy names each board once, each lead is a person, and it declares a `paused` that holds turns, that no kind of session sets, and that declares no group and no effect but its hold.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
    boards(policy)
        .into_iter()
        .chain(leads(policy))
        .chain(paused(policy))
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

/// What is said of a policy that declares no tag [`PAUSED`].
const UNDECLARED: &str = "`tags.toml` declares no tag `paused`, and every policy declares it, so that a person can stop a card's turns: add `[tag.paused]`, with its `means` and `hold = { what = \"turns\" }`.";

/// What is said of a tag [`PAUSED`] that a kind of session sets.
const SET_BY_A_KIND: &str = "A kind of session may set the tag `paused`, and no agent lifts it: take each `kind:` out of `set_by` under `[tag.paused]` in `tags.toml`.";

/// What is said of a tag [`PAUSED`] whose hold is of writes or of landing, or none.
const NOT_TURNS: &str = "The tag `paused` does not hold turns, and it is what stops a card's turns: write `hold = { what = \"turns\" }` under `[tag.paused]` in `tags.toml`.";

/// Why the tag [`PAUSED`] declares no group and no effect that takes one value: such a key can clash with another tag on a card.
const CLASHES: &str = "it declares no group and no route, type, acceptance or runner, so that a person can put it on every card";

/// Why the tag [`PAUSED`] declares no scope and no requirement: they clash with no tag, and a pause is its hold alone.
const ONLY_ITS_HOLD: &str =
    "it declares no scope and no requirement, since a pause is its hold and nothing else";

/// A key of the tag [`PAUSED`] beside its hold, which it declares none of: its group, or an effect but its hold.
#[derive(Clone, Copy)]
enum Beside {
    /// `group`.
    Group,
    /// `route`.
    Route,
    /// `type`.
    Type,
    /// `accept`.
    Accept,
    /// `runner`.
    Runner,
    /// `scope`.
    Scope,
    /// `require`.
    Require,
}

impl Beside {
    /// The key, as `tags.toml` writes it.
    const fn key(self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::Route => "route",
            Self::Type => "type",
            Self::Accept => "accept",
            Self::Runner => "runner",
            Self::Scope => "scope",
            Self::Require => "require",
        }
    }

    /// Why the tag declares no such key.
    const fn why(self) -> &'static str {
        match self {
            Self::Group | Self::Route | Self::Type | Self::Accept | Self::Runner => CLASHES,
            Self::Scope | Self::Require => ONLY_ITS_HOLD,
        }
    }

    /// What is said of a tag [`PAUSED`] that declares this key.
    fn message(self) -> String {
        let (key, why) = (self.key(), self.why());
        format!(
            "The tag `paused` declares `{key}`, and {why}: take `{key}` out of `[tag.paused]` in `tags.toml`."
        )
    }
}

/// Returns the problems of the tag [`PAUSED`]: one at the tag where the policy declares none; else, in the order of the keys in `tags.toml`, one at each of its `group`, `route`, `type`, `accept`, `runner`, `scope` and `require` that it declares, one at its `set_by` where a kind of session is among its setters, however many, and one at its `hold` where it has none, or one of writes or of landing. Its `means`, and the actors of its `set_by`, are no problem.
fn paused(policy: &Policy) -> Vec<Problem> {
    let problem = |key: &str, message: &str| {
        Problem::new(
            PolicyFile::Tags.name(),
            Location::value(&["tag", PAUSED, key]),
            message,
        )
    };
    let declared = policy
        .tags
        .tag
        .iter()
        .find(|(name, _)| name.as_str() == PAUSED);
    let Some((_, tag)) = declared else {
        return vec![Problem::new(
            PolicyFile::Tags.name(),
            Location::value(&["tag", PAUSED]),
            UNDECLARED,
        )];
    };
    let Tag {
        means: _,
        group,
        set_by,
        route,
        card_type,
        accept,
        hold,
        runner,
        scope,
        require,
    } = tag;
    let by_a_kind = set_by.iter().any(|setter| match setter {
        Setter::Kind(_) => true,
        Setter::Actor(_) => false,
    });
    let holds_turns = match hold {
        Some(Hold { what: Stops::Turns }) => true,
        Some(Hold {
            what: Stops::Writes | Stops::Landing,
        })
        | None => false,
    };
    let beside = |key: Beside, declares: bool| declares.then(|| problem(key.key(), &key.message()));
    [
        beside(Beside::Group, group.is_some()),
        by_a_kind.then(|| problem("set_by", SET_BY_A_KIND)),
        beside(Beside::Route, route.is_some()),
        beside(Beside::Type, card_type.is_some()),
        beside(Beside::Accept, accept.is_some()),
        (!holds_turns).then(|| problem("hold", NOT_TURNS)),
        beside(Beside::Runner, runner.is_some()),
        beside(Beside::Scope, scope.is_some()),
        beside(Beside::Require, !require.is_empty()),
    ]
    .into_iter()
    .flatten()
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
