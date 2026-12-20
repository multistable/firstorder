// SPDX-License-Identifier: Apache-2.0
//! A card's situation: what a step reads of its card besides its run. The program fills it from the board's own reading of the card, so that the flow keeps no second copy of the board's rules but one: the reading of a move as a no, which `declines` restates from the table of yes and no of `docs/spec/board.md`, with the reporter that the run keeps for it.

use wire::Open;
use wire::board::{Holder, Role};

/// What a step reads of its card besides its run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Situation {
    /// The role of the card's column.
    pub role: Open<Role>,
    /// Who holds the card.
    pub holder: Open<Holder>,
    /// Whether a hold of turns stands on the card: a tag in effect on it whose hold stops its turns.
    pub turns_held: bool,
    /// What was decided of the card.
    pub decided: Decided,
    /// The card's word on the gate.
    pub gate: Gate,
    /// Whether a link of the kind `duplicate` stands on the card, which the platform's move for `duplicate` needs.
    pub duplicate_linked: bool,
    /// Whether a slot of the kind of session that the card's work begins in is free for it now.
    pub slot_free: bool,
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
    /// Returns whether the card is closed: in done or dropped. A card in a role that the program does not know is open.
    pub(crate) const fn closed(&self) -> bool {
        match &self.role {
            Open::Known(Role::Done | Role::Dropped) => true,
            Open::Known(
                Role::Intake
                | Role::WaitingForYes
                | Role::WaitingToStart
                | Role::Working
                | Role::NeedsPerson
                | Role::AwaitingSignoff
                | Role::Landing,
            )
            | Open::Unknown(_) => false,
        }
    }

    /// Returns whether the card stands short of the gate, as its role says.
    pub(crate) const fn short_of_the_gate(&self) -> bool {
        short_of_the_gate(&self.role)
    }

    /// Returns whether the program holds the card, so that its agents may work on it. A holder that the program does not know does not.
    pub(crate) const fn program_holds(&self) -> bool {
        match &self.holder {
            Open::Known(Holder::Program) => true,
            Open::Known(Holder::Person { actor: _ } | Holder::NoOne) | Open::Unknown(_) => false,
        }
    }

    /// Returns whether a person holds the card, which stops the platform's moves.
    pub(crate) const fn person_holds(&self) -> bool {
        match &self.holder {
            Open::Known(Holder::Person { actor: _ }) => true,
            Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => false,
        }
    }
}

/// Returns whether a card in `role` stands short of the gate: in intake or waiting for a yes. A role that the program does not know does not.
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
