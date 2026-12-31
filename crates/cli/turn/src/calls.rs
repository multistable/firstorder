// SPDX-License-Identifier: Apache-2.0
//! The two calls of a turn, its report and its end, each made again until the server takes it, and the waits between them, which its limit and a request to end cut short.

use std::time::Duration;

use client::{Client, Stop};
use wire::board::CardId;
use wire::flow::{
    AttemptToken, Doing, EndCall, ReportAnswer, ReportCall, Spend, ToldEnding, TurnNumber,
    UsdMicros,
};
use wire::{Class, Code, Time};

use crate::{Given, Moment, Outside, Waited};

/// How long the turn goes on calling a server that takes none of its calls, counted from the last one that it took: less than the 15 minutes after which the claim of an attempt that is not heard of lapses. What lets the turn's next attempt begin is the word that this one is gone, and no time.
const PATIENCE: Duration = Duration::from_mins(10);

/// How long a turn that waits goes without a report, counted from the last one that was answered: half of the minute within which the server is to hear of a turn.
const QUIET: Duration = Duration::from_secs(30);

/// The rest after the first try of a call. Each one after it is twice as long.
const FIRST_REST: Duration = Duration::from_secs(1);

/// The longest rest between two tries of one call.
const LONGEST_REST: Duration = Duration::from_secs(30);

/// Why a turn goes no further in its script.
pub(crate) enum Halt {
    /// It ends now, in this way.
    Ends(ToldEnding),
    /// It ends now as failed: the server hears it, and does not take the words of its report, for this reason.
    Untaken(Box<Stop>),
    /// It can tell the server nothing more, its end neither: the refusal that says why, or the last one of the tries that it gave up.
    Unheard(Box<Stop>),
}

impl From<Box<Stop>> for Halt {
    fn from(why: Box<Stop>) -> Self {
        Self::Unheard(why)
    }
}

/// The calls of one turn, made by the token that its attempt was last given.
pub(crate) struct Calls<'a, O: Outside> {
    /// What stands outside the turn.
    outside: &'a O,
    /// The turn's card.
    card: CardId,
    /// The turn.
    turn: TurnNumber,
    /// When the turn's limit is reached, by the machine's clock.
    limit: Time,
    /// When the server last took a call of the turn; before it took any, when the turn began.
    heard: Moment,
    /// What carries each call, with that token.
    transport: O::Transport,
}

impl<'a, O: Outside> Calls<'a, O> {
    /// Returns the calls of the turn that `given` is of, which begins now. Its limit is the minutes of its work order, counted from its claim, or from now where nothing says when that was.
    pub(crate) fn new(outside: &'a O, given: &Given) -> Self {
        let now = outside.now();
        let minutes = given.order.limits.minutes.get();
        Self {
            outside,
            card: given.order.card,
            turn: given.order.turn,
            limit: given
                .claimed
                .unwrap_or(now.time)
                .plus_seconds(minutes.saturating_mul(60)),
            heard: now,
            transport: outside.calling_with(&given.token),
        }
    }

    /// Returns how long the turn may wait yet before it is to report.
    pub(crate) fn quiet(&self) -> Duration {
        QUIET.saturating_sub(self.unheard())
    }

    /// Returns how long it is since the server took a call of the turn.
    fn unheard(&self) -> Duration {
        self.outside.now().since(self.heard)
    }

    /// Waits for `long`, and no further than the turn's limit. A wait of no time says only whether the turn goes on.
    ///
    /// # Errors
    ///
    /// Returns that the turn ends: as stopped, where it is asked to meanwhile, or was since the last wait; else over its deadline, where its limit is reached by then.
    pub(crate) fn wait(&self, long: Duration) -> Result<(), Halt> {
        let left = || {
            let seconds = self.limit.seconds_since(self.outside.now().time);
            Duration::from_secs(seconds.try_into().unwrap_or_default())
        };
        match self.outside.wait(long.min(left())) {
            Waited::AskedToEnd => Err(Halt::Ends(ToldEnding::Stopped)),
            Waited::Through if left().is_zero() => Err(Halt::Ends(ToldEnding::OverDeadline)),
            Waited::Through => Ok(()),
        }
    }

