// SPDX-License-Identifier: Apache-2.0
//! A consult: a question that a build's turn puts to an investigation of its own card, one at a time, and the hand-over by which an investigation's turn answers it. That an investigation begins on it, that it went unanswered, and that a build goes on after it are flow's to say.

use wire::access::Caller;
use wire::board::{Addressee, CommentAdded, Consult, ConsultAsked, Handover, HandoverGiven};
use wire::log::Event;
use wire::{CONSULT_STANDS, Code, NO_CONSULT_STANDS, Open};

use super::held::{self, Keeping, SentAs};
use super::who::{Refused, Who, may, refuse, words};
use crate::card::Card;
use crate::given::Given;

/// Decides a consult, by a build's turn, on a card that is open and on which none stands. That one stands is asked before whether the card has the consult's id, so that whatever the turn asks while one does, it is told that it waits for its own end, and never that another id would do.
pub(super) fn consult(
    card: &Card,
    command: &Consult,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    may(
        Who::of(caller),
        &[Who::Build],
        "put a question to an investigation",
    )?;
    if let Some(standing) = card.standing_consult() {
        return Err(refuse(
            Code::Duplicate,
            &format!(
                "The consult `{standing}` stands on the card, and a card has one at a time: an investigation begins on it once this turn has ended."
            ),
        )
        .with_reason(CONSULT_STANDS));
    }
    if card.consults.contains_key(&command.consult) {
        return Err(refuse(
            Code::Duplicate,
            "The card has a consult of this id already.",
        ));
    }
    if card.closed.is_some() {
        return Err(refuse(
            Code::NoSuchMove,
            "The card is closed, and no investigation begins on a closed card.",
        ));
    }
    words(&command.question, "question")?;
    Ok(vec![Event::ConsultAsked(ConsultAsked {
        consult: command.consult,
        question: command.question.clone(),
    })])
}

/// Decides a hand-over, by an investigation's turn, which answers the consult that stands on its card: it writes the answer, as a comment for everyone on the card, [kept](Keeping) as any comment of that turn's is, and that the comment answers the consult. That none stands is asked before the comment's id and its words, so that whatever the turn sends while none does, it is told that there is nothing to answer.
pub(super) fn handover(
    card: &Card,
    command: &Handover,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), &[Who::Investigation], "answer a consult")?;
    let Some(consult) = card.standing_consult() else {
        return Err(refuse(
            Code::AlreadySettled,
            "No consult stands on the card, and a hand-over answers nothing else: none was asked, or the last is settled already.",
        )
        .with_reason(NO_CONSULT_STANDS));
    };
    super::words::new(card, command.comment)?;
    words(&command.text, "answer")?;
    let added = CommentAdded {
        comment: command.comment,
        reply_to: None,
        to: Open::Known(Addressee::Everyone),
        private: false,
        held_for: None,
        passes: None,
        body: command.text.clone(),
    };
    let mut written = match Keeping::of(Some(card), caller, given) {
        Keeping::AsSent => vec![Event::CommentAdded(added)],
        Keeping::Held => held::comment(card, added, SentAs::AnAnswer, given)?,
    };
    written.push(Event::HandoverGiven(HandoverGiven {
        consult,
        comment: command.comment,
    }));
    Ok(written)
}
