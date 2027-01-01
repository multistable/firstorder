// SPDX-License-Identifier: Apache-2.0
//! A runner (of a pool): one round, its `claim` with the returns that it owes, and what it does with the answer.

use std::collections::BTreeSet;

use client::Stop;
use wire::access::OrganisationId;
use wire::board::Seconds;
use wire::flow::{
    AttemptRef, ClaimAnswer, ClaimCall, Claims, HandedClaim, RegisterCall, RetireCall,
    ReturnAnswer, ReturnCall, ReturnedLoss, RunnerBuild, RunnerId, RunnerVersion, WhyNeverStarted,
};
use wire::object::Id;
use wire::{Open, Time};

use crate::{
    Launcher, LauncherFailure, Orders, PoolCall, ProgramCalls, Removed, Standing, Unanswered,
};

/// How long a round goes on beginning to return, to remove and to start, in seconds: before its `claim`, and again after it. So what its pool does not do in time holds no round for long, and what is left waits for the next one.
const ACTS: i64 = 60;

/// A pool, by its organisation and by its own id: one value, so that no runner calls for the pool of one organisation and judges its orders by another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolName {
    /// The organisation whose pool it is.
    pub organisation: OrganisationId,
    /// The pool's own id.
    pub id: Id,
}

/// A runner (of a pool): who it is, for whom it calls, and whose word it takes for a work order. It keeps nothing from one round to the next: what its pool holds is its launcher's to say.
#[derive(Clone, Debug)]
pub struct Runner {
    /// The id that it gives itself.
    pub id: RunnerId,
    /// The release that it runs.
    pub version: RunnerVersion,
    /// The build of that release.
    pub build: RunnerBuild,
    /// The pool, which the program that it calls gives by the token that it shows.
    pub pool: PoolName,
    /// How long each `claim` may wait for new claims.
    pub waits: Seconds,
    /// What it starts an attempt from.
    pub orders: Orders,
}

/// What one round came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Why the `claim` did not say what the pool holds, and then nothing was started: each claim that was handed out is handed out again, since no call lists it. None where it did.
    pub unlisted: Option<LauncherFailure>,
    /// Each attempt that could not be handed back, since the program answered its return with a `bug`, so that a fault that lasts of one attempt stops no other. One that was lost is held by its pool still, and the `claim` names it. One whose claim was not started is held by nobody, and is handed out again, since no call lists it.
    pub unreturned: Vec<AttemptRef>,
    /// Each removal that failed. Where one of them was of an attempt that was stopped or lapsed, and of which something may run, no claim of its card was started: it is handed out again, since no call lists it.
    pub unremoved: Vec<Unremoved>,
    /// Each claim that was not started, each returned as never started, until the round halted: one that was not returned is handed out again.
    pub unstarted: Vec<Unstarted>,
    /// Why the round ended before its end. None where it did not.
    pub halted: Option<Halt>,
}

/// Why a round ended before its end, at one of its calls or at its launcher's list, after which it did nothing more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Halt {
    /// Its launcher cannot say what the pool holds, for what may last until a person mends it, as this says, with what to do about it. It is told before the `claim`, which was not made: a runner that cannot read its pool is handed nothing and starts nothing, yet each of its calls is heard, so that its pool would look alive. One that has ended is silent, and a person is told of that.
    Launcher(Box<Stop>),
    /// It is not its pool's active runner any more, and is to call no more.
    Retire,
    /// No answer came to this call that it could act on.
    Unanswered(PoolCall, Unanswered),
}

/// The attempts that were over before a round's `claim` and that it names: nothing of them runs.
#[derive(Debug, Default)]
struct Over {
    /// Each that ended with no loss that the launcher knows of.
    ended: Vec<AttemptRef>,
    /// Each that was lost and that its pool holds still: its return met a `bug`, its removal failed, or there was no time for either.
    lost: Vec<AttemptRef>,
}

/// A claim that was not started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unstarted {
    /// The attempt that was claimed.
    pub attempt: AttemptRef,
    /// Why it was not started, by the word that its log line and its `return` say, with none of what an order's reader or a launcher said.
    pub why: WhyNeverStarted,
}

/// An attempt that was to be removed, and could not be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unremoved {
    /// The attempt.
    pub attempt: AttemptRef,
    /// Why it was not removed.
    pub why: LauncherFailure,
}

