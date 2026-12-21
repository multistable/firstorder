// SPDX-License-Identifier: Apache-2.0
//! The step: the one thing decided next for a card, as the first row of the flow's page's table of steps that holds of its run, its situation and the time.

use wire::board::{Role, Why};
use wire::flow::{AttemptNumber, Ending, Occasion, TurnNumber};
use wire::{Open, Time};

use crate::begin::{Begin, Due, declining, due};
use crate::run::{Follow, Run};
use crate::situation::Situation;
use crate::turn::{Ended, Phase, Turn};

/// The one thing decided next for a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Stop the turn that runs: the program asks its attempt to stop.
    Stop {
        /// The turn.
        turn: TurnNumber,
        /// Its attempt that runs.
        attempt: AttemptNumber,
    },
    /// Wait until `until`, or, where it says no time, until a line (of the log) about the card comes.
    Wait {
        /// When to look again, with no line (of the log).
        until: Option<Time>,
    },
    /// Hand the card on to a person, as the end of `turn`, lost, owes.
    HandOn {
        /// The turn whose end owes it.
        turn: TurnNumber,
    },
    /// Move the card into `to`, by the platform's move for `why`.
    Move {
        /// The role that the card enters.
        to: Role,
        /// The platform's code for the move.
        why: Why,
    },
    /// Retire the card's run: the card is closed, and owes nothing. A retired run is not done for good: a line (of the log) about its card may wake it, as a hand-back that begins a decline's telling does.
    Retire,
    /// Begin a turn.
    Begin(Begin),
}

/// Returns the step for the card of `run` and `situation` at `now`: the first row of the table of steps that holds.
#[must_use]
pub fn next_step(run: &Run, situation: &Situation, now: Time) -> Step {
    stop(run, situation)
        .or_else(|| running(run))
        .or_else(|| hand_on(run))
        .or_else(|| follow(run, situation))
        .or_else(|| held(run, situation))
        .or_else(|| retire(run, situation))
        .or_else(|| begun(situation))
        .unwrap_or_else(|| match due(run, situation, now) {
            Due::Begin(begin) => Step::Begin(begin),
            Due::Gathering(at) => Step::Wait { until: Some(at) },
            Due::Nothing => Step::Wait { until: None },
        })
}

/// The first row: a going turn stops where the card is closed and the turn does not tell a decline, where the program does not hold it, or where a hold of turns stands, on an open card or a closed one alike.
fn stop(run: &Run, situation: &Situation) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => match running.phase {
            Phase::Going => {
                let telling = running.occasion == Open::Known(Occasion::Declined);
                let stops = (situation.closed() && !telling)
                    || !situation.program_holds()
                    || situation.turns_held;
                stops.then_some(Step::Stop {
                    turn: running.turn,
                    attempt: running.attempt,
                })
            }
            Phase::Stopping => None,
        },
        Turn::Settled(_) => None,
    }
}

/// The second row: a turn runs, and the card waits for its end.
const fn running(run: &Run) -> Option<Step> {
    match &run.turn {
        Turn::Running(_) => Some(Step::Wait { until: None }),
        Turn::Settled(_) => None,
    }
}

/// The third row: the last turn ended lost, and the card was not handed on since.
fn hand_on(run: &Run) -> Option<Step> {
    match &run.turn {
        Turn::Settled(Some(Ended {
            turn,
            session: _,
            occasion: _,
            how: Open::Known(Ending::Lost),
        })) => (!run.handed_on).then_some(Step::HandOn { turn: *turn }),
        Turn::Settled(
            Some(Ended {
                turn: _,
                session: _,
                occasion: _,
                how: Open::Known(Ending::Stopped | Ending::Completed) | Open::Unknown(_),
            })
            | None,
        )
        | Turn::Running(_) => None,
    }
}

/// The fourth row: the platform's move that the card's last yes, no or duplicate link calls for, while the card stands short of the gate and no person holds it, for `duplicate` while a link of that kind stands on the card; or that its last opened pull or last merge calls for, while a person holds it, for `pull_opened` before its work begins, and for `last_merged` while it is open. Each condition is the row of the board's table of the platform's moves for its code, which flow restates. The move owed while the program or no one holds the card is weighed first, though no holder lets both stand: the one stands only where no person holds the card, the other only where a person does.
fn follow(run: &Run, situation: &Situation) -> Option<Step> {
    let unheld = situation.short_of_the_gate() && !situation.person_holds();
    let stands = |follow: &Follow| match follow {
        Follow::Accepted | Follow::Declined => unheld,
        Follow::Duplicate => unheld && situation.duplicate_linked,
        Follow::PullOpened => situation.person_holds() && before_work(&situation.role),
        Follow::LastMerged => situation.person_holds() && known_open(&situation.role),
    };
    let follows = [run.follows.unheld(), run.follows.held()]
        .into_iter()
        .flatten()
        .find(stands)?;
    Some(Step::Move {
        to: follows.to(),
        why: follows.why(),
    })
}

/// Returns whether a card in `role` stands before its work: short of the gate, or waiting to start. A role that the program does not know does not. Flow restates these roles from the row of the board's table of the platform's moves for `pull_opened`.
const fn before_work(role: &Open<Role>) -> bool {
    match role {
        Open::Known(Role::Intake | Role::WaitingForYes | Role::WaitingToStart) => true,
        Open::Known(
            Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing
            | Role::Done
            | Role::Dropped,
        )
        | Open::Unknown(_) => false,
    }
}

/// Returns whether `role` is one that the program knows to be open: any role but done and dropped. Flow restates these roles from the row of the board's table of the platform's moves for `last_merged`.
const fn known_open(role: &Open<Role>) -> bool {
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

/// The fifth row: an open card waits while the program does not hold it, or while a hold of turns stands; a closed card that owes a decline's telling waits too while a hold of turns stands.
fn held(run: &Run, situation: &Situation) -> Option<Step> {
    let open = !situation.closed() && (!situation.program_holds() || situation.turns_held);
    let telling = situation.closed() && situation.turns_held && declining(run, situation).is_some();
    (open || telling).then_some(Step::Wait { until: None })
}

/// The sixth row: the run of a closed card that owes no decline's telling is retired.
fn retire(run: &Run, situation: &Situation) -> Option<Step> {
    (situation.closed() && declining(run, situation).is_none()).then_some(Step::Retire)
}

/// The seventh row: a card that waits to start moves into working, for `begun`, where a slot is free for it.
const fn begun(situation: &Situation) -> Option<Step> {
    match &situation.role {
        Open::Known(Role::WaitingToStart) if situation.slot_free => Some(Step::Move {
            to: Role::Working,
            why: Why::Begun,
        }),
        Open::Known(
            Role::Intake
            | Role::WaitingForYes
            | Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing
            | Role::Done
            | Role::Dropped,
        )
        | Open::Unknown(_) => None,
    }
}
