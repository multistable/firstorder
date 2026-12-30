// SPDX-License-Identifier: Apache-2.0
//! The engine takes the step that the flow decides of a card: it moves the card, or offers its turn's attempt, stops the turn, ends it at its limit and hands the card on, each with the line that it is, or marks that a claim lapsed, in the unit that locked the card and its attempts and is fenced.

use board_application::{Act, Card, Judging, Store, TurnLine, act, platform_moves_open};
use flow_domain::{
    Attempt, Begin, KeptAttempt, LoggedAttempt, Phase, Run, Running, Step, StopLine, Turn,
    lapses_at, limit_line, start_line, stop_line,
};
use flow_ports::{Attempts, Failure as Flow, OfferTo};
use wire::board::{ActorId, PlatformCommand, Why};
use wire::flow::{AttemptNumber, AttemptRef, CardHandedOn, Ending, TurnNumber};
use wire::log::Entry;
use wire::{Open, Time};

use super::ordering::{Offered, work_order};
use super::{Advanced, Turned, Unable, unwritten};
use crate::{AfterStop, EngineParts, Failure, Offering, offer, stop};

/// The reason that a card is handed on with where its last turn was lost.
const LOST: &str = "The card's last turn was lost: its attempts failed too many times.";

/// The reason that a card is handed on with where its last turn reached its limit.
const OVER_DEADLINE: &str = "The card's last turn ran to its time limit and was ended.";

/// The reason that a card is handed on with where its last turn failed.
const FAILED: &str = "The card's last turn failed: it could not go on with its work.";

/// The reason that a card is handed on with where its last turn had no step left.
const OUT_OF_STEPS: &str = "The card's last turn took every step that it may take, and ended.";

/// The reason that a card is handed on with where its last turn had no money left.
const OUT_OF_MONEY: &str = "The card's last turn spent all that it may spend, and ended.";

/// The reason that a card is handed on with where its last turn ended in a way that a newer program wrote.
const NOT_KNOWN: &str = "The card's last turn ended in a way that this program does not know.";

/// A card whose step the engine takes, as its unit locked it and read it: `card` as the unit's last act left it, its `run`, and the attempts of it that the store keeps, `kept`; at the unit's time, `at`, under the policy of `judging`.
pub(super) struct Stepping<'a, B, F, T, A> {
    /// The engine's parts in the card's organisation.
    pub(super) parts: &'a EngineParts<B, F, T, A>,
    /// The policy in force.
    pub(super) judging: &'a Judging,
    /// The card.
    pub(super) card: &'a Card,
    /// Its run, with every line of its log folded.
    pub(super) run: &'a Run,
    /// Its attempts that the store keeps, locked.
    pub(super) kept: &'a [KeptAttempt],
    /// The unit's time.
    pub(super) at: Time,
}

