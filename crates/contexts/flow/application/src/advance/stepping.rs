// SPDX-License-Identifier: Apache-2.0
//! The engine takes the step that the flow decides of a card: it moves the card, or offers its turn's attempt, stops the turn, ends it at its limit, says that a consult went unanswered and hands the card on, each with the line that it is, or marks that a claim lapsed, in the unit that locked the card and its attempts and is fenced.

use board_application::{Act, Card, Judging, Store, TurnLine, act, gate, platform_moves_open};
use flow_domain::{
    Attempt, Begin, HandedOnFor, JudgedStep, KeptAttempt, Queued, Run, Running, Slots, Step,
    StopLine, Turn, judge_step, limit_line, start_line, stop_line,
};
use flow_ports::{Attempts, Failure as Flow, OfferTo};
use wire::Time;
use wire::board::{
    ActorId, CardId, ConsultId, ConsultUnanswered, PlatformCommand, Seq, UnansweredWhy, Why,
};
use wire::flow::{AttemptNumber, AttemptRef, CardHandedOn, Ending, TurnNumber};
use wire::log::Entry;
use wire::object::Id;

use super::ordering::{Offered, work_order};
use super::{Advanced, Turned, Unable, unwritten};
use crate::{AfterStop, EngineParts, Failure, Offering, offer, stop};

/// A card whose step the engine takes, as its unit locked it and read it: `card` as the unit's last act left it, its `run`, and the attempts of it that the store keeps, `kept`; at the unit's time, `at`, under the policy of `judging`.
pub(super) struct Stepping<'a, B, F, T, E, A, S> {
    /// The engine's parts in the card's organisation.
    pub(super) parts: &'a EngineParts<B, F, T, E, A, S>,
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

/// What makes a card due again, as the step that was decided of it leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Due {
    /// This time, or no time where none.
    At(Option<Time>),
    /// A pool of the card's organisation, which the offer of its turn's attempt found none of; or this time before, where there is one.
    WithPool(Option<Time>),
    /// The resuming of the card's organisation, whose pause kept back the beginning of its turn.
    WithResume,
}

impl Due {
    /// Returns what makes a card due again the beginning of whose turn `why` held back.
    const fn unbegun(why: Unable) -> Self {
        match why {
            Unable::NoPool => Self::WithPool(None),
            Unable::Paused => Self::WithResume,
            Unable::AttemptStands => Self::At(None),
        }
    }

    /// Returns what makes a card due again the next attempt of whose turn went nowhere for `why` at `at`, and which is due at `until` whatever becomes of that: at once for a pause, whose next look stops the turn.
    const fn unoffered(why: Unable, until: Option<Time>, at: Time) -> Self {
        match why {
            Unable::NoPool => Self::WithPool(until),
            Unable::Paused => Self::At(Some(at)),
            Unable::AttemptStands => Self::At(until),
        }
    }

    /// Returns the time at which this makes a card due again, whatever becomes of a pool or of a pause: no time where none.
    pub(super) const fn time(self) -> Option<Time> {
        match self {
            Self::At(due) | Self::WithPool(due) => due,
            Self::WithResume => None,
        }
    }

    /// Keeps in `unit`, at its time `at`, that this makes `card` due again, in the place of what did.
    ///
    /// # Errors
    ///
    /// The store's failure.
    pub(super) async fn keep<F: flow_ports::Store>(
        self,
        flow: &F,
        unit: F::Unit,
        card: CardId,
        at: Time,
    ) -> Result<F::Unit, Flow> {
        match self {
            Self::At(due) => flow.keep_due(unit, card, due).await,
            Self::WithPool(due) => flow.await_pool(unit, card, at, due).await,
            Self::WithResume => flow.await_resume(unit, card, at).await,
        }
    }
}