impl Runner {
    /// Goes round once: it reads what the pool holds, returns each attempt that was lost and removes it, makes one `claim`, and acts on the answer before it returns. The `claim` says every attempt that `launcher` holds, or none of them where they could not all be read, and then none is returned or removed as ended, and no claim is started: an attempt that the program no longer has may run in the pool still, unnamed, and one of the claims may be the next of its turn. `now` gives the time, and is asked as each claim is to be started, since to wait for the answer and to remove what was stopped each take time.
    ///
    /// A call that is answered to retire, or that brings no answer to act on, ends the round there, but for a `return` that is answered with a `bug`: the attempt stays as it is, and the round goes on. A list that fails for what may last until a person mends it, as the launcher says, ends it too, before its `claim`. What is not begun within a minute is left too, before the `claim` and after it. The next round begins from what the pool holds, so nothing that one left undone is lost.
    #[must_use]
    pub fn round(
        &self,
        calls: &impl ProgramCalls,
        launcher: &impl Launcher,
        now: impl Fn() -> Time,
    ) -> Outcome {
        let mut outcome = Outcome::default();
        outcome.halted = self.go_round(calls, launcher, now, &mut outcome).err();
        outcome
    }

    /// Goes round once, and writes what it came to into `outcome` but why it halted, which it returns.
    fn go_round(
        &self,
        calls: &impl ProgramCalls,
        launcher: &impl Launcher,
        now: impl Fn() -> Time,
        outcome: &mut Outcome,
    ) -> Result<(), Halt> {
        let mut over = Over::default();
        let named = match launcher.held() {
            Err(why) => {
                if let Some(stop) = why.stop() {
                    return Err(Halt::Launcher(Box::new(stop.clone())));
                }
                outcome.unlisted = Some(why);
                None
            }
            Ok(held) => {
                let in_time = in_time(&now);
                let mut named = Vec::new();
                for one in held {
                    match one.standing {
                        Standing::Runs => {}
                        Standing::Ended => over.ended.push(one.attempt),
                        Standing::Lost(how) => {
                            let attempt = one.attempt;
                            if in_time()
                                && self.hand_back(attempt, how, None, calls, outcome)?
                                && remove(attempt, launcher, &mut outcome.unremoved)
                            {
                                continue;
                            }
                            over.lost.push(attempt);
                        }
                    }
                    named.push(one.attempt);
                }
                Some(named)
            }
        };
        let claims = match calls.claim(&self.claim_call(named)) {
            Ok(ClaimAnswer::Claims(claims)) => claims,
            Ok(ClaimAnswer::NotActive(_)) => return Err(Halt::Retire),
            Err(why) => return Err(Halt::Unanswered(PoolCall::Claim, why)),
        };
        let in_time = in_time(&now);
        self.act(&claims, &over, launcher, (&now, &in_time), outcome);
        for Unstarted { attempt, why } in outcome.unstarted.clone() {
            if !in_time() {
                break;
            }
            let (how, why) = (ReturnedLoss::NeverStarted, Open::Known(why));
            self.hand_back(attempt, how, Some(why), calls, outcome)?;
        }
        Ok(())
    }

    /// Returns `attempt` to the program, lost as `how` says, with `why` it never started where it did not; and says whether the program took it. It did not where it met a `bug`, and then `outcome` gains the attempt.
    fn hand_back(
        &self,
        attempt: AttemptRef,
        how: ReturnedLoss,
        why: Option<Open<WhyNeverStarted>>,
        calls: &impl ProgramCalls,
        outcome: &mut Outcome,
    ) -> Result<bool, Halt> {
        let lost = attempt;
        let AttemptRef {
            card,
            turn,
            attempt,
        } = lost;
        let call = ReturnCall {
            runner: self.id.clone(),
            version: self.version.clone(),
            build: self.build.clone(),
            card,
            turn,
            attempt,
            how,
            why,
        };
        match calls.hand_back(&call) {
            Ok(ReturnAnswer::Acknowledged(_)) => Ok(true),
            Ok(ReturnAnswer::NotActive(_)) => Err(Halt::Retire),
            Err(why) if why.is_a_bug() => {
                outcome.unreturned.push(lost);
                Ok(false)
            }
            Err(why) => Err(Halt::Unanswered(PoolCall::Return, why)),
        }
    }

    /// Returns the call `register`.
    pub(crate) fn register_call(&self) -> RegisterCall {
        RegisterCall {
            runner: self.id.clone(),
            version: self.version.clone(),
            build: self.build.clone(),
        }
    }

