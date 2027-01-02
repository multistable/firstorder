// SPDX-License-Identifier: Apache-2.0
//! The board's rules, as pure functions: what a command to a card writes, or why it is refused; which permissions each command asks, and which are asked of a card at all; who may answer an ask; whether a turn's words are held; how each line of the log folds into the card, and what a list of cards tells of it; whom each ask of a card waits for; the chain of the log's lines; the three tables of moves, as data; the etag of an object; its judgement of a policy; and its judgement of a project's plan handed in.
//!
//! Nothing here reads a clock, the network, a file or randomness: the time, the policy and every other fact from outside come as values, and every new id comes with its command.

mod asked;
mod card;
pub mod chain;
mod decide;
mod etag;
mod evolve;
mod given;
mod moves;
mod plan;
pub mod policy;
mod round_robin;
mod tags;
mod withdrawers;

pub use asked::{Asked, asked, of_a_card};
pub use card::{
    Ask, Brief, Card, Check, Closed, Comment, Consult, ConsultSettled, ConsultSettling, Decision,
    Settled, Settling, Standing, Stop,
};
pub use decide::{
    Keeping, NEVER_WAIVED, Written, answerable, decide, decide_platform, gate, guard,
    platform_moves_open,
};
pub use etag::etag;
pub use evolve::{Listed, WaitingAsk, closing_role, evolve, listed, replay, waiting, waits_for};
pub use given::{
    Acceptance, Channel, Declared, Engineer, Given, MayRead, OwnedBy, Presence, Required, Route,
    Setter, Stored, TagType, TurnsCard, may_own,
};
pub use moves::{
    AGENT_MOVES, AgentFacts, AgentRow, Attempt, Condition, Gate, Held, PLATFORM_MOVES, PlatformRow,
    ROLES, accepted_work, agent_choices, awaits_yes, judge_agent_move, judge_person_move,
    judge_platform_move, platform_moves,
};
pub use plan::{
    Accepted, Accepting, CardToClose, Confirmation, Cut, CutCard, CutPiece, MilestoneState,
    PieceOrMilestone, PieceState, PlanGiven, Project, circles, decide_cut, judge_accept,
    judge_hand_in, met, milestone_state, passed, piece_state, ready,
};
pub use round_robin::{Entering, engineer_for, pick, reassignee};
pub use tags::{disagreement, in_effect};
pub use withdrawers::Withdrawers;
