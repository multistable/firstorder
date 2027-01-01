// SPDX-License-Identifier: Apache-2.0
//! A card's own fields, and the events and commands that create, edit, close, reopen and split it.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{ActorId, BoardId, CardId, CardType, ChannelId, Holder, Role, TagId};
use crate::sample::Sample;
use crate::{Grows, Open};

/// How urgent a card is, from 0 to 4: `0` says that no one has said, and is never the most urgent; `1` is the most urgent, then `2` and `3`, and `4` is the least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("examples" = [0, 1, 2, 3, 4]))]
#[serde(try_from = "u8")]
pub struct Priority(#[schemars(range(max = 4))] u8);

impl Priority {
    /// Returns the priority as a whole number: 0 where no one has said, else from 1, the most urgent, to 4.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for Priority {
    type Error = String;

    /// Reads a priority, which is a whole number from 0 to 4.
    fn try_from(n: u8) -> Result<Self, String> {
        if n > 4 {
            return Err(format!("{n} is no priority: a priority is from 0 to 4."));
        }
        Ok(Self(n))
    }
}

/// How a card was closed, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Closing {
    /// Its work merged.
    Merged,
    /// Its work was done to data, outside any repository.
    Data,
    /// It was answered, in words.
    Answer,
    /// It asks what another card asks, and that one goes on.
    Duplicate,
    /// It ended with nothing done, since no one plans its work.
    NotPlanned,
}

impl Grows for Closing {}

/// One new card that a split makes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Piece {
    /// The new card's id.
    pub card: CardId,
    /// The new card's title.
    pub title: String,
}

/// The payload of `card.created`: the card as it was created. Its tags and links follow in lines of their own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardCreated {
    /// The card's id.
    pub id: CardId,
    /// The board that it is on.
    pub board: BoardId,
    /// Its number on its board, which its key is written with.
    pub number: NonZeroU32,
    /// Its title.
    pub title: String,
    /// What it asks, in words.
    pub body: String,
    /// Its type. Absent while it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CardType>,
    /// Its priority.
    pub priority: Priority,
    /// Who asked for it.
    pub reporter: ActorId,
    /// The engineer who answers for it. Absent while it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engineer: Option<ActorId>,
    /// Who may act on it.
    pub holder: Open<Holder>,
    /// The role of the column that it stands in: a role, never the name that an install gives the column.
    pub role: Open<Role>,
    /// The card that it grew out of. Absent from a card that grew out of none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<CardId>,
    /// The channel that it came through. Absent from a line that an earlier program wrote, whose card came through `direct`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<ChannelId>,
    /// Who answers for what it asks, and for whether the outcome is right. Absent from a line that an earlier program wrote, whose card its reporter owns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<ActorId>,
}

/// The payload of `card.edited`: each field that changed, at its new value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardEdited {
    /// The new title. Absent where it did not change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The new body. Absent where it did not change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// The new type. Absent where it did not change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CardType>,
    /// The new priority. Absent where it did not change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
}

/// The payload of `card.closed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardClosed {
    /// How it was closed.
    pub how: Open<Closing>,
    /// What its closer said of it. Absent where they said nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// The payload of `card.reopened`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardReopened {
    /// Why it was opened again.
    pub reason: String,
}

/// The payload of `card.split`: the new cards that take the card's work over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardSplit {
    /// The new cards.
    pub pieces: Vec<Piece>,
}

/// What `create` takes: a new card, to put on a board.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Create {
    /// The new card's id, which the caller makes, or which a connector takes from the outside thing that the card stands for.
    pub id: CardId,
    /// Its title.
    pub title: String,
    /// What it asks, in words. Absent where it says no more than its title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Its type. Absent where its tags give it one, or nothing does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CardType>,
    /// Its priority. Absent where no one says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    /// Its tags.
    pub tags: Vec<TagId>,
    /// The board to create it on. Absent where its caller sees one board alone, to which it then goes: where they see none, or several, a create that names none is refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<BoardId>,
    /// The card that it grows out of, which passes its reporter and its place to it where its caller may read that card, and else nothing, as a card that is not there. Absent where it grows out of none. A card that a turn creates takes its reporter and its owner from the turn's own card, whatever this names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<CardId>,
    /// Whether the caller takes it at once, so that no agent starts on it. Absent where they do not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take: Option<bool>,
    /// The channel of its board that it comes through, by its id. Absent where it comes through `direct`, the board's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<ChannelId>,
}

/// What `edit` takes: each field to change, at its new value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Edit {
    /// The new title. Absent where it does not change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The new body. Absent where it does not change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// The new type. Absent where it does not change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CardType>,
    /// The new priority. Absent where it does not change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
}

