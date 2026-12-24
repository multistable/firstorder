// SPDX-License-Identifier: Apache-2.0
//! The board's judgements over a project's plan, as pure functions of the plan and of what is given beside it: what the plan cannot know of itself, as plain values.

mod beside;
mod graph;
mod hand_in;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use wire::board::plan::{Id, Piece, problem};
use wire::board::{ActorId, CardType, TagName};
use wire::policy::Location;
use wire::{Code, Refusal};

use crate::given::Declared;

pub use graph::{Place, circles};
pub use hand_in::judge_hand_in;

/// Returns a refusal of `code` that `message` words, said of the value that `steps` lead to from the top of the plan.
fn at(code: Code, message: &str, steps: &[&str]) -> Refusal {
    problem(code, message, &Location::value(steps))
}

/// What is given beside a plan that the board judges: what its project's log says, which the plan does not hold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanGiven {
    /// The newest revision of the project's plan, against which a plan handed in must be written; none where the project holds no plan yet.
    pub newest: Option<NonZeroU32>,
    /// The project's pieces that are cut already, each as it was cut, by its id.
    pub cut: BTreeMap<Id, Piece>,
    /// The project's milestones that have passed, by their ids.
    pub passed: BTreeSet<Id>,
    /// The ids of pieces and milestones that an earlier revision of the plan held and a later one dropped.
    pub dropped: BTreeSet<Id>,
    /// The project's owner; none where the project has none.
    pub owner: Option<ActorId>,
    /// The organisation's people, by their ids, of whom a milestone's signer is one.
    pub people: BTreeSet<ActorId>,
    /// How many asks the project's card holds, which a decision (of a plan) names by their numbers, from 1.
    pub asks: u32,
    /// The types of card that the project's board takes.
    pub types: BTreeSet<CardType>,
    /// The highest budget that the policy lets a plan give its project, in whole US dollars; none where the policy sets none.
    pub ceiling: Option<NonZeroU32>,
    /// The declared tags, each with the effects that the board judges.
    pub tags: BTreeMap<TagName, Declared>,
}
