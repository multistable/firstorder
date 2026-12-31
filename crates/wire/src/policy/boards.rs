// SPDX-License-Identifier: Apache-2.0
//! The file `board.toml`: the organisation's boards, each as its entry writes it, and each in force, with its prefix, its columns, its types of card and its reopen window.
//!
//! An entry may leave out each value but its id, and what it leaves out stays left out: [`Boards`] holds what the file says, which is what is read, shown and written of a board, and [`Boards::in_force`] what every rule judges by.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};

use crate::board::{BoardId, CardType, Prefix, Role};
use crate::object::{BoardSpec, Id};
use crate::sample::Sample;
use crate::{Code, Refusal};

/// The file `board.toml`: each board of the organisation, as `[[board]]` lists it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boards {
    /// The boards, in the order that the file lists them.
    pub board: Vec<BoardEntry>,
}

impl Boards {
    /// Returns each board in force, in the order that the file lists them, with each value that its entry leaves out as [`BoardSpec::in_force`] says, where `default` is the default board.
    #[must_use]
    pub fn in_force(&self, default: &Board) -> Vec<Board> {
        let boards = self.board.iter();
        boards
            .map(|entry| entry.spec.in_force(&entry.id, default).0)
            .collect()
    }
}

/// One board as its entry of `board.toml` writes it: its id, and each value that the entry gives and none that it leaves out.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "Written")]
pub struct BoardEntry {
    /// The board's id, a slug as every object's is, which a card names its board by.
    pub id: Id,
    /// What the entry says of the board beside it.
    pub spec: BoardSpec,
}

/// The keys of an entry, each written out: a reader of a spec that stands beside the id in one table would refuse no key that it does not know.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    /// The key of [`BoardEntry::id`].
    id: Id,
    /// The key of [`BoardSpec::prefix`].
    prefix: Option<Prefix>,
    /// The key of [`BoardSpec::name`].
    name: Option<BoardName>,
    /// The key of [`BoardSpec::hidden`].
    hidden: Option<bool>,
    /// The key of [`BoardSpec::open`].
    open: Option<bool>,
    /// The key of [`BoardSpec::columns`].
    columns: Option<Vec<Column>>,
    /// The key of [`BoardSpec::types`].
    types: Option<BTreeMap<CardType, Type>>,
    /// The key of [`BoardSpec::reopen_within_days`].
    reopen_within_days: Option<u32>,
}

impl From<Written> for BoardEntry {
    fn from(written: Written) -> Self {
        let Written {
            id,
            prefix,
            name,
            hidden,
            open,
            columns,
            types,
            reopen_within_days,
        } = written;
        Self {
            id,
            spec: BoardSpec {
                prefix,
                name,
                hidden,
                open,
                columns,
                types,
                reopen_within_days,
            },
        }
    }
}

/// A board's name, which people read: 1 to 60 characters on one line, with no white space at either end. Nothing finds a board by its name, and two boards may have one name. One that holds hidden text, which a reader does not see, is refused with the policy that would hold it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
#[schemars(transform = BoardName::one_line)]
pub struct BoardName(String);

impl BoardName {
    /// The most characters that a name holds.
    const LONGEST: usize = 60;

    /// The pattern of one line with no white space at either end, which the name's schema publishes: a line is ended by a control character or by one of Unicode's two separators, U+2028 and U+2029.
    const ONE_LINE: &str = r"^[^\s\u0000-\u001f\u007f-\u009f]([^\u0000-\u001f\u007f-\u009f\u2028\u2029]*[^\s\u0000-\u001f\u007f-\u009f])?$";

    /// Gives the name's schema its bounds and its pattern, which a schema takes from `String` without.
    fn one_line(schema: &mut Schema) {
        schema.insert("minLength".to_owned(), 1.into());
        schema.insert("maxLength".to_owned(), Self::LONGEST.into());
        schema.insert("pattern".to_owned(), Self::ONE_LINE.into());
    }

    /// Returns the name as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for BoardName {
    type Error = Refusal;

    /// Reads a name, and refuses one that is empty, too long, of two lines, or that begins or ends with white space.
    fn try_from(text: String) -> Result<Self, Refusal> {
        let fits = (1..=Self::LONGEST).contains(&text.chars().count());
        let ends_a_line =
            |letter: char| letter.is_control() || matches!(letter, '\u{2028}' | '\u{2029}');
        if !fits || text.trim() != text || text.contains(ends_a_line) {
            return Err(Refusal::new(
                Code::BadRef,
                "A board's name is 1 to 60 characters on one line, with no white space at either end.",
            ));
        }
        Ok(Self(text))
    }
}

/// One board in force: a set of cards with its own prefix, columns and types of card, each value as its entry gives it or as the default board does.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    /// The board's id, which a card names its board by.
    pub id: BoardId,
    /// The letters that open the keys of the board's cards.
    pub prefix: Prefix,
    /// Whether the board is left out of the pages that show the cards of every board. The list of the boards holds it all the same, since it is the configuration. Absent where it is shown.
    #[serde(default)]
    pub hidden: bool,
    /// Whether the board is open to the whole organisation. Absent where it is. A person's or an extension's command on a closed one, or read of it or of a card there, is answered as on a board that is not there, but to an admin, to whoever the policy lists as an owner, an engineer or a reporter, and to whoever is granted a role of a board there or, but a guest's, at the organisation; and the feed leaves its lines out for anyone else.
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

/// The default policy's `board.toml`, read as the one board that it lists, in force as it is written, since it has no other board to take a value from.
#[derive(Deserialize)]
struct Stated {
    /// The board.
    board: [Board; 1],
}

/// Returns the default board, the default policy's one: what is in force of a board whose entry leaves out its columns, its types of card, its reopen window, whether it is hidden or whether it is open.
#[must_use]
pub fn default_board() -> &'static Board {
    static STATED: LazyLock<Stated> = LazyLock::new(|| {
        #[expect(
            clippy::expect_used,
            reason = "the text is a constant of the program, and the test `the_default_board_is_the_default_policys_one` reads it"
        )]
        toml::from_str(include_str!("default/board.toml"))
            .expect("the default policy's board file lists one board that gives each value")
    });
    let Stated { board: [board] } = &*STATED;
    board
}

/// A column of a board: the name that the organisation gives it, and what it means to the program.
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
    /// Returns a board whose nine columns each have their own role, with three types of card, the last of which is not gated, and which says neither whether it is hidden nor whether it is open.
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
            board: vec![BoardEntry {
                id: Id::named("main"),
                spec: BoardSpec {
                    prefix: Some(Prefix::named("FO")),
                    name: None,
                    hidden: None,
                    open: None,
                    columns: Some(columns.into()),
                    types: Some(types.into()),
                    reopen_within_days: Some(14),
                },
            }],
        }]
    }
}
