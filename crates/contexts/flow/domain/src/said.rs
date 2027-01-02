// SPDX-License-Identifier: Apache-2.0
//! What a line (of the log) says to a card's run, besides whether it is news, and to its marks. Every kind of the log is named here, so that a kind added to it stops the build until the run and the marks say what that kind does.

use wire::Open;
use wire::board::{
    ActorId, AskId, CardMoved, CommentId, Grounds, HandoverGiven, LinkId, LinkKind, Role, TagId,
};
use wire::landing::Commit;
use wire::log::Event;

use crate::situation::short_of_the_gate;
use crate::turn::TurnEvent;

/// What a line (of the log) says to a card's run, or to its marks alone.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Said<'a> {
    /// A turn's event, which moves the turn as the turn's table says.
    Turn(TurnEvent<'a>),
    /// The card was created, naming its reporter and its owner.
    Created {
        /// Who asked for the card.
        reporter: &'a ActorId,
        /// Who owns it: its reporter, where the line names no owner.
        owner: &'a ActorId,
    },
    /// The card was given to this owner.
    Owned(&'a ActorId),
    /// A person accepted the card: the platform's `accepted` follows.
    Accepted,
    /// A person declined the card by `decline`: the platform's `declined` follows, and the card owes its reporter the telling.
    Declined,
    /// A link of the kind `duplicate` was added: the platform's `duplicate` follows, while such a link stands on the card.
    Duplicate,
    /// The card moved, so that nothing before it is left to follow, but a last merge through a move on, from an open role into awaiting sign-off or landing; a move may say a no, as `declines` reads it.
    Moved(&'a CardMoved),
    /// The card closed, so that nothing before it is left to follow.
    Closed,
    /// The card was opened again, so that nothing before it is left to follow, and it owes a turn for the reopen.
    Reopened,
    /// The program handed the card on.
    HandedOn,
    /// The engine found open the pull that this link ties to the card: the platform's `pull_opened` follows.
    PullOpened(&'a LinkId),
    /// The engine found merged the pull that this link ties to the card, by this commit: the platform's `last_merged` follows where no other pull of the card is open.
    PullMerged(&'a LinkId, &'a Commit),
    /// The engine found closed without merging the pull that this link ties to the card.
    PullClosed(&'a LinkId),
    /// This link was taken away, and with it any pull that it tied to the card.
    Unlinked(&'a LinkId),
    /// A person took the card: the marks alone keep it, since the board says who holds the card.
    Taken,
    /// The card was handed back to the program: the marks alone keep it, as they keep its taking.
    HandedBack,
    /// This tag was put on the card in effect, where it may stand so already, as a second person's pause puts it: a hold that it brings, now or by a later policy, is named by the first such line since the tag was last off the card. The marks keep that line too; the board says which tags are in effect.
    Tagged(&'a TagId),
    /// This tag was taken off the card: the marks keep it too, as they keep its adding.
    Untagged(&'a TagId),
    /// This ask was put on the card: the marks alone keep it, since the board says which asks are open.
    Asked(&'a AskId),
    /// This ask of the card was answered or withdrawn, or, where it holds a comment, the comment's words were passed on: the marks alone keep it, as they keep its putting. One that the act which it asks for settled, as a yes or a sign-off, has no such line: a yes is counted as the end of the ask for it, and a sign-off is said by no line that is read.
    AskSettled(AskId),
    /// A build of the card asked an investigation a question: the marks alone keep it, since the board says which consult stands.
    Consulted,
    /// A consult went unanswered: the card owes a build, which goes on without an answer.
    Unanswered,
    /// A hand-over answered a consult: the card owes a build, which goes on with the answer.
    Answered(&'a HandoverGiven),
    /// Nothing of the run, nor of the marks.
    Nothing,
}

impl<'a> Said<'a> {
    /// Returns what `event` says to the run, or to the marks alone.
    pub(crate) fn of(event: &'a Event) -> Self {
        match event {
            Event::TurnStarted(started) => Self::Turn(TurnEvent::Started(started)),
            Event::AttemptLost(lost) => Self::Turn(TurnEvent::Lost(lost)),
            Event::TurnStopping(stopping) => Self::Turn(TurnEvent::Stopping(stopping)),
            Event::TurnEnded(ended) => Self::Turn(TurnEvent::Ended(ended)),
            Event::AttemptClaimed(claimed) => Self::Turn(TurnEvent::Claimed(claimed)),
            Event::AttemptStarted(heard) => Self::Turn(TurnEvent::Heard(heard)),
            Event::CardAccepted(_) => Self::Accepted,
            Event::CardDeclined(_) => Self::Declined,
            Event::LinkAdded(added) if added.kind == LinkKind::duplicate() => Self::Duplicate,
            Event::CardCreated(created) => Self::Created {
                reporter: &created.reporter,
                owner: created.owner.as_ref().unwrap_or(&created.reporter),
            },
            Event::CardOwnerSet(set) => Self::Owned(&set.owner),
            Event::CardMoved(moved) => Self::Moved(moved),
            Event::CardClosed(_) => Self::Closed,
            Event::CardReopened(_) => Self::Reopened,
            Event::CardHandedOn(_) => Self::HandedOn,
            Event::PullOpened(opened) => Self::PullOpened(&opened.link),
            Event::PullMerged(merged) => Self::PullMerged(&merged.link, &merged.commit),
            Event::PullClosed(closed) => Self::PullClosed(&closed.link),
            Event::LinkRemoved(removed) => Self::Unlinked(&removed.link),
            Event::CardTaken(_) => Self::Taken,
            Event::CardHandedBack(_) => Self::HandedBack,
            Event::TagAdded(added) if !added.plain => Self::Tagged(&added.tag),
            Event::TagRemoved(removed) => Self::Untagged(&removed.tag),
            Event::AskPut(put) => Self::Asked(&put.ask),
            Event::AskAnswered(answered) => Self::AskSettled(answered.ask),
            Event::AskWithdrawn(withdrawn) => Self::AskSettled(withdrawn.ask),
            Event::ConsultAsked(_) => Self::Consulted,
            Event::ConsultUnanswered(_) => Self::Unanswered,
            Event::HandoverGiven(given) => Self::Answered(given),
            Event::CommentAdded(added) => added
                .passes
                .map_or(Self::Nothing, |held| Self::AskSettled(holding(held))),
            Event::CardEdited(_)
            | Event::CardSplit(_)
            | Event::CardAssigned(_)
            | Event::CommentEdited(_)
            | Event::CommentWithdrawn(_)
            | Event::NoteAdded(_)
            | Event::TagAdded(_)
            | Event::LinkAdded(_)
            | Event::FileAttached(_)
            | Event::AskShown(_)
            | Event::CheckSet(_)
            | Event::CheckWaived(_)
            | Event::ProofGiven(_)
            | Event::EffectFailed(_)
            | Event::GrantGiven(_)
            | Event::GrantRevoked(_)
            | Event::OrgCreated(_)
            | Event::PolicyChanged(_)
            | Event::IdentityBound(_)
            | Event::IdentityUnbound(_)
            | Event::TokenEnded(_)
            | Event::InstallationBound(_)
            | Event::OrgPaused(_)
            | Event::OrgResumed(_) => Self::Nothing,
        }
    }
}

/// Returns the ask by which the comment `id` is held, where it is: one of the comment's own id. Flow restates this from the board's law 87.
pub(crate) const fn holding(id: CommentId) -> AskId {
    AskId::from_uuid(id.as_uuid())
}

/// Returns whether `role` is one that closes its card: done or dropped, as the board closes one. Flow restates this from the board's page, to read of a move whether it closed its card or opened it again; whether the card is closed now, its situation says.
pub(crate) const fn closes(role: &Open<Role>) -> bool {
    match role {
        Open::Known(Role::Done | Role::Dropped) => true,
        Open::Known(
            Role::Intake
            | Role::WaitingForYes
            | Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing,
        )
        | Open::Unknown(_) => false,
    }
}

/// Returns whether `moved`, by `actor`, says a no, as the table of yes and no of `docs/spec/board.md` reads a move: an engineer's move into dropped of a card that they neither reported nor own, out of a role short of the gate, by the mover's own right. The move into dropped of the card's `reporter` or of its `owner` withdraws the card, and so does a turn's that cites them, which only an old log holds; and the platform's moves follow a no and say none. A card whose reporter and owner the run does not know says none. Flow restates this reading from the board's table.
pub(crate) fn declines(
    moved: &CardMoved,
    actor: &ActorId,
    reporter: Option<&ActorId>,
    owner: Option<&ActorId>,
) -> bool {
    let short = short_of_the_gate(&moved.from);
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
    let another = |who: Option<&ActorId>| who.is_some_and(|who| who != actor);
    short && dropped && own && another(reporter) && another(owner)
}
