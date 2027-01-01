// SPDX-License-Identifier: Apache-2.0
//! A card's decision: the yes that `accept` gives and the no that `decline` gives, each by an engineer alone; and the tag that says that no one accepts the card.

use std::num::NonZeroU32;

use wire::Code;
use wire::access::Caller;
use wire::board::{Accept, CardAccepted, CardDeclined, Decline, Role};
use wire::log::Event;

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
    yes_or_no(card, caller, given, Role::WaitingToStart, "accept a card")?;
    match card.decision {
        Decision::Accepted { brief_revision: _ } => {
            return Err(refuse(Code::Duplicate, "The card is accepted already."));
        }
        Decision::Awaited | Decision::Declined => {}
    }
    let brief_revision = brief(card, command.brief_revision)?;
    Ok(vec![Event::CardAccepted(CardAccepted {
        brief_revision,
        cites: None,
    })])
}

/// Decides a decline.
pub(super) fn decline(
    card: &Card,
    command: &Decline,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    yes_or_no(card, caller, given, Role::Dropped, "decline a card")?;
    if card.decision == Decision::Declined {
        return Err(refuse(Code::Duplicate, "The card is declined already."));
    }
    words(&command.reason, "reason")?;
    let brief_revision = brief(card, command.brief_revision)?;
    Ok(vec![Event::CardDeclined(CardDeclined {
        brief_revision,
        cites: None,
        reason: command.reason.clone(),
    })])
}

/// Judges who may say yes or no to the card, which is an engineer by an act of their own, and never an agent; and only while the card waits for a yes.
fn yes_or_no(
    card: &Card,
    caller: &Caller,
    given: &Given,
    to: Role,
    act: &str,
) -> Result<(), Refused> {
    may(Who::of(caller), &[Who::Engineer], act)?;
    let Some(from) = card.known_role().filter(|from| awaits_yes(*from)) else {
        return Err(refuse(
            Code::NoSuchMove,
            "Only a card in intake or waiting for a yes is accepted or declined.",
        ));
    };
    judge_yes(card, from, to, given)
}

/// Judges a yes, by a move and `accept` alike: a card that leaves a role that waits for a yes for waiting to start is accepted, and a tag of the card that says that no one accepts it refuses that, until a person takes the card over. A no, and every other move, passes.
///
/// # Errors
///
/// Returns `not_yours` where the card would be accepted, and a tag of it says that no one accepts it.
pub(super) fn judge_yes(card: &Card, from: Role, to: Role, given: &Given) -> Result<(), Refused> {
    if !awaits_yes(from) || to != Role::WaitingToStart {
        return Ok(());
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
