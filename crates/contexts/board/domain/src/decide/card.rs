// SPDX-License-Identifier: Apache-2.0
//! The commands that change the card itself: edit, close, reopen, take, hand back, assign and set owner.

use wire::access::Caller;
use wire::board::{
    Assign, Assignment, CardAssigned, CardClosed, CardEdited, CardHandedBack, CardOwnerSet,
    CardReopened, CardTaken, Close, Closing, Edit, Holder, Reopen, SetOwner,
};
use wire::log::Event;
use wire::{Code, Open};

use super::who::{Refused, Who, actor, lets_go_on, may, refuse, words};
use crate::card::Card;
use crate::given::Given;
use crate::moves::awaits_yes;

/// Who may change a card itself: an engineer, or their laptop.
const ENGINEERS: &[Who] = &[Who::Engineer, Who::Laptop];

/// Decides an edit: it writes only what changes.
pub(super) fn edit(card: &Card, command: &Edit, caller: &Caller) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), ENGINEERS, "edit a card")?;
    if let Some(title) = &command.title {
        words(title, "title")?;
    }
    let edited = CardEdited {
        title: command.title.clone().filter(|title| *title != card.title),
        body: command.body.clone().filter(|body| *body != card.body),
        r#type: command
            .r#type
            .clone()
            .filter(|card_type| card.card_type.as_ref() != Some(card_type)),
        priority: command
            .priority
            .filter(|priority| *priority != card.priority),
    };
    let nothing = edited.title.is_none()
        && edited.body.is_none()
        && edited.r#type.is_none()
        && edited.priority.is_none();
    if nothing {
        return Err(refuse(
            Code::Duplicate,
            "The card says this already: the edit changes nothing.",
        ));
    }
    Ok(vec![Event::CardEdited(edited)])
}

/// Decides a close, which puts the card in the role that its `how` names, and decides nothing. A card in a role that waits for a yes is not closed as not planned, whatever was decided, since that would be a second way to say no: its no is an engineer's decline or drag, or its reporter's or its owner's withdrawal.
pub(super) fn close(card: &Card, command: &Close, caller: &Caller) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), ENGINEERS, "close a card")?;
    if card.closed.is_some() {
        return Err(refuse(Code::Duplicate, "The card is closed already."));
    }
    if let Some(said) = &command.words {
        words(said, "closing's words")?;
    }
    if command.how == Closing::Duplicate {
        duplicate_link(card)?;
    }
    if command.how == Closing::NotPlanned && card.known_role().is_some_and(awaits_yes) {
        return Err(refuse(
            Code::BeforeAcceptance,
            "A card in a role that waits for a yes is not closed as not planned: its no is an engineer's `decline`, with a reason, or their move into dropped, and its reporter or its owner withdraws it by a move into dropped.",
        ));
    }
    Ok(vec![Event::CardClosed(CardClosed {
        how: Open::Known(command.how),
        words: command.words.clone(),
    })])
}

/// Holds a duplicate, by a close or by the platform's move, to the card's link of the kind `duplicate`, which names the card that stays.
///
/// # Errors
///
/// Returns `no_link` where the card has no such link.
pub(super) fn duplicate_link(card: &Card) -> Result<(), Refused> {
    let linked = card
        .links
        .values()
        .any(|link| link.kind == wire::board::LinkKind::duplicate());
    if linked {
        Ok(())
    } else {
        Err(refuse(
            Code::NoLink,
            "The card has no link of the kind `duplicate`: link the card that it duplicates first.",
        ))
    }
}

/// Decides a reopen: a card that was done goes back to working, and one that was dropped to intake. An engineer reopens every closed card, and an agent on their laptop what that engineer closed, as [`lets_go_on`] says.
pub(super) fn reopen(
    card: &Card,
    command: &Reopen,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), ENGINEERS, "reopen a card")?;
    let Some(closed) = &card.closed else {
        return Err(refuse(
            Code::NoSuchMove,
            "The card is open: only a closed card is reopened.",
        ));
    };
    words(&command.reason, "reason")?;
    lets_go_on([&closed.stop], caller, "close")?;
    Ok(vec![Event::CardReopened(CardReopened {
        reason: command.reason.clone(),
    })])
}

/// Decides a take: a person holds the card, and the program stops acting on it.
pub(super) fn take(card: &Card, caller: &Caller) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), ENGINEERS, "take a card")?;
    match &card.holder {
        Open::Known(Holder::Person { actor: holder }) if *holder == actor(caller) => {
            Err(refuse(Code::Duplicate, "You hold the card already."))
        }
        Open::Known(Holder::Person { actor: _ }) => Err(refuse(
            Code::NotYours,
            "Another person holds the card: they hand it back first.",
        )),
        Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => {
            Ok(vec![Event::CardTaken(CardTaken {
                from: card.holder.clone(),
            })])
        }
    }
}

/// Decides a hand back: the program holds the card again. An engineer hands back every card that a person holds, and an agent on their laptop what that engineer holds, as [`lets_go_on`] says.
pub(super) fn hand_back(card: &Card, caller: &Caller) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), ENGINEERS, "hand a card back")?;
    let Some(take) = &card.taken else {
        return Err(refuse(
            Code::Duplicate,
            "No person holds the card, so there is nothing to hand back.",
        ));
    };
    lets_go_on([take], caller, "take")?;
    Ok(vec![Event::CardHandedBack(CardHandedBack {})])
}

/// Decides an assignment by a person.
pub(super) fn assign(
    card: &Card,
    command: &Assign,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), ENGINEERS, "assign a card")?;
    if !given
        .engineers
        .iter()
        .any(|engineer| engineer.actor == command.engineer)
    {
        return Err(refuse(
            Code::NotAnEngineer,
            "The actor is not one of the round robin's engineers, and only an engineer answers for a card's work.",
        ));
    }
    if card.engineer == Some(command.engineer) {
        return Err(refuse(
            Code::Duplicate,
            "The card's engineer is this one already.",
        ));
    }
    Ok(vec![Event::CardAssigned(CardAssigned {
        engineer: command.engineer,
        how: Open::Known(Assignment::Person),
    })])
}

/// Decides a card's change of owner, which an engineer makes: the card's owner makes it only where they are one.
pub(super) fn set_owner(
    card: &Card,
    command: &SetOwner,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), ENGINEERS, "set a card's owner")?;
    if !given.may_own.contains(&command.owner) {
        return Err(refuse(
            Code::NotAnOwner,
            &format!(
                "The actor may not own a card on the board `{}`.",
                given.board.id
            ),
        ));
    }
    if card.owner == command.owner {
        return Err(refuse(
            Code::Duplicate,
            "The card's owner is this one already.",
        ));
    }
    Ok(vec![Event::CardOwnerSet(CardOwnerSet {
        owner: command.owner,
    })])
}
