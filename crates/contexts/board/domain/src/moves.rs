// SPDX-License-Identifier: Apache-2.0
//! The three tables of moves, as data: an agent's, a person's and the platform's own. Each says which moves it opens, and why it refuses the others.
//!
//! A move is judged on roles alone, never on the names that an install gives its columns.

mod agent;
mod person;
mod platform;

pub use agent::{
    AGENT_MOVES, AgentFacts, AgentRow, Attempt, Condition, Gate, agent_choices, judge_agent_move,
};
pub use person::judge_person_move;
pub use platform::{Held, PLATFORM_MOVES, PlatformRow, judge_platform_move, platform_moves};

pub(crate) use agent::settled;

use wire::Open;
use wire::board::{Holder, Role};

/// Every role, in the board's order: the order in which a list of moves is answered.
pub const ROLES: [Role; 9] = [
    Role::Intake,
    Role::WaitingForYes,
    Role::WaitingToStart,
    Role::Working,
    Role::NeedsPerson,
    Role::AwaitingSignoff,
    Role::Landing,
    Role::Done,
    Role::Dropped,
];

/// Returns whether a card in `role` waits for a person's yes: in intake or waiting for a yes.
#[must_use]
pub const fn awaits_yes(role: Role) -> bool {
    match role {
        Role::Intake | Role::WaitingForYes => true,
        Role::WaitingToStart
        | Role::Working
        | Role::NeedsPerson
        | Role::AwaitingSignoff
        | Role::Landing
        | Role::Done
        | Role::Dropped => false,
    }
}

/// Returns whether a person holds a card that `holder` holds.
#[must_use]
pub(crate) const fn person_holds(holder: &Open<Holder>) -> bool {
    match holder {
        Open::Known(Holder::Person { actor: _ }) => true,
        Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => false,
    }
}

/// Returns whether `role` holds accepted work that is not yet done: waiting to start, working, needing a person, awaiting sign-off or landing.
#[must_use]
pub const fn accepted_work(role: Role) -> bool {
    match role {
        Role::WaitingToStart
        | Role::Working
        | Role::NeedsPerson
        | Role::AwaitingSignoff
        | Role::Landing => true,
        Role::Intake | Role::WaitingForYes | Role::Done | Role::Dropped => false,
    }
}

/// Returns the role's name as the published language writes it in words, for a refusal's sentence.
pub(crate) const fn said(role: Role) -> &'static str {
    match role {
        Role::Intake => "intake",
        Role::WaitingForYes => "waiting for a yes",
        Role::WaitingToStart => "waiting to start",
        Role::Working => "working",
        Role::NeedsPerson => "needs a person",
        Role::AwaitingSignoff => "awaiting sign-off",
        Role::Landing => "landing",
        Role::Done => "done",
        Role::Dropped => "dropped",
    }
}
