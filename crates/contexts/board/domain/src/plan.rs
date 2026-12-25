// SPDX-License-Identifier: Apache-2.0
//! The board's judgements over a project's plan, as pure functions of the plan and of what is given beside it: what the plan cannot know of itself, as plain values. A judgement that finds every problem refuses once, with each problem of its own code.

mod accept;
mod beside;
mod cut;
mod graph;
mod hand_in;
mod milestones;
mod state;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use wire::board::plan::{Dollars, Id, Piece, Plan};
use wire::board::{ActorId, CardId, CheckState, Role, TagName};
use wire::policy::Board;
use wire::{Code, Location, Open, Problem, Problems, Refusal};

use crate::given::Declared;

pub use accept::{Accepted, Accepting, CardToClose, Confirmation, judge_accept};
pub use cut::{Cut, CutCard, Project, decide_cut, ready};
pub use graph::{PieceOrMilestone, circles};
pub use hand_in::judge_hand_in;
pub use milestones::{MilestoneState, milestone_state, passed};
pub use state::{PieceState, met, piece_state};

/// A problem of a plan, beside the code of the refusal that it is, which is its code's one home until the refusal codes it.
type Found = (Code, Problem);

/// Returns the problem of `code` that `message` words, said of the value that `steps` lead to from the top of the plan.
fn at(code: Code, message: &str, steps: &[&str]) -> Found {
    (code, Problem::at(Location::value(steps), message))
}

/// Returns the one refusal that says each problem of `found`, in its order, each with its code, and is of the code of the first, as [`Problems::coded`] makes it; none where there is none.
fn refused(found: Vec<Found>) -> Option<Refusal> {
    let mut found = found.into_iter();
    let first = found.next()?;
    Some(Problems::coded("plan", first, found))
}

/// Returns each piece of `plan` and then each milestone, in the plan's order, with its id.
fn listed(plan: &Plan) -> impl Iterator<Item = (PieceOrMilestone, &Id)> {
    let pieces = plan.piece.iter().enumerate();
    let milestones = plan.milestone.iter().enumerate();
    pieces
        .map(|(index, piece)| (PieceOrMilestone::Piece(index), &piece.id))
        .chain(
            milestones
                .map(|(index, milestone)| (PieceOrMilestone::Milestone(index), &milestone.id)),
        )
}

/// A piece of a project that is cut already, its card made from the plan, whatever has become of that card since, in any role: the piece as it was cut, its card, the role (of a column) of its card now, and whether its card is closed. Its state is the state cut only while its card is open, in a role that closes nothing or in one that this program does not know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutPiece {
    /// The piece as it was cut, whose card's brief speaks for it since.
    pub piece: Piece,
    /// The card that the cut made.
    pub card: CardId,
    /// The role of its card's column, as the card's lines fold it.
    pub role: Open<Role>,
    /// Whether its card is closed, as the card's lines fold it: by a close or a move into done or dropped, and not reopened since. A card closed in a way that this program does not know keeps the role that it stood in, so its role alone does not say that it closed.
    pub closed: bool,
}

/// What is given beside a plan that the board judges: what its project's log says, which the plan does not hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanGiven {
    /// The newest revision of the project's plan, against which a plan handed in must be written; none where the project holds no plan yet.
    pub newest: Option<NonZeroU32>,
    /// The project's pieces that are cut already, by their ids: every piece whose card was made, its card open or closed.
    pub cut: BTreeMap<Id, CutPiece>,
    /// The state of each of the project's milestones' checks, by the milestone's id: a milestone whose check is absent was named by no accepted revision.
    pub milestones: BTreeMap<Id, Open<CheckState>>,
    /// The dropped ids (of an id): those of pieces and milestones that an earlier revision of the plan held and a later one dropped, which no piece or milestone takes again. A landed piece's id is among them once a revision no longer lists it, while the piece's state stays landed, never the state dropped.
    pub dropped_ids: BTreeSet<Id>,
    /// The numbers of criteria that an earlier revision of the plan held and a later one dropped, which no criterion takes again.
    pub dropped_criteria: BTreeSet<NonZeroU32>,
    /// The project's owner; none where the project has none.
    pub owner: Option<ActorId>,
    /// The organisation's people, by their ids, of whom a milestone's signer is one.
    pub people: BTreeSet<ActorId>,
    /// How many asks the project's card holds, which a decision (of a plan) names by their numbers, from 1.
    pub asks: u32,
    /// The project's board, as the policy states it, whose types of card a piece's card takes one of.
    pub board: Board,
    /// The ceiling of a budget: the most that a plan may let its project spend; none where none is given, and no policy states one yet.
    pub ceiling: Option<Dollars>,
    /// The declared tags, each with the effects that the board judges.
    pub tags: BTreeMap<TagName, Declared>,
}
