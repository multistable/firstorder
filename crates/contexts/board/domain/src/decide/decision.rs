// SPDX-License-Identifier: Apache-2.0
//! A card's decision: the yes that `accept` gives and the no that `decline` gives, each by an engineer alone; the tag that says that no one accepts the card; and the one rule that holds every move to the yes that the card may lack, its acceptance or its sign-off.

use std::num::NonZeroU32;

use wire::access::Caller;
use wire::board::{
    Accept, CardAccepted, CardDeclined, CheckState, Decline, Role, SIGNOFF, Subject,
};
use wire::log::Event;
use wire::{Code, Open};

use super::who::{Refused, Who, may, refuse, words};
use crate::card::{Card, Decision};
use crate::given::{Acceptance, Given};
use crate::moves::{Gate, awaits_yes, said, settled};
use crate::tags::in_effect;

/// The sentence of a move that the card's open sign-off refuses, with `{to}` for the role that it would enter.
pub(super) const AWAITS_SIGNOFF: &str = "The card's work waits for a person's sign-off, which no agent gives: a move into {to} needs it.";

/// Decides an acceptance, of any open card that has no yes, wherever it stands.
pub(super) fn accept(
    card: &Card,
    command: &Accept,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), &[Who::Engineer], "accept a card")?;
    if card.closed.is_some() {
        return Err(refuse(
            Code::NoSuchMove,
            "The card is closed: only an open card is accepted, so reopen it first.",
        ));
    }
    judge_yes(card, given)?;
    if accepted(card) {
        return Err(refuse(Code::Duplicate, "The card is accepted already."));
    }
    let brief_revision = brief(card, command.brief_revision)?;
    Ok(vec![Event::CardAccepted(CardAccepted {
        brief_revision,
        cites: None,
    })])
}

/// Decides a decline, of a card that waits for a yes.
pub(super) fn decline(
    card: &Card,
    command: &Decline,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), &[Who::Engineer], "decline a card")?;
    if !card.known_role().is_some_and(awaits_yes) {
        return Err(refuse(
            Code::NoSuchMove,
            "Only a card in intake or waiting for a yes is declined.",
        ));
    }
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

/// Judges a yes, by `accept` and by the move that gives one alike: a tag of the card that says that no one accepts it refuses it, until a person takes the card over.
///
/// # Errors
///
/// Returns `not_yours` where a tag of the card says that no one accepts it, and no person holds it.
pub(super) fn judge_yes(card: &Card, given: &Given) -> Result<(), Refused> {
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

/// Judges a move of the card into `to` by the yes that the card may lack, whoever makes the move and wherever the card stands: into waiting to start, working, landing or done the card needs its acceptance, and into the last two its sign-off besides. Into every other role it goes without either.
///
/// # Errors
///
/// Returns `before_acceptance` where the card's `gate` waits for a yes that no person has said, and no person holds the card; and `person_signoff` where its sign-off is open, whoever holds it.
pub(super) fn past_a_yes(card: &Card, to: Role, gate: Gate) -> Result<(), Refused> {
    match to {
        Role::WaitingToStart | Role::Working => past_acceptance(card, to, gate),
        Role::Landing | Role::Done => {
            past_acceptance(card, to, gate)?;
            past_signoff(card, to)
        }
        Role::Intake
        | Role::WaitingForYes
        | Role::NeedsPerson
        | Role::AwaitingSignoff
        | Role::Dropped => Ok(()),
    }
}

/// Judges a move into `to` by the card's acceptance: a card that a person holds needs none, and nor does one whose type waits for none. The refusal of a closed card says to open it first, since only an open card is accepted.
fn past_acceptance(card: &Card, to: Role, gate: Gate) -> Result<(), Refused> {
    if gate != Gate::Gated || accepted(card) || card.held_by_a_person() {
        return Ok(());
    }
    let to = said(to);
    let sentence = if card.closed.is_some() {
        format!(
            "No person has said yes to this card, and it is closed, so no move takes it into {to}: an engineer reopens it, or moves it into waiting for a yes, and then accepts it, by `accept`."
        )
    } else {
        format!(
            "No person has said yes to this card, so no move takes it into {to}: an engineer says it, by `accept`."
        )
    };
    Err(refuse(Code::BeforeAcceptance, &sentence))
}

/// Judges a move into `to` by the card's sign-off: one that the card does not have holds nothing.
fn past_signoff(card: &Card, to: Role) -> Result<(), Refused> {
    if signoff(card).is_none_or(settled) {
        return Ok(());
    }
    Err(refuse(
        Code::PersonSignoff,
        &AWAITS_SIGNOFF.replace("{to}", said(to)),
    ))
}

/// Returns whether the card has a person's yes.
pub(super) const fn accepted(card: &Card) -> bool {
    match card.decision {
        Decision::Accepted { brief_revision: _ } => true,
        Decision::Awaited | Decision::Declined => false,
    }
}

/// Returns the state of the card's check [`SIGNOFF`], which is its sign-off's one home. None where the card has no such check.
pub(super) fn signoff(card: &Card) -> Option<&Open<CheckState>> {
    let signoff = card.checks.iter().find(|on| {
        on.set.check.as_str() == SIGNOFF && on.set.subject == Open::Known(Subject::Card)
    });
    signoff.map(|on| &on.set.state)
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