impl<B: Store, F, T: Attempts<Unit = B::Unit>, A> Stepping<'_, B, F, T, A> {
    /// Takes `step` in `unit`, and returns the unit, when the card is next due, given `read`, the time for its read, and what was done.
    ///
    /// # Errors
    ///
    /// [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Board`] and [`Failure::Flow`] where a store fails, or where the log and the store tell of the card's turn what cannot stand together; and [`Failure::Refused`] where the board refuses what it is given.
    pub(super) async fn take(
        &self,
        unit: B::Unit,
        step: Step,
        read: Option<Time>,
    ) -> Result<(B::Unit, Option<Time>, Advanced), Failure> {
        let (unit, advanced) = match step {
            Step::Move { to, why } => {
                let command = PlatformCommand::Move { to, why };
                let unit = self.moved(unit, self.card, command).await?;
                (unit, Advanced::Moved { to, why })
            }
            Step::Wait { until } => {
                let (unit, until, advanced) = self.wait(unit, until).await?;
                return Ok((unit, earliest(until, read), advanced));
            }
            Step::Retire => return Ok((unit, None, Advanced::Retired)),
            Step::Begin(begin) => self.begin(unit, begin).await?,
            Step::Stop {
                turn: _,
                attempt: _,
            } => self.stop(unit).await?,
            Step::End {
                turn: _,
                attempt: _,
            } => self.end(unit).await?,
            Step::HandOn { turn } => self.hand_on(unit, turn).await?,
        };
        Ok((unit, read, advanced))
    }

    /// Begins the turn `begin`: offers its first attempt, and writes its start. It is left where an attempt of the card stands, as one of an earlier turn that ended at its limit does until it is known to be gone, so that two never work on one card; and where the offer goes nowhere.
    async fn begin(&self, unit: B::Unit, begin: Begin) -> Result<(B::Unit, Advanced), Failure> {
        let left = |why| Advanced::Left {
            step: Step::Begin(begin),
            why,
        };
        if !self.kept.is_empty() {
            return Ok((unit, left(Unable::AttemptStands)));
        }
        let attempt = self.named(begin.turn, AttemptNumber::FIRST);
        let offered = Offered::first(attempt, &begin);
        let unit = match self.offer(unit, offered).await? {
            (unit, None) => unit,
            (unit, Some(why)) => return Ok((unit, left(why))),
        };
        let line = TurnLine::Started(start_line(&begin));
        let (unit, _) = self.told(unit, line).await?;
        Ok((unit, Advanced::Turned(Turned::Began(attempt))))
    }

    /// Waits until `until`, or until a claim of the card's lapses, as [`Stepping::lapses`] says; and, where the turn that runs goes on with an attempt that is not offered yet, since the one before it is gone, offers that one. No line says so: the loss before it does. Where the offer goes nowhere, the card waits as its step says. It returns until when the card waits too.
    async fn wait(
        &self,
        unit: B::Unit,
        until: Option<Time>,
    ) -> Result<(B::Unit, Option<Time>, Advanced), Failure> {
        let Some(running) = self.owes_an_offer() else {
            return self.lapses(unit, until).await;
        };
        let attempt = self.named(running.turn, running.attempt);
        let session = self.run.sessions.get(&running.session);
        let kind = session.ok_or_else(apart)?.kind.clone();
        let offered = Offered::next(attempt, running, kind, self.at);
        Ok(match self.offer(unit, offered).await? {
            (unit, None) => (unit, until, Advanced::Turned(Turned::Offered(attempt))),
            (unit, Some(_)) => (unit, until, Advanced::Waits { until }),
        })
    }

    /// Looks at the claim of the card's attempt that nothing asked to go, where a pool holds one: the card waits until it lapses, counted from when it was last heard of, or until `until` where that is sooner, so that each look finds a claim that was heard of since and waits on; and one that has lapsed is marked so, which asks its attempt to go. No line says that: its loss does, once it is known to be gone.
    async fn lapses(
        &self,
        unit: B::Unit,
        until: Option<Time>,
    ) -> Result<(B::Unit, Option<Time>, Advanced), Failure> {
        let claimed = self.kept.iter().find_map(|kept| match kept.is {
            Attempt::Claimed | Attempt::Started => Some((kept.attempt, lapses_at(kept.heard?))),
            Attempt::Offered | Attempt::Leaving => None,
        });
        let until = match claimed {
            Some((attempt, end)) if end <= self.at => {
                let attempts = &self.parts.attempts;
                let kept = attempts.keep_lapsed(unit, attempt.card, attempt.turn, self.at);
                let unit = kept.await.map_err(Failure::Flow)?;
                return Ok((unit, until, Advanced::Turned(Turned::Lapsed(attempt))));
            }
            Some((_, end)) => earliest(Some(end), until),
            None => until,
        };
        Ok((unit, until, Advanced::Waits { until }))
    }

    /// Returns the turn that runs, where it is going, its attempt is offered as the log has it, and no attempt of the card is kept.
    fn owes_an_offer(&self) -> Option<&Running> {
        match &self.run.turn {
            Turn::Running(running) => (running.phase == Phase::Going
                && running.is == LoggedAttempt::Offered
                && self.kept.is_empty())
            .then_some(running),
            Turn::Settled(_) => None,
        }
    }

    /// Offers `offered` in `unit`, where an offer (of an attempt) goes; or returns why it goes nowhere, and writes nothing.
    async fn offer(
        &self,
        unit: B::Unit,
        offered: Offered,
    ) -> Result<(B::Unit, Option<Unable>), Failure> {
        let EngineParts {
            board,
            flow: _,
            attempts,
            access: _,
            landing: _,
            organisation,
            actor: _,
        } = self.parts;
        let to = attempts.offer_to(unit).await;
        let (unit, to) = to.map_err(Failure::Flow)?;
        let pool = match to {
            OfferTo::Pool(pool) => pool,
            OfferTo::Paused => return Ok((unit, Some(Unable::Paused))),
            OfferTo::NoPool => return Ok((unit, Some(Unable::NoPool))),
        };
        let org = organisation.clone();
        let order = work_order(org, pool, self.card, self.judging, offered, self.at);
        match offer(board, attempts, unit, &order).await? {
            Offering::Offered(unit) => Ok((unit, None)),
            // The unit found no attempt of the card under its lock, so another unit's is kept meanwhile: the next look finds it.
            Offering::Stands => Err(Failure::Flow(Flow::Busy)),
        }
    }

    /// Stops the turn that runs, as its attempt is kept: an offer that no pool claimed is withdrawn, and its turn ends, stopped; a claimed attempt is asked to go, and its turn is stopping until it is gone. An attempt that is kept nowhere is not offered yet, so nothing runs, and its turn ends likewise.
    async fn stop(&self, unit: B::Unit) -> Result<(B::Unit, Advanced), Failure> {
        let running = self.running()?;
        let attempt = self.named(running.turn, running.attempt);
        let kept = self.kept_of(running);
        let unoffered = KeptAttempt {
            attempt,
            is: Attempt::Offered,
            heard: None,
            stopped: None,
        };
        let line = stop_line(running, kept.unwrap_or(&unoffered)).ok_or_else(apart)?;
        let unit = self.asked_to_go(unit, kept).await?;
        let (line, turned) = match line {
            StopLine::Stopping(line) => (
                TurnLine::Stopping { line, cause: None },
                Turned::Stopping(attempt),
            ),
            StopLine::Ended(line) => (
                TurnLine::Ended(line),
                Turned::Ended(attempt, Ending::Stopped),
            ),
        };
        let (unit, _) = self.told(unit, line).await?;
        Ok((unit, Advanced::Turned(turned)))
    }

    /// Ends the turn that runs at its limit, whatever became of its attempts: one that is kept is withdrawn, or asked to go. What the last had spent is not known.
    async fn end(&self, unit: B::Unit) -> Result<(B::Unit, Advanced), Failure> {
        let running = self.running()?;
        let unit = self.asked_to_go(unit, self.kept_of(running)).await?;
        let line = TurnLine::Ended(limit_line(running, None));
        let (unit, _) = self.told(unit, line).await?;
        let ended = Turned::Ended(
            self.named(running.turn, running.attempt),
            Ending::OverDeadline,
        );
        Ok((unit, Advanced::Turned(ended)))
    }

    /// Hands the card on, as the end of `turn` owes: writes the line, and then makes the platform's move for it where the board offers it on the card, since no later step sends that move.
    async fn hand_on(
        &self,
        unit: B::Unit,
        turn: TurnNumber,
    ) -> Result<(B::Unit, Advanced), Failure> {
        let reason = match &self.run.turn {
            Turn::Settled(Some(ended)) => match &ended.how {
                Open::Known(Ending::Lost) => LOST,
                Open::Known(Ending::OverDeadline) => OVER_DEADLINE,
                Open::Known(Ending::Failed) => FAILED,
                Open::Known(Ending::OutOfSteps) => OUT_OF_STEPS,
                Open::Known(Ending::OutOfMoney) => OUT_OF_MONEY,
                Open::Unknown(_) => NOT_KNOWN,
                Open::Known(Ending::Stopped | Ending::Completed) => return Err(apart()),
            },
            Turn::Settled(None) | Turn::Running(_) => return Err(apart()),
        };
        let line = TurnLine::HandedOn(CardHandedOn {
            reason: reason.to_owned(),
        });
        let (unit, card) = self.told(unit, line).await?;
        let handed_on = Advanced::Turned(Turned::HandedOn(turn));
        let Some(card) = card else {
            return Ok((unit, handed_on));
        };
        let handing = platform_moves_open(&card).into_iter().find(|command| {
            let PlatformCommand::Move { to: _, why } = command;
            *why == Why::HandedOn
        });
        let unit = match handing {
            Some(command) => self.moved(unit, &card, command).await?,
            None => unit,
        };
        Ok((unit, handed_on))
    }

    /// Withdraws `kept`, or asks it to go, as [`stop`] does, where an attempt is kept.
    async fn asked_to_go(
        &self,
        unit: B::Unit,
        kept: Option<&KeptAttempt>,
    ) -> Result<B::Unit, Failure> {
        let Some(kept) = kept else {
            return Ok(unit);
        };
        let stopped = stop(&self.parts.board, &self.parts.attempts, unit, kept).await?;
        Ok(match stopped {
            AfterStop::Withdrawn(unit) | AfterStop::Leaving(unit, _) => unit,
        })
    }

    /// Returns the turn that runs, which the step that is taken names.
    fn running(&self) -> Result<&Running, Failure> {
        match &self.run.turn {
            Turn::Running(running) => Ok(running),
            Turn::Settled(_) => Err(apart()),
        }
    }

    /// Returns the attempt of `running` that the store keeps, where it keeps one.
    fn kept_of(&self, running: &Running) -> Option<&KeptAttempt> {
        let mut kept = self.kept.iter();
        kept.find(|kept| kept.attempt.turn == running.turn)
    }

    /// Returns what names the attempt `attempt` of the card's turn `turn`.
    const fn named(&self, turn: TurnNumber, attempt: AttemptNumber) -> AttemptRef {
        AttemptRef {
            card: self.card.id,
            turn,
            attempt,
        }
    }

    /// Writes `line` on the card in `unit`, as [`told`] does.
    async fn told(
        &self,
        unit: B::Unit,
        line: TurnLine,
    ) -> Result<(B::Unit, Option<Card>), Failure> {
        let (board, actor) = (&self.parts.board, self.parts.actor);
        let (unit, card, _) = told(board, unit, self.judging, actor, self.card, line).await?;
        Ok((unit, card))
    }

    /// Moves `card` in `unit`, as [`moved`] does.
    async fn moved(
        &self,
        unit: B::Unit,
        card: &Card,
        command: PlatformCommand,
    ) -> Result<B::Unit, Failure> {
        let (board, actor) = (&self.parts.board, self.parts.actor);
        moved(board, unit, self.judging, actor, card, command).await
    }
}

