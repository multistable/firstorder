// SPDX-License-Identifier: Apache-2.0
//! What a line (of the log) says to a card's run, besides whether it is news. Every kind of the log is named here, so that a kind added to it stops the build until the run says what that kind does.

use wire::Open;
use wire::board::{ActorId, CardMoved, Grounds, LinkId, LinkKind, Role};
use wire::log::Event;

use crate::turn::TurnEvent;

/// What a line (of the log) says to a card's run.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Said<'a> {
    /// A turn's event, which moves the turn as the turn's table says.
    Turn(TurnEvent<'a>),
    /// The card was created, naming its reporter.
    Created(&'a ActorId),
    /// A person accepted the card: the platform's `accepted` follows.
    Accepted,
    /// A person declined the card by `decline`: the platform's `declined` follows, and the card owes its reporter the telling.
    Declined,
    /// A link of the kind `duplicate` was added: the platform's `duplicate` follows, until the link is removed.
    Duplicate(&'a LinkId),
    /// A link was removed: a move that its line (of the log) called for follows no more.
    Unlinked(&'a LinkId),
    /// The card moved, so that nothing before it is left to follow; a move may say a no, as `declines` reads it.
    Moved(&'a CardMoved),
    /// The card closed, so that nothing before it is left to follow.
    Closed,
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
            Event::LinkAdded(added) if added.kind == LinkKind::duplicate() => {
                Self::Duplicate(&added.link)
            }
            Event::LinkRemoved(removed) => Self::Unlinked(&removed.link),
            Event::CardCreated(created) => Self::Created(&created.reporter),
            Event::CardMoved(moved) => Self::Moved(moved),
            Event::CardClosed(_) => Self::Closed,
            Event::CardReopened(_) => Self::Reopened,
            Event::CardHandedOn(_) => Self::HandedOn,
            Event::CardEdited(_)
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

/// Returns whether `moved`, by `actor`, says a no, as board's table of yes and no reads a move: one into dropped, out of a role short of the gate, on its mover's own grounds, by another than the card's `reporter`. The reporter's own move withdraws the card, as does a turn's on their cited words, and the platform's moves follow a no and say none. A card whose reporter the run does not know says none.
pub(crate) fn declines(moved: &CardMoved, actor: &ActorId, reporter: Option<&ActorId>) -> bool {
    let short = match &moved.from {
        Open::Known(Role::Intake | Role::WaitingForYes) => true,
        Open::Known(
            Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing
            | Role::Done
            | Role::Dropped,
        )
        | Open::Unknown(_) => false,
    };
    let dropped = match &moved.to {
        Open::Known(Role::Dropped) => true,
        Open::Known(
            Role::Intake
            | Role::WaitingForYes
            | Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing
            | Role::Done,
        )
        | Open::Unknown(_) => false,
    };
    let own = match &moved.grounds {
        Grounds::Own => true,
        Grounds::Cited(_) | Grounds::Platform(_) => false,
    };
    short && dropped && own && reporter.is_some_and(|reporter| reporter != actor)
}
