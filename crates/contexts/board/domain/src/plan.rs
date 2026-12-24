// SPDX-License-Identifier: Apache-2.0
//! The board's judgements over a project's plan, as pure functions of the plan and of what is given beside it: what the plan cannot know of itself, as plain values.

mod graph;
mod hand_in;

use std::collections::{BTreeMap, BTreeSet};

use wire::board::plan::{Id, Piece};

pub use graph::{Place, circles};
pub use hand_in::judge_hand_in;

/// What is given beside a plan that the board judges: what its project's log says, which the plan does not hold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanGiven {
    /// The project's pieces that are cut already, each as it was cut, by its id.
    pub cut: BTreeMap<Id, Piece>,
    /// The project's milestones that have passed, by their ids.
    pub passed: BTreeSet<Id>,
}
