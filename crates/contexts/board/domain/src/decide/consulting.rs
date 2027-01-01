// SPDX-License-Identifier: Apache-2.0
//! A consult: a question that a build's turn puts to an investigation of its own card, one at a time. That an investigation begins on it, and that it went unanswered, are flow's to say.

use wire::Code;
use wire::access::Caller;
use wire::board::{Consult, ConsultAsked};
use wire::log::Event;

use super::who::{Refused, Who, may, refuse, words};
use crate::card::Card;

/// Decides a consult, by a build's turn, on a card that is open and on which none stands.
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
    if card.consults.contains_key(&command.consult) {
        return Err(refuse(
            Code::Duplicate,
            "The card has a consult of this id already.",
        ));
    }
    if let Some(standing) = card.standing_consult() {
        return Err(refuse(
            Code::Duplicate,
            &format!(
                "The consult `{standing}` stands on the card, and a card has one at a time: an investigation begins on it once this turn has ended."
            ),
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
