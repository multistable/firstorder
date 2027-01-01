// SPDX-License-Identifier: Apache-2.0
//! A card's situation: what a step reads of its card besides its run; and, below it, why the card waits, which is told from its judgement and from what the store (of the flow) alone knows. The program fills it from the board's own reading of the card, and from the flow's store whether the card's organisation is paused; where the flow restates a rule of the board's instead, the code that restates it says so.

mod handed_on;
mod marks;
mod reason;
mod state;
mod unlogged;
mod why;

use wire::Open;
use wire::board::{ConsultId, Holder, PlatformCommand, Role, Seq, TagId};

pub use handed_on::HandedOnFor;
pub use marks::Logged;
pub use reason::Reason;
pub use state::{AfterSignoff, AgentState, AskedOf, CardState};
pub use unlogged::{Detail, PoolHeard, Unlogged};
pub use why::{Known, Unsaid, Why, why};

/// What a step reads of its card besides its run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Situation {
    /// The role of the card's column.
    pub role: Open<Role>,
    /// Who holds the card.
    pub holder: Open<Holder>,
    /// Whether the card is closed, as the board reads it.
    pub closed: bool,
    /// The tags in effect on the card whose hold stops its turns, by their ids, in their order. A hold of turns stands on the card where there is one.
    pub turns_held_by: Vec<TagId>,
    /// The line (of the log) by which the card's organisation is paused, by its number. None where it is not paused.
    pub paused: Option<Seq>,
    /// What was decided of the card.
    pub decided: Decided,
    /// The card's word on the gate.
    pub gate: Gate,
    /// The consult that stands on the card, if one does: the board settles it with the card's close, so that none stands on a closed card.
    pub consult: Option<ConsultId>,
    /// The platform's moves that the board would make of the card now, each whole, its target and its code, as the board offers them: its table opens each from the card's role under its holder, the card carries what each follows, and none carries the card past a yes that it lacks, its acceptance or its sign-off.
    pub offered: Vec<PlatformCommand>,
}

/// What a person decided of a card. The last yes or no stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decided {
    /// Neither a yes nor a no, yet.
    Awaited,
    /// A yes.
    Yes,
    /// A no.
    No,
}

/// Whether a card's work waits at the gate for a person's yes, as its type, or a tag that gives its type, says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// It waits.
    Gated,
    /// It does not.
    Ungated,
    /// The card has no type that its board knows, so that its type says neither.
    Untyped,
}

impl Situation {
    /// Returns whether the program holds the card, so that its agents may work on it.
    pub(crate) const fn program_holds(&self) -> bool {
        self.held_by_another().is_none()
    }

    /// Returns what keeps the program's agents from the card, where the program does not hold it. A holder that the program does not know is not the program.
    pub(crate) const fn held_by_another(&self) -> Option<Reason> {
        match &self.holder {
            Open::Known(Holder::Program) => None,
            Open::Known(Holder::Person { actor: _ }) => Some(Reason::HeldByAPerson),
            Open::Known(Holder::NoOne) | Open::Unknown(_) => Some(Reason::HeldByNobody),
        }
    }

    /// Returns that a hold of turns stands on the card, where one does.
    pub(crate) fn turns_held(&self) -> Option<Reason> {
        (!self.turns_held_by.is_empty()).then_some(Reason::TurnsHeld)
    }

    /// Returns that the card's organisation is paused, where it is.
    pub(crate) fn paused(&self) -> Option<Reason> {
        self.paused.map(|_| Reason::Paused)
    }
}

/// Returns whether `role` is one of an open card's: each but done and dropped, and none that the program does not know. Flow restates from board's page the two roles that close a card, to read whether a move leaves a last merge to follow.
pub(crate) const fn of_an_open_card(role: &Open<Role>) -> bool {
    match role {
        Open::Known(
            Role::Intake
            | Role::WaitingForYes
            | Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing,
        ) => true,
        Open::Known(Role::Done | Role::Dropped) | Open::Unknown(_) => false,
    }
}

/// Returns whether a card in `role` stands short of the gate: in intake or waiting for a yes. A role that the program does not know does not. Flow restates these roles from board's table of yes and no, to read a move as a no for law 26.
pub(crate) const fn short_of_the_gate(role: &Open<Role>) -> bool {
    match role {
        Open::Known(Role::Intake | Role::WaitingForYes) => true,
        Open::Known(
            Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing
            | Role::Done
            | Role::Dropped,
        )
        | Open::Unknown(_) => false,
    }
}
