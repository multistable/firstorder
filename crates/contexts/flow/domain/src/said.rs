// SPDX-License-Identifier: Apache-2.0
//! What a line (of the log) says to a card's run, besides whether it is news. Every kind of the log is named here, so that a kind added to it stops the build until the run says what that kind does.

use wire::board::LinkKind;
use wire::log::Event;

use crate::turn::TurnEvent;

/// What a line (of the log) says to a card's run.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Said<'a> {
    /// A turn's event, which moves the turn as the turn's table says.
    Turn(TurnEvent<'a>),
    /// A person accepted the card: the platform's `accepted` follows.
    Accepted,
    /// A person declined the card: the platform's `declined` follows, and the card owes its reporter the telling.
    Declined,
    /// A link of the kind `duplicate` was added: the platform's `duplicate` follows.
    Duplicate,
    /// The card moved or closed, so that nothing before it is left to follow.
    Moved,
    /// The card was opened again, so that nothing before it is left to follow, and it owes a turn for the reopen.
    Reopened,
    /// The program handed the card on.
    HandedOn,
    /// Nothing of the run.
    Nothing,
}

impl<'a> Said<'a> {
    /// Returns what `event` says to the run.
    pub(crate) fn of(event: &'a Event) -> Self {
        match event {
            Event::TurnStarted(started) => Self::Turn(TurnEvent::Started(started)),
            Event::AttemptLost(lost) => Self::Turn(TurnEvent::Lost(lost)),
            Event::TurnStopping(stopping) => Self::Turn(TurnEvent::Stopping(stopping)),
            Event::TurnEnded(ended) => Self::Turn(TurnEvent::Ended(ended)),
            Event::CardAccepted(_) => Self::Accepted,
            Event::CardDeclined(_) => Self::Declined,
            Event::LinkAdded(added) if added.kind == LinkKind::duplicate() => Self::Duplicate,
            Event::CardMoved(_) | Event::CardClosed(_) => Self::Moved,
            Event::CardReopened(_) => Self::Reopened,
            Event::CardHandedOn(_) => Self::HandedOn,
            Event::CardCreated(_)
            | Event::CardEdited(_)
            | Event::CardSplit(_)
            | Event::CardTaken(_)
            | Event::CardHandedBack(_)
            | Event::CardAssigned(_)
            | Event::CommentAdded(_)
            | Event::CommentEdited(_)
            | Event::CommentWithdrawn(_)
            | Event::NoteAdded(_)
            | Event::TagAdded(_)
            | Event::TagRemoved(_)
            | Event::LinkAdded(_)
            | Event::LinkRemoved(_)
            | Event::FileAttached(_)
            | Event::AskPut(_)
            | Event::AskShown(_)
            | Event::AskAnswered(_)
            | Event::AskWithdrawn(_)
            | Event::CheckSet(_)
            | Event::CheckWaived(_) => Self::Nothing,
        }
    }
}
