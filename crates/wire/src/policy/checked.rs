// SPDX-License-Identifier: Apache-2.0
//! What `policy check` answers of a policy that holds: the files that it read, and each open card whose tags disagree under it.
//!
//! Cards that disagree refuse nothing: they are listed, so that whoever changes the policy sees which cards the change sets apart.

use schemars::JsonSchema;
use serde::Serialize;

use crate::board::{CardId, TagName};
use crate::policy::PolicyFile;
use crate::sample::Sample;

/// What `policy check` answers of a policy that holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Checked {
    /// The policy's files that were read, in the order in which they are read.
    pub read: Vec<PolicyFile>,
    /// Each open card two of whose tags disagree under the policy, a pair of tags to an entry, in the order of the cards' ids and then of the tags' names. Empty where none do.
    pub disagreeing: Vec<Disagreeing>,
}

/// An open card two of whose tags disagree under the policy, and what they disagree over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Disagreeing {
    /// The card.
    pub card: CardId,
    /// The two tags, in the order of their names.
    pub tags: [TagName; 2],
    /// What they disagree over.
    pub over: Over,
}

/// What two tags of one card disagree over, by its key in `tags.toml`, from a set that may grow: their group, or an effect that takes one value on a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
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

impl Sample for Checked {
    /// Returns an answer that read every file and lists one card, whose tags disagree pair by pair over each key, in the answer's order.
    fn samples() -> Vec<Self> {
        let pair = |first: &str, second: &str| [TagName::named(first), TagName::named(second)];
        let disagreeing = [
            (pair("channel:manual", "channel:night"), Over::Group),
            (pair("channel:manual", "product"), Over::Accept),
            (pair("channel:night", "routed"), Over::Route),
            (pair("channel:night", "run-fake"), Over::Runner),
            (pair("channel:night", "typed"), Over::Type),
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
