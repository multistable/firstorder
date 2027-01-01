// SPDX-License-Identifier: Apache-2.0
//! The round robin: which engineer a card is given, by its number modulo the engineers present, in the order that the policy lists them, one of its admins standing for them where it lists none. The number is the same on every read, so the pick needs no stored counter, no clock and no random source.

use std::num::NonZeroU32;

use wire::board::{ActorId, Assignment, Role};

use crate::given::{Engineer, Presence};
use crate::moves::Gate;

/// A card entering a role, as the round robin reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entering {
    /// The role that it enters.
    pub to: Role,
    /// The role that it leaves. Absent where it is being created.
    pub from: Option<Role>,
    /// Whether its work waits for a person's yes.
    pub gate: Gate,
    /// The person who moved it. Absent where an agent, the platform or a rule moved it.
    pub mover: Option<ActorId>,
}

/// Returns the round robin's pick for the card numbered `number`: the engineers present, by the number modulo how many they are, or every engineer where none is present. Absent where `engineers` names nobody, as of an organisation with no engineer and no admin.
#[must_use]
pub fn pick(engineers: &[Engineer], number: NonZeroU32) -> Option<ActorId> {
    let present: Vec<ActorId> = engineers
        .iter()
        .filter(|engineer| engineer.presence == Presence::Present)
        .map(|engineer| engineer.actor)
        .collect();
    let pool: Vec<ActorId> = if present.is_empty() {
        engineers.iter().map(|engineer| engineer.actor).collect()
    } else {
        present
    };
    nth(&pool, number)
}

/// Returns the engineer that a card entering a role is given, and how; absent where the card keeps the one it has, or the entry gives none.
///
/// Three entries give one: into waiting for a yes, needs a person or awaiting sign-off, by the round robin; a card that waits for no yes, created or begun from intake, by the round robin; and a move straight from intake to waiting to start, to its mover where they are an engineer, else by the round robin.
#[must_use]
pub fn engineer_for(
    entering: &Entering,
    number: NonZeroU32,
    current: Option<&ActorId>,
    engineers: &[Engineer],
) -> Option<(ActorId, Assignment)> {
    if current.is_some() {
        return None;
    }
    let robin = || pick(engineers, number).map(|actor| (actor, Assignment::RoundRobin));
    if entering.from == Some(Role::Intake) && entering.to == Role::WaitingToStart {
        let engineer = entering
            .mover
            .filter(|mover| engineers.iter().any(|engineer| engineer.actor == *mover));
        return engineer
            .map(|mover| (mover, Assignment::Mover))
            .or_else(robin);
    }
    let created = entering.from.is_none();
    let begun = entering.from == Some(Role::Intake) && entering.to == Role::Working;
    let ungated = entering.gate == Gate::Ungated && (created || begun);
    let waits = match entering.to {
        Role::WaitingForYes | Role::NeedsPerson | Role::AwaitingSignoff => true,
        Role::Intake
        | Role::WaitingToStart
        | Role::Working
        | Role::Landing
        | Role::Done
        | Role::Dropped => false,
    };
    if waits || ungated { robin() } else { None }
}

/// Returns whom a card reassigned from its engineer `current` goes to: the round robin over the engineers present but `current`, and absent where no one else is present, since a card given to someone absent helps no one.
#[must_use]
pub fn reassignee(
    engineers: &[Engineer],
    number: NonZeroU32,
    current: Option<&ActorId>,
) -> Option<ActorId> {
    let others: Vec<ActorId> = engineers
        .iter()
        .filter(|engineer| engineer.presence == Presence::Present)
        .map(|engineer| engineer.actor)
        .filter(|actor| Some(actor) != current)
        .collect();
    nth(&others, number)
}

/// Returns the actor of `pool` at the card's number modulo its length.
fn nth(pool: &[ActorId], number: NonZeroU32) -> Option<ActorId> {
    let length = u32::try_from(pool.len())
        .ok()
        .filter(|length| *length > 0)?;
    let index = usize::try_from(number.get() % length).ok()?;
    pool.get(index).copied()
}
