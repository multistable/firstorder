// SPDX-License-Identifier: Apache-2.0
//! What `policy check` answers of a policy that holds: the files that it read, and each open card whose tags disagree under it.
//!
//! Cards that disagree refuse nothing: they are listed, so that whoever changes the policy sees which cards the change sets apart.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::Serialize;

use crate::board::{CardId, TagName};
use crate::policy::PolicyFile;
use crate::sample::Sample;

/// What `policy check` answers of a policy that holds.
///
/// Two tags *disagree* when a card may not carry both, as one group's or as two values of one key, which is the word's one sense in this language; `tag_conflict`, of the class `conflict`, is the code of the refusal that reports a disagreement at `create` and at `tag`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Checked {
    /// The policy's files that were read, in the order in which they are read.
    pub read: Vec<PolicyFile>,
    /// Each open card that `policy check` is given, two of whose tags disagree under the policy, a pair of tags to an entry, in the order of the cards' ids and then of the tags' names; empty where none do. A caller sees it empty today, since `policy check` is given no card.
    pub disagreeing: Vec<Disagreeing>,
}

/// An open card two of whose tags disagree under the policy, and every key that they disagree over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Disagreeing {
    /// The card.
    pub card: CardId,
    /// The two tags, in the order of their names.
    pub tags: [TagName; 2],
    /// Every key that they disagree over, each once, in the order of the keys in `tags.toml`: `group`, `route`, `type`, `accept`, `runner`. Never empty.
    #[schemars(length(min = 1))]
    pub over: BTreeSet<Over>,
}

/// A key of `tags.toml` that two tags of one card may disagree over, from a set that may grow: their group, or an effect that takes one value on a card. The cases stand in the order of the keys in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// Both are of one group, and a card carries one tag of a group at most.
    Group,
    /// Each gives a route, and the two differ: in the lead, or in the cap.
    Route,
    /// Each gives a type of card, and the two differ: in the type, or in its gate.
    Type,
    /// Each says who may accept the card, and the two differ.
    Accept,
    /// Each says how the card's turns run, and the two differ.
    Runner,
}

impl Over {
    /// Every key, in the order of the keys in `tags.toml`.
    pub const ALL: [Self; 5] = [
        Self::Group,
        Self::Route,
        Self::Type,
        Self::Accept,
        Self::Runner,
    ];

    /// Returns the key's name, as `tags.toml` and an answer write it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::Route => "route",
            Self::Type => "type",
            Self::Accept => "accept",
            Self::Runner => "runner",
        }
    }
}

impl Sample for Checked {
    /// Returns an answer that read every file and lists one card, whose tags disagree pair by pair over every key, one pair over two, in the answer's order.
    fn samples() -> Vec<Self> {
        let pair = |first: &str, second: &str| [TagName::named(first), TagName::named(second)];
        let disagreeing = [
            (
                pair("channel:manual", "channel:night"),
                BTreeSet::from([Over::Accept, Over::Group]),
            ),
            (
                pair("channel:manual", "product"),
                BTreeSet::from([Over::Accept]),
            ),
            (
                pair("channel:night", "routed"),
                BTreeSet::from([Over::Route]),
            ),
            (
                pair("channel:night", "run-fake"),
                BTreeSet::from([Over::Runner]),
            ),
            (pair("channel:night", "typed"), BTreeSet::from([Over::Type])),
        ]
        .into_iter()
        .map(|(tags, over)| Disagreeing {
            card: CardId::numbered(1),
            tags,
            over,
        })
        .collect();
        vec![Self {
            read: PolicyFile::ALL.into(),
            disagreeing,
        }]
    }
}
