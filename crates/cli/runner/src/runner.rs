// SPDX-License-Identifier: Apache-2.0
//! A runner (of a pool): one round, its `claim` with the returns that it owes, and what it does with the answer.

use wire::access::OrganisationId;
use wire::board::Seconds;
use wire::flow::{
    AttemptRef, ClaimAnswer, ClaimCall, Claims, HandedClaim, RegisterCall, RetireCall,
    ReturnAnswer, ReturnCall, ReturnedLoss, RunnerBuild, RunnerId, RunnerVersion, WhyNeverStarted,
};
use wire::object::Id;
use wire::{Open, Time};

use crate::{Launcher, LauncherFailure, Orders, ProgramCalls, Standing, Unanswered};

/// A runner (of a pool): who it is, for whom it calls, and whose word it takes for a work order. It keeps nothing from one round to the next: what its pool holds is its launcher's to say.
#[derive(Clone, Debug)]
pub struct Runner {
    /// The id that it gives itself.
    pub id: RunnerId,
    /// The release that it runs.
    pub version: RunnerVersion,
    /// The build of that release.
    pub build: RunnerBuild,
    /// The organisation whose pool it is.
    pub org: OrganisationId,
    /// The pool.
    pub pool: Id,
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
    /// Each removal that failed, in order. Where one of them was of an attempt that was stopped or lapsed, and of which something may run, nothing was started: each claim that was handed out is handed out again, since no call lists it.
    pub unremoved: Vec<Unremoved>,
    /// Each claim that was not started, each returned as never started, until the round halted: one that was not returned is handed out again.
    pub unstarted: Vec<Unstarted>,
    /// Why the round ended before its end. None where it did not.
    pub halted: Option<Halt>,
}

/// Why a round ended at one of its calls, after which it did nothing more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Halt {
    /// It is not its pool's active runner any more, and is to call no more.
    Retire,
    /// No answer came that it could act on.
    Unanswered(Unanswered),
}

impl From<Unanswered> for Halt {
    fn from(why: Unanswered) -> Self {
        Self::Unanswered(why)
    }
}

/// A claim that was not started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unstarted {
    /// The attempt that was claimed.
    pub attempt: AttemptRef,
    /// Why it was not started.
    pub why: WhyUnstarted,
}

/// Why a claim was not started: its work order is not known for its engine's, or cannot be used, or the launcher failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyUnstarted {
    /// The runner checks each work order by its engine's key, and the claim holds none that is signed.
    Unsigned,
    /// The signature that the claim holds is not one of the order's text by the engine's key.
    WrongSignature,
    /// The order is of no shape that this program reads, as its reader says.
    Unreadable(String),
    /// The order names another attempt than its claim.
    AnotherAttempt,
    /// The order names another organisation or another pool than the runner's.
    AnotherPool,
    /// The last time at which the attempt may be started has passed.
    TooLate,
    /// The launcher could not start it.
    Failed(LauncherFailure),
}

impl WhyUnstarted {
    /// Returns the word that a log line and the attempt's `return` say it by, with none of what an order's reader or a launcher said.
    pub(crate) const fn code(&self) -> Open<WhyNeverStarted> {
        Open::Known(match self {
            Self::Unsigned => WhyNeverStarted::Unsigned,
            Self::WrongSignature => WhyNeverStarted::WrongSignature,
            Self::Unreadable(_) => WhyNeverStarted::Unreadable,
            Self::AnotherAttempt => WhyNeverStarted::AnotherAttempt,
            Self::AnotherPool => WhyNeverStarted::AnotherPool,
            Self::TooLate => WhyNeverStarted::TooLate,
            Self::Failed(_) => WhyNeverStarted::LauncherFailed,
        })
    }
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
    /// A call that is answered to retire, or that brings no answer to act on, ends the round there. The next one begins from what the pool holds, so nothing that a round left undone is lost.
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
        let mut ended = Vec::new();
        let named = match launcher.held() {
            Err(why) => {
                outcome.unlisted = Some(why);
                None
            }
            Ok(held) => {
                let mut named = Vec::new();
                for one in held {
                    match one.standing {
                        Standing::Runs => {}
                        Standing::Ended => ended.push(one.attempt),
                        Standing::Lost(how) => {
                            self.hand_back(one.attempt, how, None, calls)?;
                            if remove(one.attempt, launcher, &mut outcome.unremoved) {
                                continue;
                            }
                        }
                    }
                    named.push(one.attempt);
                }
                Some(named)
            }
        };
        let claims = match calls.claim(&self.claim_call(named))? {
            ClaimAnswer::Claims(claims) => claims,
            ClaimAnswer::NotActive(_) => return Err(Halt::Retire),
        };
        self.act(&claims, &ended, launcher, now, outcome);
        for unstarted in &outcome.unstarted {
            let (how, why) = (ReturnedLoss::NeverStarted, unstarted.why.code());
            self.hand_back(unstarted.attempt, how, Some(why), calls)?;
        }
        Ok(())
    }

    /// Returns `attempt` to the program, lost as `how` says, with `why` it never started where it did not.
    fn hand_back(
        &self,
        attempt: AttemptRef,
        how: ReturnedLoss,
        why: Option<Open<WhyNeverStarted>>,
        calls: &impl ProgramCalls,
    ) -> Result<(), Halt> {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = attempt;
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
        match calls.hand_back(&call)? {
            ReturnAnswer::Acknowledged(_) => Ok(()),
            ReturnAnswer::NotActive(_) => Err(Halt::Retire),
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

    /// Acts on what the pool was handed, in the one order. Each attempt of `ended`, which had ended before the call that named it, is removed: the program knows by that call that the pool had it, and never hands it out again. Then every other attempt that was stopped or lapsed is removed, and only once each of those is gone is any claim started, since an attempt that still runs may be of a turn that one of them goes on with. One that had ended, or that was lost and could not be removed before the call, holds no claim back, though it was stopped too: nothing of it runs. None is started either where the call did not say what the pool holds, since the program could not say then which of it to remove. Each is started at the time that `now` gives then.
    fn act(
        &self,
        claims: &Claims,
        ended: &[AttemptRef],
        launcher: &impl Launcher,
        now: impl Fn() -> Time,
        outcome: &mut Outcome,
    ) {
        let lost = outcome.unremoved.iter().map(|unremoved| unremoved.attempt);
        let over: Vec<AttemptRef> = lost.chain(ended.iter().copied()).collect();
        for attempt in ended {
            remove(*attempt, launcher, &mut outcome.unremoved);
        }
        let mut all_gone = true;
        let asked = claims.stopped.iter().chain(&claims.lapsed);
        for attempt in asked.filter(|one| !over.contains(one)) {
            all_gone &= remove(*attempt, launcher, &mut outcome.unremoved);
        }
        if !all_gone || outcome.unlisted.is_some() {
            return;
        }
        for claim in &claims.claims {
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
    ) -> Result<(), WhyUnstarted> {
        let claim = self.orders.of(claim)?;
        let order = claim
            .work_order
            .read()
            .map_err(|error| WhyUnstarted::Unreadable(error.to_string()))?;
        let named = AttemptRef {
            card: order.card,
            turn: order.turn,
            attempt: order.attempt,
        };
        if named != claim.attempt_ref() {
            return Err(WhyUnstarted::AnotherAttempt);
        }
        if order.org != self.org || order.pool != self.pool {
            return Err(WhyUnstarted::AnotherPool);
        }
        if now > order.not_after {
            return Err(WhyUnstarted::TooLate);
        }
        launcher.start(&claim).map_err(WhyUnstarted::Failed)
    }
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
