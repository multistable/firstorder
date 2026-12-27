// SPDX-License-Identifier: Apache-2.0
//! A runner (of a pool): one `claim`, and what it does with the answer.

use wire::Time;
use wire::access::OrganisationId;
use wire::board::Seconds;
use wire::flow::{
    AttemptRef, ClaimAnswer, ClaimCall, Claims, HandedClaim, RunnerBuild, RunnerId, RunnerVersion,
};
use wire::object::Id;

use crate::{Launcher, LauncherFailure, PoolCalls, Unanswered};

/// A runner (of a pool): who it is, and for whom it calls. It keeps nothing of one call for the next: what its pool holds is its launcher's to say.
#[derive(Clone, Debug, PartialEq, Eq)]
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
}

/// What one `claim` came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Why the call did not say what the pool holds. None where it did.
    pub unlisted: Option<LauncherFailure>,
    /// What the runner did next.
    pub next: Next,
}

/// What a runner did once its `claim` was over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// It removed what was stopped and lapsed, and started each claim but these, each to return as never started.
    Acted(Vec<Unstarted>),
    /// It could not remove these, and so it started nothing: each claim that it was handed is handed out again, since no call lists it.
    Unremoved(Vec<Unremoved>),
    /// It did nothing: another runner is its pool's active one, and it is to call no more.
    Retire,
    /// It did nothing, since no answer came that it could act on.
    Unanswered(Unanswered),
}

/// A claim that was not started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unstarted {
    /// The attempt that was claimed.
    pub attempt: AttemptRef,
    /// Why it was not started.
    pub why: WhyUnstarted,
}

/// Why a claim was not started: its work order cannot be used, or the launcher failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyUnstarted {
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

/// An attempt that was stopped or lapsed, and that could not be removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unremoved {
    /// The attempt.
    pub attempt: AttemptRef,
    /// Why it was not removed.
    pub why: LauncherFailure,
}

impl Runner {
    /// Makes one `claim`, which says every attempt that `launcher` holds, or none of them where they could not all be read, and acts on the answer before it returns; `now` gives the time, and is asked as each claim is to be started, since to wait for the answer and to remove what was stopped each take time.
    #[must_use]
    pub fn claim(
        &self,
        calls: &impl PoolCalls,
        launcher: &impl Launcher,
        now: impl Fn() -> Time,
    ) -> Outcome {
        let (attempts, unlisted) = match launcher.held() {
            Ok(held) => (Some(held), None),
            Err(why) => (None, Some(why)),
        };
        let next = match calls.claim(&self.call(attempts)) {
            Ok(ClaimAnswer::Claims(claims)) => self.act(&claims, launcher, now),
            Ok(ClaimAnswer::NotActive(_)) => Next::Retire,
            Err(why) => Next::Unanswered(why),
        };
        Outcome { unlisted, next }
    }

    /// Returns the call `claim` that says `attempts`.
    fn call(&self, attempts: Option<Vec<AttemptRef>>) -> ClaimCall {
        ClaimCall {
            runner: self.id.clone(),
            version: self.version.clone(),
            build: self.build.clone(),
            attempts,
            wait_s: self.waits,
        }
    }

    /// Acts on what the pool was handed, in the one order: every attempt that was stopped or lapsed is removed, and only once each is gone is any claim started, since an attempt that still runs may be of a turn that one of them goes on with. Each is started at the time that `now` gives then.
    fn act(&self, claims: &Claims, launcher: &impl Launcher, now: impl Fn() -> Time) -> Next {
        let mut unremoved = Vec::new();
        for &attempt in claims.stopped.iter().chain(&claims.lapsed) {
            if let Err(why) = launcher.remove(attempt) {
                unremoved.push(Unremoved { attempt, why });
            }
        }
        if !unremoved.is_empty() {
            return Next::Unremoved(unremoved);
        }
        let mut unstarted = Vec::new();
        for claim in &claims.claims {
            if let Err(why) = self.start(claim, launcher, now()) {
                let attempt = claim.attempt_ref();
                unstarted.push(Unstarted { attempt, why });
            }
        }
        Next::Acted(unstarted)
    }

    /// Starts `claim` at the time `now`, where its work order can be used: it reads, it is for this attempt and this pool, and its last time has not passed.
    fn start(
        &self,
        claim: &HandedClaim,
        launcher: &impl Launcher,
        now: Time,
    ) -> Result<(), WhyUnstarted> {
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
        launcher.start(claim).map_err(WhyUnstarted::Failed)
    }
}