    /// Returns the call `retire`.
    pub(crate) fn retire_call(&self) -> RetireCall {
        RetireCall {
            runner: self.id.clone(),
            version: self.version.clone(),
            build: self.build.clone(),
        }
    }

    /// Returns the call `claim` that says `attempts`.
    fn claim_call(&self, attempts: Option<Vec<AttemptRef>>) -> ClaimCall {
        ClaimCall {
            runner: self.id.clone(),
            version: self.version.clone(),
            build: self.build.clone(),
            attempts,
            wait_s: self.waits,
        }
    }

    /// Acts on what the pool was handed, in the one order. Each attempt of `over` that had ended is removed: the program knows by the call that named it that the pool had it, and never hands it out again. And so is every other attempt that was stopped or lapsed, but for one whose removal failed in this round already, and a claim of the same card is started only once that one is gone, since an attempt that still runs may be of a turn that the claim goes on with. The launcher is asked for all of them in one, those that had ended first, so that it may wait for them together; one that it did not come to in time is not gone. None of `over` holds a claim back, though it was stopped too: nothing of it runs. None is started either where the call did not say what the pool holds, since the program could not say then which of it to remove. Each is started at the time that `now` gives then, and nothing is begun once `in_time` says no more.
    fn act(
        &self,
        claims: &Claims,
        over: &Over,
        launcher: &impl Launcher,
        (now, in_time): (impl Fn() -> Time, impl Fn() -> bool),
        outcome: &mut Outcome,
    ) {
        let Over { ended, lost } = over;
        let failed = outcome.unremoved.iter().map(|unremoved| unremoved.attempt);
        let asked_already: Vec<AttemptRef> = failed.chain(ended.iter().copied()).collect();
        let stopped = claims.stopped.iter().chain(&claims.lapsed).copied();
        let stopped: Vec<_> = stopped.filter(|one| !asked_already.contains(one)).collect();
        let asked = [ended.as_slice(), &stopped].concat();
        let Removed { gone, unremoved } = launcher.remove_all(&asked, &in_time);
        outcome.unremoved.extend(unremoved);
        let still_ending: BTreeSet<_> = stopped
            .iter()
            .filter(|one| !gone.contains(one) && !lost.contains(one))
            .map(|one| one.card)
            .collect();
        if outcome.unlisted.is_some() {
            return;
        }
        let free = claims.claims.iter();
        let free = free.filter(|claim| !still_ending.contains(&claim.card));
        for claim in free.take_while(|_| in_time()) {
            if let Err(why) = self.start(claim, launcher, now()) {
                let attempt = claim.attempt_ref();
                outcome.unstarted.push(Unstarted { attempt, why });
            }
        }
    }

    /// Starts `claim` at the time `now`, where its work order can be used: it is the engine's, where the runner can tell, it reads, it is for this attempt and this pool, and its last time has not passed. Each is asked of the one order that the launcher is then handed.
    fn start(
        &self,
        claim: &HandedClaim,
        launcher: &impl Launcher,
        now: Time,
    ) -> Result<(), WhyNeverStarted> {
        let claim = self.orders.of(claim)?;
        let order = claim.work_order.read();
        let order = order.map_err(|_| WhyNeverStarted::Unreadable)?;
        let named = AttemptRef {
            card: order.card,
            turn: order.turn,
            attempt: order.attempt,
        };
        if named != claim.attempt_ref() {
            return Err(WhyNeverStarted::AnotherAttempt);
        }
        if order.org != self.pool.organisation || order.pool != self.pool.id {
            return Err(WhyNeverStarted::AnotherPool);
        }
        if now > order.not_after {
            return Err(WhyNeverStarted::TooLate);
        }
        let start = launcher.start(&claim);
        start.map_err(|_| WhyNeverStarted::LauncherFailed)
    }
}

/// Returns what says, until [`ACTS`] are over from now on by the clock `now`, that a round may begin one thing more. A clock that is set back gives it longer, and one that is set forward less, and neither loses anything.
fn in_time(now: &impl Fn() -> Time) -> impl Fn() -> bool {
    let began = now();
    move || now().seconds_since(began) < ACTS
}

/// Removes `attempt`, and returns whether it is gone: where it is not, `unremoved` gains it, with why.
fn remove(attempt: AttemptRef, launcher: &impl Launcher, unremoved: &mut Vec<Unremoved>) -> bool {
    match launcher.remove(attempt) {
        Ok(()) => true,
        Err(why) => {
            unremoved.push(Unremoved { attempt, why });
            false
        }
    }
}
