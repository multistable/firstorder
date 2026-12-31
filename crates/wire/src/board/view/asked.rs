// SPDX-License-Identifier: Apache-2.0
//! The list of what waits for a person: each thing that waits, an ask, or one that this program does not read, with the card that it stands on, and its page, with what is so of the whole list beside it.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::board::{
    Addressee, AskId, AskKind, AskOption, BoardId, CardId, CardKey, CardType, OptionKey, Prefix,
    Seq,
};
use crate::open::another_field;
use crate::sample::Sample;
use crate::{Grows, Open, Page, Time};

/// What waits for a person, from a set that may grow, written as one field named for the case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(transform = crate::open::open_keyed)]
pub enum Waiting {
    /// An ask that is not settled, on an open card.
    Ask(ListedAsk),
    /// An ask that is not settled, on an open card, whose line this program does not read: it says where the ask stands, and nothing of what it asks.
    Unreadable(UnreadableAsk),
}

/// What waits, that this program cannot read, is a case that it does not know where it is one field whose name is none of those that it knows.
impl Grows for Waiting {
    fn another(value: &Value) -> bool {
        ["ask", "unreadable"]
            .iter()
            .all(|known| another_field(value, known))
    }
}

/// An ask as a list tells it: what a person reads to decide, as the line that put it says it now, and the card that it stands on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListedAsk {
    /// The number of the line that put it, by which asks of one instant are ordered, and after which a page begins.
    pub line: Seq,
    /// Its id.
    pub ask: AskId,
    /// Whom it is for, said of a private ask too.
    pub to: Open<Addressee>,
    /// What sort of question it is. Absent where its words are left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Open<AskKind>>,
    /// When it was put.
    pub asked: Time,
    /// Whether it is private: its words are shown to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
    pub private: bool,
    /// The question, in words. Absent where it is private, and the reader neither asked it, nor is whom it is for, nor holds `private.read` on the card's board; and where it is private and this program does not read some line of its card, when nobody is shown its words, whom it is for among them. Its kind is then absent too, its options are none, and it recommends none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// Whether its question, or the key or the text of an option of it, holds hidden text. Absent where none does, and where its words are left out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub put_hides: bool,
    /// The answers that it offers. Empty where words answer it, and where its words are left out.
    pub options: Vec<AskOption>,
    /// The option that the asker recommends. Absent where it recommends none, and where its words are left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommend: Option<OptionKey>,
    /// The card that it stands on.
    pub card: AskedCard,
}

/// An ask that waits and that this program does not read, as a list tells it: where it stands in the list, why nothing is said of what it asks, and the card that it stands on, by which a person finds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UnreadableAsk {
    /// The number of the line that put it, by which asks of one instant are ordered, and after which a page begins.
    pub line: Seq,
    /// Why its line does not read.
    pub why: Open<UnreadableWhy>,
    /// The card that it stands on.
    pub card: AskedCard,
}

/// Why the line that put an ask does not read, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum UnreadableWhy {
    /// A newer program wrote it: that program, or a later one, reads it.
    Newer,
    /// Its text is spoilt, so that no program reads an ask from it.
    Spoilt,
}

impl Grows for UnreadableWhy {}

/// The card that an ask stands on, as a list of asks tells it: what a person finds it by, and the revision that an answer sent from the list may expect.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskedCard {
    /// Its id.
    pub id: CardId,
    /// Its key: its board's prefix, `-`, and its number.
    pub key: CardKey,
    /// Its title.
    pub title: String,
    /// Whether its title holds hidden text. Absent where it holds none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub title_hides: bool,
    /// Its board.
    pub board: BoardId,
    /// Its type. Absent until someone gives it one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CardType>,
    /// How many lines of the log are about it.
    pub revision: NonZeroU32,
}

/// A page of what waits for a person, the one put first first, and beside it what is so of the whole list, whichever page is read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AsksPage {
    /// The page.
    #[serde(flatten)]
    pub page: Page<Open<Waiting>>,
    /// Every board that holds one of the list, by its id, in the order of the ids.
    pub boards: Vec<BoardId>,
    /// The number of the log's last line as the list was read: a page of the feed that begins after it holds what came since. Absent where the caller reads no card, for whom nothing was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<Seq>,
}

impl Sample for ListedAsk {
    /// Returns an ask listed with each field that it may leave out, one in words with none of them but its kind, and a private one whose words are left out, and its kind with them.
    fn samples() -> Vec<Self> {
        Seq::new(12).map_or_default(|line| {
            let card = AskedCard::sample();
            let whole = Self {
                line,
                ask: AskId::numbered(21),
                to: Addressee::Reporter.into(),
                kind: Some(AskKind::Question.into()),
                asked: Time::sample(),
                private: false,
                question: Some("Which file holds the export?\u{e0041}".to_owned()),
                put_hides: true,
                options: vec![AskOption {
                    key: OptionKey::named("one"),
                    text: "One file for all of it.".to_owned(),
                }],
                recommend: Some(OptionKey::named("one")),
                card: card.clone(),
            };
            let bare = Self {
                question: Some("What is the export for?".to_owned()),
                put_hides: false,
                options: Vec::new(),
                recommend: None,
                card: AskedCard {
                    title: "Name the export's file".to_owned(),
                    title_hides: false,
                    r#type: None,
                    ..card
                },
                ..whole.clone()
            };
            let withheld = Self {
                private: true,
                kind: None,
                question: None,
                ..bare.clone()
            };
            vec![whole, bare, withheld]
        })
    }
}

impl Sample for AskedCard {
    /// Returns a card with a type and a title that holds hidden text.
    fn samples() -> Vec<Self> {
        vec![Self {
            id: CardId::numbered(1),
            key: CardKey::of(&Prefix::named("FO"), NonZeroU32::MIN),
            title: "Export the log\u{e0041}".to_owned(),
            title_hides: true,
            board: BoardId::named("factory"),
            r#type: Some(CardType::named("feature")),
            revision: NonZeroU32::MIN.saturating_add(6),
        }]
    }
}

impl Sample for UnreadableAsk {
    /// Returns an ask that does not read for each reason.
    fn samples() -> Vec<Self> {
        let of = |line| {
            [UnreadableWhy::Newer, UnreadableWhy::Spoilt].map(|why| Self {
                line,
                why: why.into(),
                card: AskedCard::sample(),
            })
        };
        Seq::new(13).map_or_default(|line| of(line).into())
    }
}

impl Sample for Waiting {
    /// Returns each sample ask, and each that does not read, as what waits.
    fn samples() -> Vec<Self> {
        let asks = ListedAsk::samples().into_iter().map(Self::Ask);
        let unreadable = UnreadableAsk::samples().into_iter().map(Self::Unreadable);
        asks.chain(unreadable).collect()
    }
}

impl Sample for AsksPage {
    /// Returns each page of the sample asks, beside the board that holds them and the log's last line; and one of a caller who reads no card, for whom nothing was read.
    fn samples() -> Vec<Self> {
        let of = |page| Self {
            page,
            boards: vec![BoardId::named("factory")],
            place: Seq::new(40),
        };
        let none = Self {
            page: Page::of(Vec::new(), Page::<()>::MOST, |_| {
                "No ask waits for you.".to_owned()
            }),
            boards: Vec::new(),
            place: None,
        };
        Page::samples().into_iter().map(of).chain([none]).collect()
    }
}