/// Writes `line` on `card` in `unit`, by the platform's actor `platform`, and returns the unit with the card as the line left it and the lines as they are kept.
///
/// # Errors
///
/// [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Board`] where the store fails; [`Failure::Refused`] where the board refuses the line, which it does with none of a turn's.
pub(super) async fn told<B: Store>(
    board: &B,
    unit: B::Unit,
    judging: &Judging,
    platform: ActorId,
    card: &Card,
    line: TurnLine,
) -> Result<(B::Unit, Option<Card>, Vec<Entry>), Failure> {
    let turn = Act::Turn {
        card,
        lines: &[line],
        actor: platform,
    };
    let (unit, acted) = act(board, unit, judging, turn).await.map_err(unwritten)?;
    let acted = acted.map_err(Failure::Refused)?;
    Ok((unit, acted.card, acted.entries))
}

/// Sends `command`, a move of the platform's that the board offers on `card`, in `unit`, by the platform's actor `platform`.
///
/// # Errors
///
/// As [`told`] fails, and [`Failure::Refused`] where the board refuses the move, which it cannot while its offer holds.
pub(super) async fn moved<B: Store>(
    board: &B,
    unit: B::Unit,
    judging: &Judging,
    platform: ActorId,
    card: &Card,
    command: PlatformCommand,
) -> Result<B::Unit, Failure> {
    let moving = Act::Platform {
        card,
        command,
        actor: platform,
    };
    let (unit, acted) = act(board, unit, judging, moving).await.map_err(unwritten)?;
    acted.map_err(Failure::Refused)?;
    Ok(unit)
}

/// Returns the earlier of `one` and `other`, either where the other is none.
fn earliest(one: Option<Time>, other: Option<Time>) -> Option<Time> {
    match (one, other) {
        (Some(one), Some(other)) => Some(one.min(other)),
        (one, None) => one,
        (None, other) => other,
    }
}

/// Returns the failure of a card whose log, whose step and whose kept attempts tell of its turn what cannot stand together, so that the engine guesses at none.
fn apart() -> Failure {
    Failure::Flow(Flow::Corrupt(
        "What the card's log and the store tell of its turn does not stand together.".to_owned(),
    ))
}
