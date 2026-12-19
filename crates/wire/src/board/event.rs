// SPDX-License-Identifier: Apache-2.0
//! The events: what an entry of the log says happened, each a kind with a payload of its own.
//!
//! In the code the kinds are one closed sum, so that every fold handles each. Outside, a kind is any text and its payload an object, so that an older reader keeps a line of a kind that it does not know: the schema lists each known kind with its sentence, and gives each kind's payload a definition named for the kind. That form is written from this one list, by [`open_tagged`](crate::open::open_tagged).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{
    AskAnswered, AskPut, AskShown, AskWithdrawn, CardAccepted, CardAssigned, CardClosed,
    CardDeclined, CardEdited, CardFiled, CardHandedBack, CardMoved, CardReopened, CardSplit,
    CardTaken, CheckSet, CheckWaived, CommentAdded, CommentEdited, CommentWithdrawn, FileAttached,
    LinkAdded, LinkRemoved, NoteAdded, TagAdded, TagRemoved,
};
use crate::sample::Sample;

/// What happened: an entry's kind, and its payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", content = "payload")]
pub enum Event {
    /// A card was filed.
    #[serde(rename = "card.filed")]
    CardFiled(CardFiled),
    /// A card's title, body, type or priority changed.
    #[serde(rename = "card.edited")]
    CardEdited(CardEdited),
    /// A card moved from one role to another.
    #[serde(rename = "card.moved")]
    CardMoved(CardMoved),
    /// A person accepted a card, and its work may begin.
    #[serde(rename = "card.accepted")]
    CardAccepted(CardAccepted),
    /// A person declined a card.
    #[serde(rename = "card.declined")]
    CardDeclined(CardDeclined),
    /// A card was closed.
    #[serde(rename = "card.closed")]
    CardClosed(CardClosed),
    /// A closed card was opened again.
    #[serde(rename = "card.reopened")]
    CardReopened(CardReopened),
    /// A card's work was split among new cards.
    #[serde(rename = "card.split")]
    CardSplit(CardSplit),
    /// A person took a card, and the program stopped acting on it.
    #[serde(rename = "card.taken")]
    CardTaken(CardTaken),
    /// A person handed a card back to the program.
    #[serde(rename = "card.handed_back")]
    CardHandedBack(CardHandedBack),
    /// A card was given an engineer.
    #[serde(rename = "card.assigned")]
    CardAssigned(CardAssigned),
    /// Words were added to a card.
    #[serde(rename = "comment.added")]
    CommentAdded(CommentAdded),
    /// A comment was written again.
    #[serde(rename = "comment.edited")]
    CommentEdited(CommentEdited),
    /// A comment was withdrawn.
    #[serde(rename = "comment.withdrawn")]
    CommentWithdrawn(CommentWithdrawn),
    /// An agent noted a step that it took, for people to see.
    #[serde(rename = "note.added")]
    NoteAdded(NoteAdded),
    /// A tag was added to a card.
    #[serde(rename = "tag.added")]
    TagAdded(TagAdded),
    /// A tag was taken away from a card.
    #[serde(rename = "tag.removed")]
    TagRemoved(TagRemoved),
    /// A card was tied to a thing outside it, or to another card.
    #[serde(rename = "link.added")]
    LinkAdded(LinkAdded),
    /// A link was taken away.
    #[serde(rename = "link.removed")]
    LinkRemoved(LinkRemoved),
    /// A file was attached to a card.
    #[serde(rename = "file.attached")]
    FileAttached(FileAttached),
    /// An ask was put to a person.
    #[serde(rename = "ask.put")]
    AskPut(AskPut),
    /// An ask reached its addressee.
    #[serde(rename = "ask.shown")]
    AskShown(AskShown),
    /// An ask was answered.
    #[serde(rename = "ask.answered")]
    AskAnswered(AskAnswered),
    /// An ask was withdrawn.
    #[serde(rename = "ask.withdrawn")]
    AskWithdrawn(AskWithdrawn),
    /// A check was set, or its state changed.
    #[serde(rename = "check.set")]
    CheckSet(CheckSet),
    /// A check was waived.
    #[serde(rename = "check.waived")]
    CheckWaived(CheckWaived),
}

impl Sample for Event {
    /// Returns the samples of each kind's payload, in the order of the kinds.
    fn samples() -> Vec<Self> {
        let mut all = Vec::new();
        all.extend(CardFiled::samples().into_iter().map(Self::CardFiled));
        all.extend(CardEdited::samples().into_iter().map(Self::CardEdited));
        all.extend(CardMoved::samples().into_iter().map(Self::CardMoved));
        all.extend(CardAccepted::samples().into_iter().map(Self::CardAccepted));
        all.extend(CardDeclined::samples().into_iter().map(Self::CardDeclined));
        all.extend(CardClosed::samples().into_iter().map(Self::CardClosed));
        all.extend(CardReopened::samples().into_iter().map(Self::CardReopened));
        all.extend(CardSplit::samples().into_iter().map(Self::CardSplit));
        all.extend(CardTaken::samples().into_iter().map(Self::CardTaken));
        all.extend(
            CardHandedBack::samples()
                .into_iter()
                .map(Self::CardHandedBack),
        );
        all.extend(CardAssigned::samples().into_iter().map(Self::CardAssigned));
        all.extend(CommentAdded::samples().into_iter().map(Self::CommentAdded));
        all.extend(
            CommentEdited::samples()
                .into_iter()
                .map(Self::CommentEdited),
        );
        all.extend(
            CommentWithdrawn::samples()
                .into_iter()
                .map(Self::CommentWithdrawn),
        );
        all.extend(NoteAdded::samples().into_iter().map(Self::NoteAdded));
        all.extend(TagAdded::samples().into_iter().map(Self::TagAdded));
        all.extend(TagRemoved::samples().into_iter().map(Self::TagRemoved));
        all.extend(LinkAdded::samples().into_iter().map(Self::LinkAdded));
        all.extend(LinkRemoved::samples().into_iter().map(Self::LinkRemoved));
        all.extend(FileAttached::samples().into_iter().map(Self::FileAttached));
        all.extend(AskPut::samples().into_iter().map(Self::AskPut));
        all.extend(AskShown::samples().into_iter().map(Self::AskShown));
        all.extend(AskAnswered::samples().into_iter().map(Self::AskAnswered));
        all.extend(AskWithdrawn::samples().into_iter().map(Self::AskWithdrawn));
        all.extend(CheckSet::samples().into_iter().map(Self::CheckSet));
        all.extend(CheckWaived::samples().into_iter().map(Self::CheckWaived));
        all
    }
}
