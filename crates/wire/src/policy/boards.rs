// SPDX-License-Identifier: Apache-2.0
//! The file `board.toml`: the install's boards, each with its prefix, its columns, its types of card and its reopen window.

use std::collections::BTreeMap;
use std::fmt::{self, Display, Formatter};

use serde::Deserialize;

use crate::board::{BoardId, CardType, Role};
use crate::sample::Sample;
use crate::{Code, Refusal};

/// The file `board.toml`: each board of the install, as `[[board]]` lists it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boards {
    /// The boards, in the order that the file lists them.
    pub board: Vec<Board>,
}

/// One board: a set of cards with its own prefix, columns and types of card.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    /// The board's id, which a card names its board by.
    pub id: BoardId,
    /// The letters that open the keys of the board's cards.
    pub prefix: Prefix,
    /// Whether the board is left out of the lists that show every board. Absent where it is shown.
    #[serde(default)]
    pub hidden: bool,
    /// The board's columns, each with its name and its role (of a column).
    pub columns: Vec<Column>,
    /// The types of card that the board takes, each with what the board says of it.
    pub types: BTreeMap<CardType, Type>,
    /// How many whole days after its close a card may be taken back into work; a day is 24 hours.
    pub reopen_within_days: u32,
}

/// A column of a board: the name that the install gives it, and what it means to the program.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    /// The column's name, which only people read.
    pub name: String,
    /// What the column means to the program.
    pub role: Role,
}

/// What a board says of a type of card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Type {
    /// Whether a card of the type waits for a person's yes before its work begins.
    pub gated: bool,
}

/// The letters that open the keys of a board's cards: one or more capitals, from A to Z.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(try_from = "String")]
pub struct Prefix(String);

impl Prefix {
    /// Returns the prefix as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Prefix {
    type Error = Refusal;

    /// Reads a prefix, and refuses one that is empty or holds anything but capitals from A to Z.
    fn try_from(text: String) -> Result<Self, Refusal> {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(Refusal::new(
                Code::BadRef,
                "A board's prefix is one or more capitals from A to Z.",
            ));
        }
        Ok(Self(text))
    }
}

impl Display for Prefix {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Sample for Boards {
    /// Returns a board whose nine columns each have their own role, with three types of card, the last of which is not gated.
    fn samples() -> Vec<Self> {
        let columns = [
            ("Triage", Role::Intake),
            ("Backlog", Role::WaitingForYes),
            ("Todo", Role::WaitingToStart),
            ("In Progress", Role::Working),
            ("Needs Input", Role::NeedsPerson),
            ("Awaiting Sign-off", Role::AwaitingSignoff),
            ("Releasing", Role::Landing),
            ("Done", Role::Done),
            ("Canceled", Role::Dropped),
        ]
        .map(|(name, role)| Column {
            name: name.to_owned(),
            role,
        });
        let types = [("bug", true), ("feature", true), ("question", false)]
            .map(|(name, gated)| (CardType::named(name), Type { gated }));
        vec![Self {
            board: vec![Board {
                id: BoardId::named("main"),
                prefix: Prefix("FO".to_owned()),
                hidden: false,
                columns: columns.into(),
                types: types.into(),
                reopen_within_days: 14,
            }],
        }]
    }
}
