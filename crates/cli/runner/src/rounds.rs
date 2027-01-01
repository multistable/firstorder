// SPDX-License-Identifier: Apache-2.0
//! The loop of a runner: it registers, goes round until something ends it, and writes a log line for what went wrong on the way.

use client::Stop;
use wire::flow::AttemptRef;
use wire::{Code, Open, Time};

use crate::{Halt, Launcher, Orders, Outcome, PoolCall, ProgramCalls, Runner, Unanswered};

/// How the runner's last call or round went, by which its caller says when the next may begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Went {
    /// Nothing failed: the next may begin at once, since a `claim` waits for its answer where the program answers it.
    Well,
    /// Something failed: the program did not answer, failed at the call, or refused what may be tried again; the pool could not be read; an attempt could not be handed back, or not removed; or a claim was not started, which was handed back and is not tried again. The next is to begin after a rest, so that a failure that lasts is not tried without end.
    Amiss,
}

/// What a runner's caller has it do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// To go round again.
    GoOn,
    /// To retire, and to call no more.
    Retire,
}

/// Why a runner calls no more. What its pool holds then runs on, for the runner that takes its place to find.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finished {
    /// Its caller had it retire, and the program took its `retire`: its pool has no active runner until another registers.
    Retired,
    /// Its caller had it retire, and its `retire` brought no answer, a refusal that may be tried again, or a `bug`, and is made once. Where the program took it, the pool has no active runner until another registers; where it did not, this one may be the active one until then, though it calls no more.
    RetiredUnheard,
    /// It is not its pool's active runner any more.
    Replaced,
    /// The program refused one of its calls, or answered what does not read, or what answered over TLS was not believed to be the program, or asked for a certificate of the runner's own, as this says, with what to do about it: the same call would be refused again, so a person must mend it, and it does not call again. Or its launcher could not say what its pool holds, for what may last until a person mends it, as where what answers is not believed to be the cluster that runs its turns: a runner that is started again finds whether it passed. A refusal that may be tried again ends no runner, and neither does a `bug`, at which the program may not fail again.
    Refused(Box<Stop>),
}

impl Runner {
    /// Registers, and then goes round again and again, as [`round`](Self::round) says, until something ends it, and returns what did.
    ///
    /// After the call that registers it, each time that it is made, and after each round, it asks `rest` for its caller's word, saying how that went; `rest` returns once the next may begin, so that nothing here waits on a clock. It makes one call at a time, and retires only between two rounds.
    ///
    /// A runner that was given no key to check its work orders by says so first, once, by a log line at `warn`, the event `runner.orders` with the outcome `unchecked`, since it then starts whatever the program hands it.
    ///
    /// It keeps nothing of a round. What went wrong is a log line at `warn`, each time, but what ends the loop, which its caller is handed. An attempt that cannot be removed is no line at `error`, though until it is gone its pool may start no other of its card: nothing here tells a removal that fails once from one that a person must mend.
    #[must_use]
    pub fn run(
        &self,
        calls: &impl ProgramCalls,
        launcher: &impl Launcher,
        now: impl Fn() -> Time,
        mut rest: impl FnMut(Went) -> Word,
    ) -> Finished {
        match &self.orders {
            Orders::SignedBy(_) => {}
            Orders::Unchecked => tracing::warn!(
                event = "runner.orders",
                outcome = "unchecked",
                org = %self.pool.organisation,
                pool = %self.pool.id
            ),
        }
        let mut registered = false;
        loop {
            let went = if registered {
                let outcome = self.round(calls, launcher, &now);
                self.tell(&outcome);
                match outcome.halted {
                    None => went(&outcome),
                    Some(Halt::Unanswered(call, why)) => match self.unanswered(call, why) {
                        Ok(went) => went,
                        Err(stop) => return Finished::Refused(stop),
                    },
                    Some(Halt::Retire) => return Finished::Replaced,
                    Some(Halt::Launcher(stop)) => return Finished::Refused(stop),
                }
            } else {
                match calls.register(&self.register_call()) {
                    Ok(_) => {
                        registered = true;
                        Went::Well
                    }
                    Err(why) => match self.unanswered(PoolCall::Register, why) {
                        Ok(went) => went,
                        Err(stop) => return Finished::Refused(stop),
                    },
                }
            };
            match rest(went) {
                Word::GoOn => {}
                Word::Retire => {
                    return match calls
                        .retire(&self.retire_call())
                        .map_err(Unanswered::passing)
                    {
                        Ok(_) => Finished::Retired,
                        Err(Ok(_)) => Finished::RetiredUnheard,
                        Err(Err(stop)) => Finished::Refused(stop),
                    };
                }
            }
        }
    }

    /// Returns how `call`, which brought no answer to act on, went, having written its log line, or the refusal that ends the loop, which its caller is handed and which writes none. The line says which call it was, and the code of what came: `away`, or a refusal's own.
    fn unanswered(&self, call: PoolCall, why: Unanswered) -> Result<Went, Box<Stop>> {
        let code = why.passing()?;
        tracing::warn!(
            event = "runner.call",
            outcome = "failed",
            org = %self.pool.organisation,
            pool = %self.pool.id,
            call = %call,
            code
        );
        Ok(Went::Amiss)
    }

    /// Writes the log lines of what went wrong in a round that came to `outcome`, but why it halted. A line says ids and codes, and never what a launcher or an order's reader said.
    fn tell(&self, outcome: &Outcome) {
        if outcome.unlisted.is_some() {
            tracing::warn!(
                event = "runner.list",
                outcome = "failed",
                org = %self.pool.organisation,
                pool = %self.pool.id
            );
        }
        for AttemptRef {
            card,
            turn,
            attempt,
        } in &outcome.unreturned
        {
            tracing::warn!(
                event = "runner.return",
                outcome = "failed",
                org = %self.pool.organisation,
                pool = %self.pool.id,
                card = %card,
                turn = %turn,
                attempt = %attempt,
                code = %Open::Known(Code::Bug)
            );
        }
        for unremoved in &outcome.unremoved {
            let AttemptRef {
                card,
                turn,
                attempt,
            } = unremoved.attempt;
            tracing::warn!(
                event = "runner.remove",
                outcome = "failed",
                org = %self.pool.organisation,
                pool = %self.pool.id,
                card = %card,
                turn = %turn,
                attempt = %attempt
            );
        }
        for unstarted in &outcome.unstarted {
            let AttemptRef {
                card,
                turn,
                attempt,
            } = unstarted.attempt;
            tracing::warn!(
                event = "runner.start",
                outcome = "failed",
                org = %self.pool.organisation,
                pool = %self.pool.id,
                card = %card,
                turn = %turn,
                attempt = %attempt,
                code = %Open::Known(unstarted.why)
            );
        }
    }
}

/// Returns how a round that went to its end and came to `outcome` went.
const fn went(outcome: &Outcome) -> Went {
    if outcome.unlisted.is_none()
        && outcome.unreturned.is_empty()
        && outcome.unremoved.is_empty()
        && outcome.unstarted.is_empty()
    {
        Went::Well
    } else {
        Went::Amiss
    }
}
