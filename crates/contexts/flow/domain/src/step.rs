// SPDX-License-Identifier: Apache-2.0
//! The judgement (of a card): the one thing decided next for it, its step, as the first row of the flow's page's table of steps that holds of its run, its situation and the time, with what made that row hold; and what the attempts of the card that the store keeps make of the step.

use wire::board::{ConsultId, PlatformCommand, Role, Seq, TagId, Why};
use wire::flow::{AttemptNumber, AttemptRef, Ending, Occasion, TurnNumber};
use wire::{Open, Time};

use crate::attempt::{Attempt, KeptAttempt, LoggedAttempt};
use crate::begin::{Begin, Due, declining, due};
use crate::pool::lapses_at;
use crate::run::Run;
use crate::situation::{HandedOnFor, Reason, Situation};
use crate::turn::{Phase, Turn};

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
        /// The line (of the log) that put on the card the hold that stops the turn, where a hold of turns is what stops it; or the line by which the card's organisation is paused, where its pause alone is.
        cause: Option<Seq>,
    },
    /// Wait until `until`, or, where it says no time, until a line (of the log) about the card comes.
    Wait {
        /// When to look again, with no line (of the log).
        until: Option<Time>,
    },
    /// Say that `consult` went unanswered, since the turn that was begun for it ended and it stands still.
    Unanswered {
        /// The consult.
        consult: ConsultId,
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

/// A card's step, and why it is that one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Judgement {
    /// The step.
    pub step: Step,
    /// Its reason (of a step).
    pub reason: Reason,
}

/// Returns the judgement of the card of `run` and `situation` at `now`: the step of the first row of the table of steps that holds, with what made it hold.
#[must_use]
pub fn judge(run: &Run, situation: &Situation, now: Time) -> Judgement {
    over_limit(run, now)
        .or_else(|| stop(run, situation))
        .or_else(|| begun(run, situation))
        .or_else(|| running(run))
        .or_else(|| unanswered(run, situation))
        .or_else(|| hand_on(run))
        .or_else(|| owed_move(run, situation))
        .or_else(|| held(run, situation))
        .or_else(|| retire(run, situation))
        .unwrap_or_else(|| match due(run, situation, now) {
            Due::Begin(begin) => Judgement {
                step: Step::Begin(begin),
                reason: Reason::TurnOwed,
            },
            Due::Gathering(at) => Judgement {
                step: Step::Wait { until: Some(at) },
                reason: Reason::NewsGathers,
            },
            Due::Nothing(reason) => Judgement {
                step: Step::Wait { until: None },
                reason,
            },
        })
}

/// The first row: a turn that runs ends once its limit has come, going or stopping, whatever became of its attempts. A turn that no pool has claimed has no limit.
fn over_limit(run: &Run, now: Time) -> Option<Judgement> {
    match &run.turn {
        Turn::Running(running) => {
            running
                .limit()
                .filter(|limit| *limit <= now)
                .map(|_| Judgement {
                    step: Step::End {
                        turn: running.turn,
                        attempt: running.attempt,
                    },
                    reason: Reason::LimitReached,
                })
        }
        Turn::Settled(_) => None,
    }
}

/// The second row: a going turn stops where the card is closed and the turn does not tell a decline, where the program does not hold it, or where a hold of turns stands or its organisation is paused, on an open card or a closed one alike. A stop by a hold has a cause, as [`put_on`] says, one by the organisation's pause has the pause's own line, and any other has none.
fn stop(run: &Run, situation: &Situation) -> Option<Judgement> {
    match &run.turn {
        Turn::Running(running) => match running.phase {
            Phase::Going => {
                let telling = running.occasion == Open::Known(Occasion::Declined);
                let by_a_hold = || {
                    let reason = situation.turns_held()?;
                    Some((reason, put_on(run, &situation.turns_held_by)))
                };
                (situation.closed && !telling)
                    .then_some(Reason::Closed)
                    .or_else(|| situation.held_by_another())
                    .map(|reason| (reason, None))
                    .or_else(by_a_hold)
                    .or_else(|| {
                        situation
                            .organisation_paused()
                            .map(|reason| (reason, situation.organisation_paused))
                    })
                    .map(|(reason, cause)| Judgement {
                        step: Step::Stop {
                            turn: running.turn,
                            attempt: running.attempt,
                            cause,
                        },
                        reason,
                    })
            }
            Phase::Stopping => None,
        },
        Turn::Settled(_) => None,
    }
}

