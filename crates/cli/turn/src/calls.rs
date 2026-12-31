// SPDX-License-Identifier: Apache-2.0
//! The two calls of a turn, its report and its end, each made again until the server answers it.

use std::time::Duration;

use client::{Client, Stop};
use wire::board::CardId;
use wire::flow::{
    AttemptToken, Doing, EndCall, ReportAnswer, ReportCall, Spend, ToldEnding, TurnNumber,
    UsdMicros, WorkOrder,
};
use wire::{Code, Time};

use crate::{Outside, Waited};

/// How long the server may leave one call unanswered before the turn gives up, in seconds: less than the time after which the claim of an attempt that is not heard of lapses, so that a turn that nobody hears is over before its next attempt begins.
const PATIENCE: i64 = 600;

/// The longest rest between two tries of one call, in seconds.
const LONGEST_REST: u64 = 30;

/// Why a turn goes no further in its script.
pub(crate) enum Halt {
    /// It ends now, in this way.
    Ends(ToldEnding),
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
    /// What carries each call, with that token.
    transport: O::Transport,
}

impl<'a, O: Outside> Calls<'a, O> {
    /// Returns the calls of the turn that `order` is of, made by `token`.
    pub(crate) fn new(outside: &'a O, order: &WorkOrder, token: &AttemptToken) -> Self {
        Self {
            outside,
            card: order.card,
            turn: order.turn,
            transport: outside.calling_with(token),
        }
    }

    /// Reports that the turn goes on and has spent nothing, and what it does now, where `doing` says it, until the server answers. From then on the turn shows the token that it is given anew, where it is.
    ///
    /// # Errors
    ///
    /// Returns that the turn ends as stopped, where the answer says so or it is asked to end between two tries; or that it is heard no more.
    pub(crate) fn report(&mut self, doing: Option<Doing>) -> Result<(), Halt> {
        let call = ReportCall {
            doing,
            spend: nothing(),
        };
        let mut tries = Tries::since(self.outside.now());
        let ReportAnswer {
            stop,
            attempt_token,
        } = loop {
            match Client::new(&self.transport).report(self.card, self.turn, &call) {
                Ok(answer) => break answer.value,
                Err(why) => match self.outside.wait(self.rest(&mut tries, why)?) {
                    Waited::Through => {}
                    Waited::AskedToEnd => return Err(Halt::Ends(ToldEnding::Stopped)),
                },
            }
        };
        if let Some(token) = attempt_token {
            self.renew(&token);
        }
        if stop {
            return Err(Halt::Ends(ToldEnding::Stopped));
        }
        Ok(())
    }

    /// Tells that the turn ended as `how` says and spent nothing, by the same call until the server answers it. A request to end changes nothing here, since the turn is at its end.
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
        let mut tries = Tries::since(self.outside.now());
        while let Err(why) = Client::new(&self.transport).end(self.card, self.turn, &call) {
            self.outside.wait(self.rest(&mut tries, why)?);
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

    /// Returns how long to rest before a call is made again that the server left unanswered, as `why` says, and writes the log line that says so.
    ///
    /// # Errors
    ///
    /// Returns `why`, and the turn is heard no more, where the same call would be refused again, or where `tries` lasted [`PATIENCE`].
    fn rest(&self, tries: &mut Tries, why: Box<Stop>) -> Result<Duration, Box<Stop>> {
        let code = why.refusal.code();
        // A `bug` says nothing of whether the server would fail so again.
        let passing = why.refusal.retryable() || code == Code::Bug;
        if !passing || self.outside.now().seconds_since(tries.first) >= PATIENCE {
            return Err(why);
        }
        tracing::warn!(
            event = "turn.call",
            outcome = "failed",
            card = %self.card,
            turn = %self.turn,
            code = %code
        );
        let rest = Duration::from_secs(tries.rest);
        tries.rest = LONGEST_REST.min(tries.rest * 2);
        Ok(rest)
    }
}

/// The tries of one call that the server has not answered yet.
struct Tries {
    /// When the first was made.
    first: Time,
    /// The rest after the next one that is not answered, in seconds.
    rest: u64,
}

impl Tries {
    /// Returns the tries of a call that is first made at `first`: a second's rest after the first of them.
    const fn since(first: Time) -> Self {
        Self { first, rest: 1 }
    }
}

/// Returns what a scripted turn spends.
fn nothing() -> Spend {
    Spend {
        usd_micros: UsdMicros::default(),
    }
}
