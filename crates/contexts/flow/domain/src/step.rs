// SPDX-License-Identifier: Apache-2.0
//! The step: the one thing decided next for a card, as the first row of the flow's page's table of steps that holds of its run, its situation and the time.

use wire::board::{PlatformCommand, Role, Why};
use wire::flow::{AttemptNumber, Ending, Occasion, TurnNumber};
use wire::{Open, Time};

use crate::begin::{Begin, Due, declining, due};
use crate::run::Run;
use crate::situation::Situation;
use crate::turn::{Ended, Phase, Turn};

/// The one thing decided next for a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// End the turn that runs, past its limit: its end is `over_deadline`, whatever became of its attempts.
    End {
        /// The turn.
        turn: TurnNumber,
        /// Its attempt that runs.
        attempt: AttemptNumber,
    },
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
    /// Hand the card on to a person, as the end of `turn` owes, past which the program's work on the card goes no further.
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
    over_limit(run, now)
        .or_else(|| stop(run, situation))
        .or_else(|| begun(run, situation))
        .or_else(|| running(run))
        .or_else(|| hand_on(run))
        .or_else(|| owed_move(run, situation))
        .or_else(|| held(run, situation))
        .or_else(|| retire(run, situation))
        .unwrap_or_else(|| match due(run, situation, now) {
            Due::Begin(begin) => Step::Begin(begin),
            Due::Gathering(at) => Step::Wait { until: Some(at) },
            Due::Nothing => Step::Wait { until: None },
        })
}

/// The first row: a turn that runs ends once its limit has come, going or stopping, whatever became of its attempts. A turn that no pool has claimed has no limit.
fn over_limit(run: &Run, now: Time) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => {
            running
                .limit()
                .filter(|limit| *limit <= now)
                .map(|_| Step::End {
                    turn: running.turn,
                    attempt: running.attempt,
                })
        }
        Turn::Settled(_) => None,
    }
}

/// The second row: a going turn stops where the card is closed and the turn does not tell a decline, where the program does not hold it, or where a hold of turns stands, on an open card or a closed one alike.
fn stop(run: &Run, situation: &Situation) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => match running.phase {
            Phase::Going => {
                let telling = running.occasion == Open::Known(Occasion::Declined);
                let stops = (situation.closed && !telling)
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

/// The third row: a card moves for `begun`, as the board offers that move on it, once a pool has claimed its going turn, so that it waits to start until its turn's first claim.
fn begun(run: &Run, situation: &Situation) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => match running.phase {
            Phase::Going => running
                .first_claim
                .and_then(|_| offered(situation, Why::Begun)),
            Phase::Stopping => None,
        },
        Turn::Settled(_) => None,
    }
}

/// The fourth row: a turn runs, and the card waits for a line (of the log), or for the turn's limit where it has one.
fn running(run: &Run) -> Option<Step> {
    match &run.turn {
        Turn::Running(running) => Some(Step::Wait {
            until: running.limit(),
        }),
        Turn::Settled(_) => None,
    }
}

/// The fifth row: the last turn ended lost, over its deadline, failed, out of steps, out of money or in a way that the program does not know, and the card was not handed on since. Of the last nothing is guessed: nothing of the turn runs, and nothing else that the program does would make the card due for it, so a person looks at it.
fn hand_on(run: &Run) -> Option<Step> {
    match &run.turn {
        Turn::Settled(Some(Ended {
            turn,
            session: _,
            occasion: _,
            how:
                Open::Known(
                    Ending::Lost
                    | Ending::OverDeadline
                    | Ending::Failed
                    | Ending::OutOfSteps
                    | Ending::OutOfMoney,
                )
                | Open::Unknown(_),
        })) => (!run.handed_on).then_some(Step::HandOn { turn: *turn }),
        Turn::Settled(
            Some(Ended {
                turn: _,
                session: _,
                occasion: _,
                how: Open::Known(Ending::Stopped | Ending::Completed),
            })
            | None,
        )
        | Turn::Running(_) => None,
    }
}

/// The sixth row: the platform's move that the card's last yes, no or duplicate link calls for, or its last opened pull or last merge, as the board offers it on the card now. The board's offer says whether the move stands, from the card's role, its holder, and the decision or link that the move follows, and where it goes; flow says only which line owes which code. The move owed by a decision's lines is weighed first, though the board offers no move of both at once.
fn owed_move(run: &Run, situation: &Situation) -> Option<Step> {
    [run.follows.decided(), run.follows.pulled()]
        .into_iter()
        .flatten()
        .find_map(|follow| offered(situation, follow.why()))
}

/// The seventh row: an open card waits while the program does not hold it, or while a hold of turns stands; a closed card that owes a decline's telling waits too while a hold of turns stands.
fn held(run: &Run, situation: &Situation) -> Option<Step> {
    let open = !situation.closed && (!situation.program_holds() || situation.turns_held);
    let telling = situation.closed && situation.turns_held && declining(run, situation).is_some();
    (open || telling).then_some(Step::Wait { until: None })
}

/// The eighth row: the run of a closed card that owes no decline's telling is retired.
fn retire(run: &Run, situation: &Situation) -> Option<Step> {
    (situation.closed && declining(run, situation).is_none()).then_some(Step::Retire)
}

/// Returns the move that the board offers on the card for `why`, as it offers it, if it offers one.
fn offered(situation: &Situation, why: Why) -> Option<Step> {
    situation.offered.iter().find_map(|command| match command {
        PlatformCommand::Move { to, why: code } => (*code == why).then_some(Step::Move {
            to: *to,
            why: *code,
        }),
    })
}