/// Returns the earliest of the lines (of the log) that put each of `tags` on the card of `run`, as the run keeps them, since the hold that came first is the one that stopped its turn. None where the run knows no line of any.
fn put_on(run: &Run, tags: &[TagId]) -> Option<Seq> {
    let lines = tags.iter().filter_map(|tag| run.tagged.get(tag));
    lines.min().copied()
}

/// The third row: a card moves for `begun`, as the board offers that move on it, once a pool has claimed its going turn, so that it waits to start until its turn's first claim.
fn begun(run: &Run, situation: &Situation) -> Option<Judgement> {
    match &run.turn {
        Turn::Running(running) => match running.phase {
            Phase::Going => running
                .first_claim
                .and_then(|_| offered(situation, Why::Begun))
                .map(|step| Judgement {
                    step,
                    reason: Reason::TurnClaimed,
                }),
            Phase::Stopping => None,
        },
        Turn::Settled(_) => None,
    }
}

/// The fourth row: a turn runs, and the card waits for a line (of the log), or for the turn's limit where it has one.
fn running(run: &Run) -> Option<Judgement> {
    match &run.turn {
        Turn::Running(running) => Some(Judgement {
            step: Step::Wait {
                until: running.limit(),
            },
            reason: match running.phase {
                Phase::Going => Reason::TurnGoing,
                Phase::Stopping => Reason::TurnStopping,
            },
        }),
        Turn::Settled(_) => None,
    }
}

/// The fifth row: the last turn was an answering turn, which ended in any way but by a stop, one that the program does not know among them, and its consult stands still: nothing that the turn wrote settled it, so it goes unanswered. One that a stop ended is owed again, and its consult stands until then.
fn unanswered(run: &Run, situation: &Situation) -> Option<Judgement> {
    let consult = situation.consult?;
    match &run.turn {
        Turn::Settled(Some(ended))
            if ended.answers_a_consult() && ended.how != Open::Known(Ending::Stopped) =>
        {
            Some(Judgement {
                step: Step::Unanswered { consult },
                reason: Reason::NoAnswer,
            })
        }
        Turn::Settled(_) | Turn::Running(_) => None,
    }
}

/// The sixth row: the last turn ended in a way that owes a hand-on, as [`HandedOnFor::of`] lists them, and the card was not handed on since. Of an end that the program does not know nothing is guessed: nothing of the turn runs, and nothing else that the program does would make the card due for it, so a person looks at it. An answering turn owes none, however it ended: its consult was answered, or goes unanswered, and the build that asked goes on.
fn hand_on(run: &Run) -> Option<Judgement> {
    match &run.turn {
        Turn::Settled(Some(ended)) => HandedOnFor::of(&ended.how)
            .filter(|_| !run.handed_on && !ended.answers_a_consult())
            .map(|_| Judgement {
                step: Step::HandOn { turn: ended.turn },
                reason: Reason::HandOnOwed,
            }),
        Turn::Settled(None) | Turn::Running(_) => None,
    }
}

/// The seventh row: the platform's move that the card's last yes, no or duplicate link calls for, or its last opened pull or last merge, as the board offers it on the card now. The board's offer says whether the move stands, from the card's role, its holder, its word on the gate, its sign-off, and the decision or link that the move follows, and where it goes; flow says only which line owes which code. So a last merge's move stays owed, and is not made, while the card's sign-off is open. The move owed by a decision's lines is weighed first, though the board offers no move of both at once.
fn owed_move(run: &Run, situation: &Situation) -> Option<Judgement> {
    [run.follows.decided(), run.follows.pulled()]
        .into_iter()
        .flatten()
        .find_map(|follow| offered(situation, follow.why()))
        .map(|step| Judgement {
            step,
            reason: Reason::MoveOwed,
        })
}

