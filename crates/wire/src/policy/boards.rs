// SPDX-License-Identifier: Apache-2.0
//! The file `board.toml`: the install's boards, each with its prefix, its columns, its types of card and its reopen window.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{BoardId, CardType, Prefix, Role};
use crate::sample::Sample;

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
    /// Whether the board is open to the whole organisation. Absent where it is. A command of a person or an extension on a closed one, and a read of a card there, is answered as on a board that is not there, but to an admin, to whoever the policy lists as an owner, an engineer or a reporter, and to whoever is granted a role of a board there or, but a guest's, at the organisation; and the feed leaves its lines out for anyone else.
    #[serde(default = "open")]
    pub open: bool,
    /// The board's columns, each with its name and its role (of a column).
    pub columns: Vec<Column>,
    /// The types of card that the board takes, each with what the board says of it.
    pub types: BTreeMap<CardType, Type>,
    /// How many whole days after its close a card may be taken back into work; a day is 24 hours.
    pub reopen_within_days: u32,
}

/// Returns what a board is that does not say whether it is open: open.
const fn open() -> bool {
    true
}

/// A column of a board: the name that the install gives it, and what it means to the program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Column {
    /// The column's name, which only people read.
    pub name: String,
    /// What the column means to the program.
    pub role: Role,
}

/// What a board says of a type of card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Type {
    /// Whether a card of the type waits for a person's yes before its work begins.
    pub gated: bool,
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
                prefix: Prefix::named("FO"),
                hidden: false,
                open: true,
                columns: columns.into(),
                types: types.into(),
                reopen_within_days: 14,
            }],
        }]
    }
}