    /// Reports that the turn goes on and has spent nothing, and what it does now, where `doing` says it, until the server answers. From then on the turn shows the token that it is given anew, where it is.
    ///
    /// # Errors
    ///
    /// Returns that the turn ends: as stopped, where the answer says so; as [`wait`](Self::wait) says, between two tries; or as failed, where the server refuses what the report says. Or that it is heard no more.
    pub(crate) fn report(&mut self, doing: Option<Doing>) -> Result<(), Halt> {
        let call = ReportCall {
            doing,
            spend: nothing(),
        };
        let mut rest = FIRST_REST;
        let ReportAnswer {
            stop,
            attempt_token,
        } = loop {
            match Client::new(&self.transport).report(self.card, self.turn, &call) {
                Ok(answer) => break answer.value,
                // The server hears the turn, and this text alone is not taken. A class is told by its status, which is of no other.
                Err(why) if why.refusal.status() == Class::Invalid.status() => {
                    return Err(Halt::Untaken(why));
                }
                Err(why) => self.wait(self.rested(&mut rest, why)?)?,
            }
        };
        self.heard = self.outside.now();
        if let Some(token) = attempt_token {
            self.renew(&token);
        }
        if stop {
            return Err(Halt::Ends(ToldEnding::Stopped));
        }
        Ok(())
    }

    /// Tells that the turn ended as `how` says and spent nothing, by the same call until the server takes it. A request to end and the turn's limit change nothing here, since the turn is at its end.
    ///
    /// # Errors
    ///
    /// Returns why the turn is heard no more, so that nothing says how it ended.
    pub(crate) fn end(&self, how: ToldEnding) -> Result<(), Box<Stop>> {
        let call = EndCall {
            how,
            spend: nothing(),
            read_through: None,
        };
        let mut rest = FIRST_REST;
        while let Err(why) = Client::new(&self.transport).end(self.card, self.turn, &call) {
            self.outside.wait(self.rested(&mut rest, why)?);
        }
        Ok(())
    }

    /// Shows `token` from now on, and keeps it in the place of the older one. Where it cannot be kept the turn goes on by it all the same, and one log line says so.
    fn renew(&mut self, token: &AttemptToken) {
        if self.outside.keep(token).is_err() {
            tracing::warn!(
                event = "turn.token",
                outcome = "failed",
                card = %self.card,
                turn = %self.turn
            );
        }
        self.transport = self.outside.calling_with(token);
    }

    /// Returns how long to rest before a call is made again that the server did not take, as `why` says, and writes the log line that says so: `next`, which it makes the one after it, and no longer than [`PATIENCE`] lasts yet, so that one patience holds for a report and the end that comes after it.
    ///
    /// # Errors
    ///
    /// Returns `why`, and the turn is heard no more, where the same call would be refused again, or where the patience is over.
    fn rested(&self, next: &mut Duration, why: Box<Stop>) -> Result<Duration, Box<Stop>> {
        let code = why.refusal.code();
        // A `bug` says nothing of whether the server would fail so again.
        let passing = why.refusal.retryable() || code == Code::Bug;
        let left = PATIENCE.saturating_sub(self.unheard());
        if !passing || left.is_zero() {
            return Err(why);
        }
        tracing::warn!(
            event = "turn.call",
            outcome = "failed",
            card = %self.card,
            turn = %self.turn,
            code = %code
        );
        let rest = left.min(*next);
        *next = LONGEST_REST.min(*next * 2);
        Ok(rest)
    }
}

/// Returns what a scripted turn spends.
fn nothing() -> Spend {
    Spend {
        usd_micros: UsdMicros::default(),
    }
}
