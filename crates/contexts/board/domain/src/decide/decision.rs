// SPDX-License-Identifier: Apache-2.0
//! A card's decision: the yes that `accept` gives, by an engineer or by a turn that cites an engineer's words, and the no that `decline` gives, by an engineer alone; and the tag that says that no one accepts the card.

use std::num::NonZeroU32;

use wire::Code;
use wire::access::Caller;
use wire::board::{Accept, CardAccepted, CardDeclined, CommentId, Decline, Role};
use wire::log::Event;

use super::citing::{cite, on_card};
use super::who::{Refused, Who, may, refuse, words};
use crate::card::{Card, Decision};
use crate::given::{Acceptance, Given};
use crate::moves::awaits_yes;
use crate::tags::in_effect;

/// Decides an acceptance.
pub(super) fn accept(
    card: &Card,
    command: &Accept,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let cites = yes_or_no(
        card,
        caller,
        given,
        Role::WaitingToStart,
        command.cites,
        "accept a card",
    )?;
    match card.decision {
        Decision::Accepted { brief_revision: _ } => {
            return Err(refuse(Code::Duplicate, "The card is accepted already."));
        }
        Decision::Awaited | Decision::Declined => {}
    }
    let brief_revision = brief(card, command.brief_revision)?;
    Ok(vec![Event::CardAccepted(CardAccepted {
        brief_revision,
        cites,
    })])
}

/// Decides a decline.
pub(super) fn decline(
    card: &Card,
    command: &Decline,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let cites = yes_or_no(
        card,
        caller,
        given,
        Role::Dropped,
        command.cites,
        "decline a card",
    )?;
    if card.decision == Decision::Declined {
        return Err(refuse(Code::Duplicate, "The card is declined already."));
    }
    words(&command.reason, "reason")?;
    let brief_revision = brief(card, command.brief_revision)?;
    Ok(vec![Event::CardDeclined(CardDeclined {
        brief_revision,
        cites,
        reason: command.reason.clone(),
    })])
}

/// Judges who may say yes or no to the card: an engineer; a turn only says yes, citing an engineer's words, judged as a turn's move that cites them is; never a laptop's session; and only while the card waits for a yes. Returns the citation that the event records: a turn's; none where a person speaks for themself, though a comment that they cite must be on the card.
fn yes_or_no(
    card: &Card,
    caller: &Caller,
    given: &Given,
    to: Role,
    cites: Option<CommentId>,
    act: &str,
) -> Result<Option<CommentId>, Refused> {
    let who = Who::of(caller);
    let (recorded, yes) = match who {
        Who::Build | Who::Investigation => {
            if to != Role::WaitingToStart {
                return Err(refuse(
                    Code::PersonOnly,
                    "Only an engineer declines a card, never a turn, citing or not: a turn's move into dropped that cites the words of the card's reporter or its owner withdraws the card for them.",
                ));
            }
            let Some(comment) = cites else {
                return Err(refuse(
                    Code::PersonOnly,
                    &format!(
                        "Only a person may {act}, or a turn that cites an engineer's words, unless an engineer declined the card: then a person alone accepts it."
                    ),
                ));
            };
            cite(card, comment, to, given)?;
            (Some(comment), Yes::TurnsAccept)
        }
        Who::Laptop | Who::ReportersLaptop => {
            return Err(refuse(
                Code::PersonOnly,
                &format!("A laptop's session may not {act}, citing or not: its person does."),
            ));
        }
        Who::Engineer | Who::Reporter | Who::Extension | Who::Automation | Who::Platform => {
            may(who, &[Who::Engineer], act)?;
            on_card(card, cites)?;
            (None, Yes::Persons)
        }
    };
    let from = card.known_role();
    if !from.is_some_and(awaits_yes) {
        return Err(refuse(
            Code::NoSuchMove,
            "Only a card in intake or waiting for a yes is accepted or declined.",
        ));
    }
    if let Some(from) = from {
        judge_yes(card, from, to, yes, given)?;
    }
    Ok(recorded)
}

/// Who says a yes, and by what, as [`judge_yes`] reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Yes {
    /// A person, by their own right.
    Persons,
    /// A turn, by `accept` on an engineer's cited words.
    TurnsAccept,
    /// A turn, by a move into waiting to start on an engineer's cited words.
    TurnsMove,
}

/// Judges a yes, by every caller and by a move and `accept` alike: a card that leaves a role that waits for a yes for waiting to start is accepted. A turn's cited words never overturn a no, so on a card that an engineer declined only a person says yes; and a tag of the card that says that no one accepts it refuses every yes, until a person takes the card over. A no, and every other move, passes.
///
/// # Errors
///
/// Returns, where the card would be accepted: on a card that carries a no, a turn's yes as a turn's that cites nothing is refused, `person_only` by `accept` and `person_acceptance` by a move; and `not_yours` where a tag of the card says that no one accepts it.
pub(super) fn judge_yes(
    card: &Card,
    from: Role,
    to: Role,
    yes: Yes,
    given: &Given,
) -> Result<(), Refused> {
    if !awaits_yes(from) || to != Role::WaitingToStart {
        return Ok(());
    }
    let after_a_no = match yes {
        Yes::Persons => None,
        Yes::TurnsAccept => Some(Code::PersonOnly),
        Yes::TurnsMove => Some(Code::PersonAcceptance),
    }
    .filter(|_| card.decision == Decision::Declined);
    if let Some(code) = after_a_no {
        return Err(refuse(
            code,
            "An engineer declined the card, and a turn's citation never overturns a no: only a person accepts it now.",
        ));
    }
    let nobody = in_effect(card.tags.values(), &given.tags)
        .any(|(_, declared)| declared.acceptance == Some(Acceptance::Nobody));
    if nobody && !card.held_by_a_person() {
        return Err(refuse(
            Code::NotYours,
            "A tag of the card says that no one accepts it until a person takes it over.",
        ));
    }
    Ok(())
}

/// Returns the brief's revision that an acceptance or a decline records: the one named, where the card's brief is at it; none where the card has no brief.
fn brief(card: &Card, named: NonZeroU32) -> Result<Option<NonZeroU32>, Refused> {
    match card.brief {
        None => Ok(None),
        Some(brief) if brief.revision == named => Ok(Some(named)),
        Some(brief) => Err(refuse(
            Code::NoBrief,
            &format!(
                "The card has no brief at revision {named}: its brief is at revision {}. Read it, and answer that one.",
                brief.revision
            ),
        )),
    }
}