impl<B: Store, F, T: Attempts<Unit = B::Unit>, E, A, S> Stepping<'_, B, F, T, E, A, S> {
    /// Takes `step` in `unit`, and returns the unit, what makes the card due again and what was done.
    ///
    /// The step is judged first by the attempts of the card that the store keeps, as [`judge_step`] says.
    ///
    /// # Errors
    ///
    /// [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Board`] and [`Failure::Flow`] where a store fails, or where the log and the store tell of the card's turn what cannot stand together; and [`Failure::Refused`] where the board refuses what it is given.
    pub(super) async fn take(
        &self,
        unit: B::Unit,
        step: Step,
    ) -> Result<(B::Unit, Due, Advanced), Failure> {
        let step = match judge_step(step, self.run, self.kept, self.at) {
            JudgedStep::Taken(step) => step,
            JudgedStep::AttemptStands => {
                let why = Unable::AttemptStands;
                return Ok((unit, Due::At(None), Advanced::Left { step, why }));
            }
            JudgedStep::NextUnoffered { until } => return self.next(unit, until).await,
            JudgedStep::Lapsed { attempt, until } => {
                return self.lapsed(unit, attempt, until).await;
            }
        };
        let (unit, advanced) = match step {
            Step::Move { to, why } => {
                let command = PlatformCommand::Move { to, why };
                let unit = self.moved(unit, self.card, command).await?;
                (unit, Advanced::Moved { to, why })
            }
            Step::Wait { until } => return Ok((unit, Due::At(until), Advanced::Waits { until })),
            Step::Retire => (unit, Advanced::Retired),
            Step::Begin(begin) => return self.begin(unit, begin).await,
            Step::Stop {
                turn: _,
                attempt: _,
                cause,
            } => self.stop(unit, cause).await?,
            Step::End {
                turn: _,
                attempt: _,
            } => self.end(unit).await?,
            Step::Unanswered { consult } => {
                let why = UnansweredWhy::TurnEnded;
                self.unanswered(unit, consult, why).await?
            }
            Step::HandOn { turn } => self.hand_on(unit, turn).await?,
        };
        Ok((unit, Due::At(None), advanced))
    }

    /// Begins the turn `begin`: offers its first attempt, and writes its start. It is left where the offer goes nowhere. The investigation of a consult is not begun where the pool that its offer goes to has no slot for one: no claim would ever take it, so the consult goes unanswered instead, and the build that asked goes on.
    async fn begin(
        &self,
        unit: B::Unit,
        begin: Begin,
    ) -> Result<(B::Unit, Due, Advanced), Failure> {
        let (unit, pool) = self.pool(unit).await?;
        let (pool, slots) = match pool {
            Ok(found) => found,
            Err(why) => {
                let step = Step::Begin(begin);
                return Ok((unit, Due::unbegun(why), Advanced::Left { step, why }));
            }
        };
        let consult = self.card.standing_consult();
        if let Some(consult) = consult.filter(|_| begin.finds_no_slot(slots)) {
            let why = UnansweredWhy::NoSlot;
            let (unit, unanswered) = self.unanswered(unit, consult, why).await?;
            return Ok((unit, Due::At(None), unanswered));
        }
        let attempt = self.named(begin.turn, AttemptNumber::FIRST);
        let asked = self
            .run
            .asked(begin.session, &begin.occasion.into(), self.at);
        let offered = Offered::first(attempt, &begin, asked);
        let unit = self.offer(unit, pool, offered).await?;
        let may_read = self.judging.may_read.of(begin.kind);
        let line = TurnLine::Started(start_line(&begin, may_read));
        let (unit, _) = self.told(unit, line).await?;
        let turned = Advanced::Turned(Turned::Began(attempt));
        Ok((unit, Due::At(None), turned))
    }

    /// Offers the attempt that the turn that runs goes on with, since the one before it is gone. No line says so: the loss before it does. The card waits until `until`, which is returned too, though the offer finds no pool. Where a pause keeps the offer back, the card is due at once instead: the pause came after the step was judged, which read none, so the next look stops the turn by it, or offers the attempt where the organisation was resumed by then.
    async fn next(
        &self,
        unit: B::Unit,
        until: Option<Time>,
    ) -> Result<(B::Unit, Due, Advanced), Failure> {
        let running = self.running()?;
        let attempt = self.named(running.turn, running.attempt);
        let session = self.run.sessions.get(&running.session);
        let kind = session.ok_or_else(apart)?.kind.clone();
        let offered = Offered::next(attempt, running, kind, self.at);
        let (unit, pool) = self.pool(unit).await?;
        let pool = match pool {
            Ok((pool, _)) => pool,
            Err(why) => {
                let due = Due::unoffered(why, until, self.at);
                let until = due.time();
                return Ok((unit, due, Advanced::Waits { until }));
            }
        };
        let unit = self.offer(unit, pool, offered).await?;
        let offered = Advanced::Turned(Turned::Offered(attempt));
        Ok((unit, Due::At(until), offered))
    }

    /// Marks that the claim of `attempt` lapsed, which asks the attempt to go. No line says that: its loss does, once it is known to be gone. The card waits until `until`, which is returned too.
    async fn lapsed(
        &self,
        unit: B::Unit,
        attempt: AttemptRef,
        until: Option<Time>,
    ) -> Result<(B::Unit, Due, Advanced), Failure> {
        let attempts = &self.parts.attempts;
        let kept = attempts.keep_lapsed(unit, attempt.card, attempt.turn, self.at);
        let unit = kept.await.map_err(Failure::Flow)?;
        let lapsed = Advanced::Turned(Turned::Lapsed(attempt));
        Ok((unit, Due::At(until), lapsed))
    }

    /// Returns the pool that an offer (of an attempt) goes to as `unit` reads it, with its slots, or why it goes nowhere.
    async fn pool(&self, unit: B::Unit) -> Result<(B::Unit, Result<(Id, Slots), Unable>), Failure> {
        let to = self.parts.attempts.offer_to(unit).await;
        let (unit, to) = to.map_err(Failure::Flow)?;
        let pool = match to {
            OfferTo::Pool { id, slots } => Ok((id, slots)),
            OfferTo::Paused => Err(Unable::Paused),
            OfferTo::NoPool => Err(Unable::NoPool),
        };
        Ok((unit, pool))
    }

    /// Offers `offered` to `pool` in `unit`, ordered by the card's priority and by when its turn asked.
    async fn offer(&self, unit: B::Unit, pool: Id, offered: Offered) -> Result<B::Unit, Failure> {
        let EngineParts {
            board,
            flow: _,
            attempts,
            effects: _,
            access: _,
            landing: _,
            exchange: _,
            organisation,
            actor: _,
            signatures: _,
        } = self.parts;
        let org = organisation.clone();
        let queued = Queued {
            priority: self.card.priority,
            asked: offered.asked,
        };
        let order = work_order(org, pool, self.card, self.judging, offered, self.at);
        match offer(board, attempts, unit, &order, queued).await? {
            Offering::Offered(unit) => Ok(unit),
            // The unit found no attempt of the card under its lock, so another unit's is kept meanwhile: the next look finds it.
            Offering::Stands => Err(Failure::Flow(Flow::Busy)),
        }
    }

    /// Stops the turn that runs, as its attempt is kept: an offer that no pool claimed is withdrawn, and its turn ends, stopped; a claimed attempt is asked to go, and its turn is stopping until it is gone, by the line that names `cause` as what led to it. An attempt that is kept nowhere is not offered yet, so nothing runs, and its turn ends likewise. An attempt that a report found stopped by the organisation's pause was asked to go then, and stays so since that time.
    async fn stop(
        &self,
        unit: B::Unit,
        cause: Option<Seq>,
    ) -> Result<(B::Unit, Advanced), Failure> {
        let running = self.running()?;
        let attempt = self.named(running.turn, running.attempt);
        let kept = self.kept_of(running);
        let unoffered = KeptAttempt {
            attempt,
            is: Attempt::Offered,
            heard: None,
            stopped: None,
            spent: None,
        };
        let line = stop_line(running, kept.unwrap_or(&unoffered)).ok_or_else(apart)?;
        let unit = self.asked_to_go(unit, kept).await?;
        let (line, turned) = match line {
            StopLine::Stopping(line) => (
                TurnLine::Stopping { line, cause },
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

    /// Ends the turn that runs at its limit, whatever became of its attempts: one that is kept is withdrawn, or asked to go. What the last had spent by its last report is counted, and what it spends from then on is not.
    async fn end(&self, unit: B::Unit) -> Result<(B::Unit, Advanced), Failure> {
        let running = self.running()?;
        let kept = self.kept_of(running);
        let unit = self.asked_to_go(unit, kept).await?;
        let spend = kept.and_then(KeptAttempt::spend);
        let line = TurnLine::Ended(limit_line(running, spend));
        let (unit, _) = self.told(unit, line).await?;
        let ended = Turned::Ended(
            self.named(running.turn, running.attempt),
            Ending::OverDeadline,
        );
        Ok((unit, Advanced::Turned(ended)))
    }

    /// Says that `consult`, which stands on the card, went unanswered, for `why`: the line settles it, and owes the card the build that goes on without an answer.
    async fn unanswered(
        &self,
        unit: B::Unit,
        consult: ConsultId,
        why: UnansweredWhy,
    ) -> Result<(B::Unit, Advanced), Failure> {
        let line = TurnLine::Unanswered(ConsultUnanswered {
            consult,
            why: why.into(),
        });
        let (unit, _) = self.told(unit, line).await?;
        Ok((unit, Advanced::Turned(Turned::Unanswered(consult))))
    }

    /// Hands the card on, as the end of `turn` owes: writes the line, with what ended the turn, and then makes the platform's move for it where the board offers it on the card, since no later step sends that move.
    async fn hand_on(
        &self,
        unit: B::Unit,
        turn: TurnNumber,
    ) -> Result<(B::Unit, Advanced), Failure> {
        let on = match &self.run.turn {
            Turn::Settled(Some(ended)) => HandedOnFor::of(&ended.how).ok_or_else(apart)?,
            Turn::Settled(None) | Turn::Running(_) => return Err(apart()),
        };
        let line = TurnLine::HandedOn(CardHandedOn {
            reason: on.says().to_owned(),
        });
        let (unit, card) = self.told(unit, line).await?;
        let handed_on = Advanced::Turned(Turned::HandedOn(turn));
        let Some(card) = card else {
            return Ok((unit, handed_on));
        };
        let handing = gate(&card, self.judging)
            .into_iter()
            .flat_map(|gate| platform_moves_open(&card, gate))
            .find(|command| {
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

/// Returns the failure of a card whose log, whose step and whose kept attempts tell of its turn what cannot stand together, so that the engine guesses at none.
fn apart() -> Failure {
    Failure::Flow(Flow::Corrupt(
        "What the card's log and the store tell of its turn does not stand together.".to_owned(),
    ))
}
