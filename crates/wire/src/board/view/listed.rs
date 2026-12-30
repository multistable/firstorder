// SPDX-License-Identifier: Apache-2.0
//! A list of cards: what it is narrowed by, a card as it tells it, and its page, with the count of each column beside it.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{ActorId, BoardId, CardId, CardKey, CardType, Holder, Prefix, Role, Seq, TagId};
use crate::sample::Sample;
use crate::{Open, Page, Time};

/// What a list of cards is narrowed by: each that is given narrows it further, and where none is, it holds every open card that its reader reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardFilter {
    /// The board that a card is on.
    pub board: Option<BoardId>,
    /// The role of the column that it stands in.
    pub role: Option<Role>,
    /// Who answers for what it asks.
    pub owner: Option<ActorId>,
    /// Who may act on it.
    pub holder: Option<Holder>,
    /// A tag that it carries.
    pub tag: Option<TagId>,
    /// Its type.
    pub r#type: Option<CardType>,
}

/// A card as a list tells it, folded from its lines: what a reader finds it by and sees of it before they read it whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListedCard {
    /// Its id.
    pub id: CardId,
    /// Its key: its board's prefix, `-`, and its number.
    pub key: CardKey,
    /// Its board.
    pub board: BoardId,
    /// The number of the line that created it, by which a list is ordered: a card with a higher one is newer.
    pub created: Seq,
    /// How many lines of the log are about it.
    pub revision: NonZeroU32,
    /// Its title.
    pub title: String,
    /// Whether its title holds hidden text. Absent where it holds none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub title_hides: bool,
    /// Its type. Absent until someone gives it one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CardType>,
    /// The role of its column.
    pub role: Open<Role>,
    /// Since when it stands in a column of that role.
    pub since: Time,
    /// Who may act on it.
    pub holder: Open<Holder>,
    /// Who answers for what it asks, and for whether the outcome is right.
    pub owner: ActorId,
    /// Who asked for it.
    pub reporter: ActorId,
    /// Who answers for its work. Absent until someone is given it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engineer: Option<ActorId>,
    /// The ids of its tags, in their order.
    pub tags: Vec<TagId>,
}

/// How many cards of a list stand in the columns of one role, and since when the oldest does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ColumnCount {
    /// The role of the columns.
    pub role: Open<Role>,
    /// How many cards stand there, one at the least.
    pub cards: u32,
    /// Since when the one that has stood there longest does.
    pub oldest: Time,
}

/// A page of a list of cards, the newest first, and beside it the count of each column, over every card that its reader reads and that its filters leave, whichever page is read, and whatever role the page is narrowed to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardsPage {
    /// The page.
    #[serde(flatten)]
    pub page: Page<ListedCard>,
    /// The count of each role that a card stands in, by the role's name. A role that none stands in is not said.
    pub columns: Vec<ColumnCount>,
}

impl Sample for ListedCard {
    /// Returns a card listed with each field that it may leave out, and one with none of them.
    fn samples() -> Vec<Self> {
        Seq::new(7).map_or_default(|created| {
            let whole = Self {
                id: CardId::numbered(1),
                key: CardKey::of(&Prefix::named("FO"), NonZeroU32::MIN),
                board: BoardId::named("factory"),
                created,
                revision: NonZeroU32::MIN.saturating_add(6),
                title: "Export the log\u{e0041}".to_owned(),
                title_hides: true,
                r#type: Some(CardType::named("feature")),
                role: Role::Working.into(),
                since: Time::sample(),
                holder: Holder::Person {
                    actor: ActorId::numbered(4),
                }
                .into(),
                owner: ActorId::numbered(5),
                reporter: ActorId::numbered(3),
                engineer: Some(ActorId::numbered(4)),
                tags: vec![TagId::named("log")],
            };
            let bare = Self {
                title: "Name the export's file".to_owned(),
                title_hides: false,
                r#type: None,
                role: Role::Intake.into(),
                holder: Holder::Program.into(),
                engineer: None,
                tags: Vec::new(),
                ..whole.clone()
            };
            vec![whole, bare]
        })
    }
}

impl Sample for CardsPage {
    /// Returns each page of the sample cards, beside the count of a column.
    fn samples() -> Vec<Self> {
        let columns = vec![ColumnCount {
            role: Role::Working.into(),
            cards: 1,
            oldest: Time::sample(),
        }];
        let of = |page| Self {
            page,
            columns: columns.clone(),
        };
        Page::samples().into_iter().map(of).collect()
    }
}