/// The eighth row: an open card waits while the program does not hold it, or while a hold of turns stands; a closed card that owes a decline's telling waits too while a hold of turns stands.
fn held(run: &Run, situation: &Situation) -> Option<Judgement> {
    let reason = if situation.closed {
        declining(run, situation).and_then(|_| situation.turns_held())
    } else {
        situation
            .held_by_another()
            .or_else(|| situation.turns_held())
    };
    reason.map(|reason| Judgement {
        step: Step::Wait { until: None },
        reason,
    })
}

/// The ninth row: the run of a closed card that owes no decline's telling is retired.
fn retire(run: &Run, situation: &Situation) -> Option<Judgement> {
    (situation.closed && declining(run, situation).is_none()).then_some(Judgement {
        step: Step::Retire,
        reason: Reason::Closed,
    })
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

/// What the attempts of a card that the store keeps make of its step. The card's log says neither whether its last attempt is known to be gone nor when a claim was last heard of, so its run gives neither, and the step is judged by them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JudgedStep {
    /// The step is taken, as this says: as it was decided, but that a wait ends no later than the claim of an attempt that nothing asked to go would lapse, so that the look there finds whether it was heard of since.
    Taken(Step),
    /// The step begins a turn, and an attempt of the card stands, as one of an earlier turn that ended at its limit does until it is known to be gone: no turn begins, so that two attempts never work on one card.
    AttemptStands,
    /// The step waits for the turn that is going, whose attempt is offered to no pool yet, since the one before it is gone: that attempt is to be offered, and the card waits until `until`.
    NextUnoffered {
        /// When to look again, as the step says.
        until: Option<Time>,
    },
    /// The step waits, and the claim of `attempt` has lapsed: it is to be asked to go, and the card waits until `until`.
    Lapsed {
        /// The attempt.
        attempt: AttemptRef,
        /// When to look again, as the step says.
        until: Option<Time>,
    },
}

/// Returns what `kept`, the attempts that the store keeps of the card of `run`, make of its step `step` at `now`.
#[must_use]
pub fn judge_step(step: Step, run: &Run, kept: &[KeptAttempt], now: Time) -> JudgedStep {
    match step {
        Step::Begin(_) if !kept.is_empty() => JudgedStep::AttemptStands,
        Step::Wait { until } if next_unoffered(run, kept) => JudgedStep::NextUnoffered { until },
        Step::Wait { until } => match lapse(kept) {
            Some((attempt, end)) if end <= now => JudgedStep::Lapsed { attempt, until },
            Some((_, end)) => JudgedStep::Taken(Step::Wait {
                until: Some(until.map_or(end, |until| until.min(end))),
            }),
            None => JudgedStep::Taken(step),
        },
        Step::Begin(_)
        | Step::End {
            turn: _,
            attempt: _,
        }
        | Step::Stop {
            turn: _,
            attempt: _,
            cause: _,
        }
        | Step::Unanswered { consult: _ }
        | Step::HandOn { turn: _ }
        | Step::Move { to: _, why: _ }
        | Step::Retire => JudgedStep::Taken(step),
    }
}

/// Returns whether the turn of `run` is going, its attempt is offered as the log has it, and `kept`, the card's attempts that the store keeps, holds none.
fn next_unoffered(run: &Run, kept: &[KeptAttempt]) -> bool {
    match &run.turn {
        Turn::Running(running) => {
            running.phase == Phase::Going && running.is == LoggedAttempt::Offered && kept.is_empty()
        }
        Turn::Settled(_) => false,
    }
}

/// Returns the attempt of `kept` that a pool holds and nothing asked to go, and when its claim lapses, counted from when it was last heard of.
fn lapse(kept: &[KeptAttempt]) -> Option<(AttemptRef, Time)> {
    kept.iter().find_map(|kept| match kept.is {
        Attempt::Claimed | Attempt::Started => Some((kept.attempt, lapses_at(kept.heard?))),
        Attempt::Offered | Attempt::Leaving => None,
    })
}
