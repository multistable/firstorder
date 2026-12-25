// SPDX-License-Identifier: Apache-2.0
//! The judging of a revision of a project's plan as a person accepts it: what refuses it, the cards that it would close, and what its acceptance writes of the project's cards and milestones, as values; nothing is written here.

use std::num::NonZeroU32;

use wire::board::plan::{Id, Plan};
use wire::board::{CardId, CheckState, Role};
use wire::{Code, Open, Refusal};

use crate::plan::{
    Found, MilestoneState, PieceState, PlanGiven, at, beside, milestone_state, passed, piece_state,
};

/// The card of a piece whose state is cut, its card in no role that closes it or in one that this program does not know, that a revision drops, which its acceptance closes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closing {
    /// The piece.
    pub piece: Id,
    /// Its card.
    pub card: CardId,
    /// Whether its card is working, so that its work is stopped before it is closed.
    pub working: bool,
    /// What its card is told of why it closes.
    pub words: String,
}

/// What the acceptance of a revision writes: each card that it closes, stopped first where it works, and closed without landing; and the milestones whose checks it sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accepted {
    /// The revision accepted.
    pub revision: NonZeroU32,
    /// The cards that it closes, by their pieces' ids.
    pub closes: Vec<Closing>,
    /// The milestones whose checks it sets pending, in the revision's order: each that no accepted revision named before, and each that the revision holds and whose signer said no, which is then asked again.
    pub pending: Vec<Id>,
    /// The milestones whose checks it sets not needed, with the revision as the reason, by their ids: each that an accepted revision named, that this one does not hold, and that has neither passed nor been set not needed already.
    pub not_needed: Vec<Id>,
}

/// What a person's acceptance of a revision answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Accepting {
    /// The revision drops a piece whose state is cut, and the person did not confirm: the cards that would close, and nothing is written.
    Preview(Vec<Closing>),
    /// The revision is accepted, and what to write.
    Accepted(Accepted),
}

/// Whether the person who accepts a revision confirmed that the cards that it would close may close, as `--yes` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmation {
    /// They did not: a revision that would close a card is answered as a preview.
    Unconfirmed,
    /// They did.
    Confirmed,
}

/// Judges the acceptance of `plan`, the revision numbered `revision` of a project's plan, which the project holds, beside what `given` says of the project, and `confirmation`, whether the person confirmed that the cards that it would close may close.
///
/// A revision that drops a piece whose state is cut is answered as a preview of the cards that would close, and which of them are working, unless it is confirmed; one that drops none is accepted without it.
///
/// # Errors
///
/// Returns every problem at once: a revision that is not the project's newest, `stale`; then each piece of the revision that is cut already and that the revision changes from how it was cut, `piece_already_cut`, since it was cut after the revision was handed in.
pub fn judge_accept(
    revision: NonZeroU32,
    plan: &Plan,
    given: &PlanGiven,
    confirmation: Confirmation,
) -> Result<Accepting, Vec<Refusal>> {
    let mut found: Vec<Found> = newer(revision, given).into_iter().collect();
    found.extend(
        plan.piece
            .iter()
            .enumerate()
            .filter_map(|(index, piece)| beside::changed(piece, index, given)),
    );
    if !found.is_empty() {
        return Err(found
            .into_iter()
            .map(|(code, problem)| {
                Refusal::new(code, &problem.message).with_shape(&problem.location)
            })
            .collect());
    }
    let closes: Vec<Closing> = given
        .cut
        .iter()
        .filter(|(id, _)| piece_state(id, plan, &given.cut, &given.milestones) == PieceState::Cut)
        .filter(|(id, _)| plan.piece.iter().all(|piece| piece.id != **id))
        .map(|(id, cut)| Closing {
            piece: id.clone(),
            card: cut.card,
            working: cut.role == Open::Known(Role::Working),
            words: format!(
                "The revision {revision} of its project's plan drops the piece `{id}`, so its card closes without landing."
            ),
        })
        .collect();
    if !closes.is_empty() && confirmation == Confirmation::Unconfirmed {
        return Ok(Accepting::Preview(closes));
    }
    let pending = plan
        .milestone
        .iter()
        .filter(|milestone| {
            !given.milestones.contains_key(&milestone.id)
                || milestone_state(milestone, &given.cut, &given.milestones)
                    == MilestoneState::Rejected
        })
        .map(|milestone| milestone.id.clone())
        .collect();
    let not_needed = given
        .milestones
        .iter()
        .filter(|(id, state)| {
            plan.milestone.iter().all(|milestone| milestone.id != **id)
                && !passed(id, &given.milestones)
                && **state != Open::Known(CheckState::NotNeeded)
        })
        .map(|(id, _)| id.clone())
        .collect();
    Ok(Accepting::Accepted(Accepted {
        revision,
        closes,
        pending,
        not_needed,
    }))
}

/// Returns the `stale` of a revision that a newer one of its project's plan follows, at the top of the plan.
fn newer(revision: NonZeroU32, given: &PlanGiven) -> Option<Found> {
    let newest = given.newest.filter(|newest| *newest > revision)?;
    Some(at(
        Code::Stale,
        &format!(
            "The revision {revision} of the plan is not its project's newest, which is the revision {newest}: read that revision, and accept it instead."
        ),
        &[],
    ))
}
