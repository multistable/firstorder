// SPDX-License-Identifier: Apache-2.0
//! A card's walk as its lines show it: which step a line of the log says, and which line fails the walk. It asks no server and reads no clock, so that a step passes by its line alone.

use serde::Deserialize;
use serde_json::Value;
use wire::board::{CardId, Seq};
use wire::flow::{AttemptNumber, Ending, TurnEnded, TurnNumber};
use wire::log::Event;
use wire::object::Id;
use wire::{Open, Step, Time, Walked};

use super::failure::Failure;
use super::waits::PLAYED;

/// What the walk reads of a line beside what happened.
#[derive(Deserialize)]
struct Stamp {
    /// The line's number.
    seq: Seq,
    /// The card that it is of.
    card: CardId,
    /// When it was written, by the database's clock.
    at: Time,
}

/// The walk of one card, as far as its lines have shown it.
pub(super) struct Walk {
    /// The card.
    card: CardId,
    /// The pool that is to claim the turn's attempt.
    pool: Id,
    /// The number of each line that the server answered that a command of this walk wrote: the create's, and then the close's.
    wrote: Vec<Seq>,
    /// When the card was created, once its line is seen.
    created: Option<Time>,
    /// Each step seen, in the order of their lines.
    steps: Vec<Walked>,
}

impl Walk {
    /// Returns the walk of `card`, whose turn `pool` is to claim, before any step.
    pub(super) const fn new(card: CardId, pool: Id) -> Self {
        Self {
            card,
            pool,
            wrote: Vec::new(),
            created: None,
            steps: Vec::new(),
        }
    }

    /// Returns the card that is walked.
    pub(super) const fn card(&self) -> CardId {
        self.card
    }

    /// Notes that a command of this walk wrote the lines `seqs`, so that a creation or a close of the card by anyone else passes no step.
    pub(super) fn wrote(&mut self, seqs: &[Seq]) {
        self.wrote.extend(seqs);
    }

    /// Returns the first of `steps` that no line has shown; none where each was.
    pub(super) fn awaited(&self, steps: &[Step]) -> Option<Step> {
        steps.iter().copied().find(|step| !self.has(*step))
    }

    /// Whether a line has shown `step`.
    fn has(&self, step: Step) -> bool {
        self.steps.iter().any(|walked| walked.step == step)
    }

    /// Returns each step seen, in the order that they are waited for, which their lines need not have: a runner may be heard to run an attempt before its claim is written.
    pub(super) fn seen(&self) -> Vec<Walked> {
        let of = |step| self.steps.iter().find(|walked| walked.step == step);
        let order = PLAYED.into_iter().chain([Step::Closed]);
        order.filter_map(of).copied().collect()
    }

    /// Reads `line`, one of the feed as the server wrote it, and returns the step that it shows; none where it shows none, as a line of another card, of another turn or attempt than the first, of a kind that this program does not know, or one that gives no time.
    ///
    /// # Errors
    ///
    /// Why the walk fails by this line.
    pub(super) fn judge(&mut self, line: &Value) -> Result<Option<Walked>, Failure> {
        let (Ok(stamp), Ok(event)) = (Stamp::deserialize(line), Event::deserialize(line)) else {
            return Ok(None);
        };
        if stamp.card != self.card {
            return Ok(None);
        }
        let Some(step) = self
            .step(stamp.seq, &event)?
            .filter(|step| !self.has(*step))
        else {
            return Ok(None);
        };
        if step == Step::Created {
            self.created = Some(stamp.at);
        }
        let Some(created) = self.created else {
            return Ok(None);
        };
        let walked = Walked {
            step,
            seq: stamp.seq,
            after_ms: stamp.at.milliseconds_since(created),
        };
        self.steps.push(walked);
        Ok(Some(walked))
    }

    /// Returns the step that `event`, the line `seq` of the walk's card, shows; none where it shows none.
    ///
    /// # Errors
    ///
    /// Why the walk fails by it: a claim by another pool, a loss of the attempt, or an end that is no scripted turn's.
    fn step(&self, seq: Seq, event: &Event) -> Result<Option<Step>, Failure> {
        let ours = self.wrote.contains(&seq);
        let first = |turn, attempt| turn == TurnNumber::FIRST && attempt == AttemptNumber::FIRST;
        if let Event::CardCreated(_) = event {
            return Ok(ours.then_some(Step::Created));
        }
        if let Event::TurnStarted(started) = event {
            return Ok((started.turn == TurnNumber::FIRST).then_some(Step::Begun));
        }
        if let Event::AttemptClaimed(claimed) = event
            && first(claimed.turn, claimed.attempt)
        {
            if claimed.pool != self.pool {
                return Err(Failure::OtherPool(claimed.pool.clone()));
            }
            return Ok(Some(Step::Claimed));
        }
        if let Event::AttemptStarted(started) = event {
            return Ok(first(started.turn, started.attempt).then_some(Step::Started));
        }
        if let Event::AttemptLost(lost) = event
            && first(lost.turn, lost.attempt)
        {
            return Err(Failure::Lost(lost.how.clone()));
        }
        if let Event::TurnEnded(ended) = event
            && first(ended.turn, ended.attempt)
        {
            return as_scripted(ended).map(|()| Some(Step::Ended));
        }
        if let Event::CardClosed(_) = event {
            return Ok(ours.then_some(Step::Closed));
        }
        Ok(None)
    }
}

/// Holds `ended`, the end of a turn, to how a scripted turn ends: its work done, and nothing spent.
///
/// # Errors
///
/// How it ended otherwise, or what it spent.
fn as_scripted(ended: &TurnEnded) -> Result<(), Failure> {
    if ended.how != Open::Known(Ending::Completed) {
        return Err(Failure::EndedOtherwise(ended.how.clone()));
    }
    let spent = ended.spend.usd_micros;
    if i64::from(spent) != 0 {
        return Err(Failure::Spent(spent));
    }
    Ok(())
}