/// What `close` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Close {
    /// How it is closed.
    pub how: Closing,
    /// What the closer says of it. Absent where they say nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// What `reopen` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Reopen {
    /// Why the card opens again.
    pub reason: String,
}

/// What `split` takes: the new cards that take the card's work over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Split {
    /// The new cards, each with the id that the caller makes for it.
    pub pieces: Vec<Piece>,
}

/// Returns the pieces of a split into two, for the samples.
fn pieces() -> Vec<Piece> {
    vec![
        Piece {
            card: CardId::numbered(11),
            title: "Read the new export".to_owned(),
        },
        Piece {
            card: CardId::numbered(12),
            title: "Write the new export".to_owned(),
        },
    ]
}

impl Sample for CardCreated {
    /// Returns a card created with each field that it may leave out, and one created with none of them.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                id: CardId::numbered(1),
                board: BoardId::named("factory"),
                number: NonZeroU32::MIN,
                title: "Export the log".to_owned(),
                body: "Write the whole log to a file.".to_owned(),
                r#type: Some(CardType::named("feature")),
                priority: Priority(2),
                reporter: ActorId::numbered(3),
                engineer: Some(ActorId::numbered(4)),
                holder: Holder::Program.into(),
                role: Role::Intake.into(),
                from: Some(CardId::numbered(10)),
                channel: Some(ChannelId::direct()),
                owner: Some(ActorId::numbered(5)),
            },
            Self {
                id: CardId::numbered(11),
                board: BoardId::named("factory"),
                number: NonZeroU32::MIN.saturating_add(1),
                title: "Name the export's file".to_owned(),
                body: String::new(),
                r#type: None,
                priority: Priority(0),
                reporter: ActorId::numbered(3),
                engineer: None,
                holder: Holder::NoOne.into(),
                role: Role::Intake.into(),
                from: None,
                channel: None,
                owner: None,
            },
        ]
    }
}

impl Sample for CardEdited {
    /// Returns an edit of the title, the type and the priority, and one of the body alone.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                title: Some("Export the whole log".to_owned()),
                body: None,
                r#type: Some(CardType::named("bug")),
                priority: Some(Priority(1)),
            },
            Self {
                title: None,
                body: Some("Write the whole log to one file.".to_owned()),
                r#type: None,
                priority: None,
            },
        ]
    }
}

impl Sample for CardClosed {
    /// Returns a card closed with words, and one closed with none.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                how: Closing::Merged.into(),
                words: Some("Merged, and the export runs.".to_owned()),
            },
            Self {
                how: Closing::Duplicate.into(),
                words: None,
            },
        ]
    }
}

impl Sample for CardReopened {
    fn samples() -> Vec<Self> {
        vec![Self {
            reason: "The export drops the last line.".to_owned(),
        }]
    }
}

impl Sample for CardSplit {
    fn samples() -> Vec<Self> {
        vec![Self { pieces: pieces() }]
    }
}

impl Sample for Create {
    /// Returns a new card that says its body, priority, board, channel and whether to take the card, and one that says only its title.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                id: CardId::numbered(1),
                title: "Export the log".to_owned(),
                body: Some("Write the whole log to a file.".to_owned()),
                r#type: None,
                priority: Some(Priority(0)),
                tags: vec![TagId::named("channel-manual")],
                board: Some(BoardId::named("factory")),
                from: None,
                take: Some(false),
                channel: Some(ChannelId::direct()),
            },
            Self {
                id: CardId::numbered(11),
                title: "Name the export's file".to_owned(),
                body: None,
                r#type: None,
                priority: None,
                tags: Vec::new(),
                board: None,
                from: None,
                take: None,
                channel: None,
            },
        ]
    }
}

impl Sample for Edit {
    /// Returns an edit of the body and the priority, and one of the title and the type.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                title: None,
                body: Some("Write the whole log to one file.".to_owned()),
                r#type: None,
                priority: Some(Priority(4)),
            },
            Self {
                title: Some("Export the whole log".to_owned()),
                body: None,
                r#type: Some(CardType::named("bug")),
                priority: None,
            },
        ]
    }
}

impl Sample for Close {
    fn samples() -> Vec<Self> {
        vec![Self {
            how: Closing::Answer,
            words: None,
        }]
    }
}

impl Sample for Reopen {
    fn samples() -> Vec<Self> {
        vec![Self {
            reason: "The export drops the last line.".to_owned(),
        }]
    }
}

impl Sample for Split {
    fn samples() -> Vec<Self> {
        vec![Self { pieces: pieces() }]
    }
}
