// SPDX-License-Identifier: Apache-2.0
//! A card's links: the events and commands that tie a card to a thing outside it, or to another card, and undo the tie.

use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::board::{CardId, LinkId, LinkKind};
use crate::open::known;
use crate::sample::Sample;
use crate::{Grows, Open};

/// The kind of a link from a card to the card that it duplicates, with its sentence.
const DUPLICATE: (&str, &str) = (
    "duplicate",
    "The card asks what the card that the link points at asks, and that card is the one that goes on.",
);

/// The kind of a link from a card to a pull request of its own, with its sentence.
const PULL: (&str, &str) = (
    "pull",
    "The link's address names a pull request of the card, written `owner/name#number`, whose state the card's log follows.",
);

/// The kinds of link that a rule reads, whichever context's rule it is, each with its sentence. Any other kind is a name that no rule reads.
const READ: &[(&str, &str)] = &[DUPLICATE, PULL];

impl LinkKind {
    /// Returns the kind of a link from a card to the card that it duplicates, which goes on in its place.
    #[must_use]
    pub fn duplicate() -> Self {
        Self::named(DUPLICATE.0)
    }

    /// Returns the kind of a link from a card to a pull request of its own, whose state its log follows.
    #[must_use]
    pub fn pull() -> Self {
        Self::named(PULL.0)
    }
}

/// Tells the schema of a link's kind the kinds that a rule reads.
pub(crate) fn kinds(schema: &mut Schema) {
    known(schema, READ);
}

/// What a link points at, in one of a set of forms that may grow.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "form", content = "locator", rename_all = "snake_case")]
pub enum Target {
    /// Another card, by its id.
    Card(CardId),
    /// A thing outside the board, by its address.
    Address(String),
}

/// The forms of a target that this program knows, by their names alone.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Form {
    /// Another card.
    Card,
    /// A thing outside the board.
    Address,
}

/// A target that this program cannot read is one of another form where its form is a text that names none that it knows, and it has a locator.
impl Grows for Target {
    fn another(value: &Value) -> bool {
        value.get("locator").is_some()
            && value
                .get("form")
                .is_some_and(|form| form.is_string() && Form::deserialize(form).is_err())
    }
}

/// The payload of `link.added`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LinkAdded {
    /// The link's id.
    pub link: LinkId,
    /// What sort of thing it ties the card to.
    pub kind: LinkKind,
    /// What it points at.
    pub target: Open<Target>,
}

/// The payload of `link.removed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LinkRemoved {
    /// The link.
    pub link: LinkId,
    /// Why it was taken away, in words.
    pub reason: String,
}

/// What `link` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Link {
    /// The new link's id, which the caller makes.
    pub link: LinkId,
    /// What sort of thing it ties the card to.
    pub kind: LinkKind,
    /// What it points at.
    pub target: Target,
}

/// What `unlink` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Unlink {
    /// The link.
    pub link: LinkId,
    /// Why it is taken away, in words.
    pub reason: String,
}

impl Sample for LinkAdded {
    /// Returns a link of each form: to a card, and to a thing outside the board.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                link: LinkId::numbered(31),
                kind: LinkKind::named("related"),
                target: Target::Card(CardId::numbered(10)).into(),
            },
            Self {
                link: LinkId::numbered(32),
                kind: LinkKind::named("thread"),
                target: Target::Address("https://example.com/threads/1".to_owned()).into(),
            },
        ]
    }
}

impl Sample for LinkRemoved {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
            reason: "It is about another export.".to_owned(),
        }]
    }
}

impl Sample for Link {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
            kind: LinkKind::named("related"),
            target: Target::Card(CardId::numbered(10)),
        }]
    }
}

impl Sample for Unlink {
    fn samples() -> Vec<Self> {
        vec![Self {
            link: LinkId::numbered(31),
            reason: "It is about another export.".to_owned(),
        }]
    }
}
