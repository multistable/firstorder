// SPDX-License-Identifier: Apache-2.0
//! The state (of a milestone): where a milestone of a project stands in its life, derived from its check and from the pieces that it follows, and never kept.

use std::collections::BTreeMap;

use wire::Open;
use wire::board::CheckState;
use wire::board::plan::{Id, Milestone};

use crate::plan::CutPiece;
use crate::plan::state::landed;

/// The state (of a milestone): where a milestone of a project stands, derived from its check, which is named `milestone/<id>`, and from the pieces that it follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MilestoneState {
    /// Its check is pending, and a piece that it follows has not landed.
    Pending,
    /// Its check is pending, and every piece that it follows has landed: its evidence is gathered, and its signer is asked.
    Due,
    /// Its check passed, or a person let it go: the pieces that name it may be cut.
    Passed,
    /// Its check was rejected, as its signer said no, or failed: the pieces that name it go on waiting, and it is asked again once a newer revision is accepted.
    Rejected,
    /// Its check is not needed, as the acceptance of a revision that no longer holds it sets it.
    NotNeeded,
}

/// Returns the state of `milestone`, beside `cut`, the project's pieces cut already, and `milestones`, the state of its milestones' checks.
///
/// A check that is pending is read as pending or due, by whether every piece that the milestone follows has landed; so is one in a state that this program does not know, since it is not known to have passed, and one that is absent, as it is set once the revision that first names the milestone is accepted. A check that passed, or that was waived, is passed; one rejected, or failed, is rejected; one not needed is not needed.
#[must_use]
pub fn milestone_state(
    milestone: &Milestone,
    cut: &BTreeMap<Id, CutPiece>,
    milestones: &BTreeMap<Id, Open<CheckState>>,
) -> MilestoneState {
    match milestones.get(&milestone.id) {
        None | Some(Open::Known(CheckState::Pending) | Open::Unknown(_)) => {
            if milestone.after.iter().all(|piece| landed(piece, cut)) {
                MilestoneState::Due
            } else {
                MilestoneState::Pending
            }
        }
        Some(Open::Known(CheckState::Passed | CheckState::Waived)) => MilestoneState::Passed,
        Some(Open::Known(CheckState::Rejected | CheckState::Failed)) => MilestoneState::Rejected,
        Some(Open::Known(CheckState::NotNeeded)) => MilestoneState::NotNeeded,
    }
}

/// Returns whether the milestone `id` has passed, beside `milestones`, the state of the project's milestones' checks: its check passed, or was waived.
#[must_use]
pub fn passed(id: &Id, milestones: &BTreeMap<Id, Open<CheckState>>) -> bool {
    match milestones.get(id) {
        Some(Open::Known(CheckState::Passed | CheckState::Waived)) => true,
        None
        | Some(
            Open::Known(
                CheckState::Pending
                | CheckState::Failed
                | CheckState::Rejected
                | CheckState::NotNeeded,
            )
            | Open::Unknown(_),
        ) => false,
    }
}
