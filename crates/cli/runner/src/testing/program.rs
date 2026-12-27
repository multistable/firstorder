// SPDX-License-Identifier: Apache-2.0
//! The program that a test hands a runner: a small model of a pool's attempts, which acts on each call as flow's page says of a claim, and loses calls and answers where the test says. A test of the program's host, which alone may import flow too, holds it to flow's table of an attempt.

use std::cell::RefCell;
use std::collections::VecDeque;

use wire::flow::{AttemptRef, ClaimAnswer, ClaimCall, Claims, HandedClaim, NotActive, RunnerId};

use crate::{PoolCalls, Unanswered};

/// What becomes of one call that the program does not simply act on and answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Play {
    /// The program acts on it, and its answer is lost.
    LoseTheAnswer,
    /// The program does not act on it, and this comes back: an answer that it gave before, a refusal, or [`Unanswered::Away`], where the call was lost.
    Return(Result<ClaimAnswer, Unanswered>),
}

/// Where an attempt of the model stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// No pool has claimed it.
    Offered,
    /// The pool claimed it, and no call has listed it.
    Unlisted,
    /// The pool claimed it, and a call has listed it.
    Listed,
    /// The program stopped it once it was claimed, and has not learnt that it is gone.
    Stopped,
    /// Its claim lapsed, and the program has not learnt that it is gone.
    Lapsed,
    /// Nothing of it is left to hand out or to remove.
    Gone,
}

/// The program, as one pool's runner calls it. It acts on each call and answers it, but where the test gave a [`Play`] for that call, and it keeps every call.
#[derive(Debug)]
pub struct ProgramOfAPool {
    /// The pool's active runner.
    active: RunnerId,
    /// The attempts, each with the claim that hands it out, in the order in which they were offered.
    attempts: RefCell<Vec<(HandedClaim, Place)>>,
    /// What becomes of the next calls, in order.
    plays: RefCell<VecDeque<Play>>,
    /// Every call, in order, one that was lost among them.
    calls: RefCell<Vec<ClaimCall>>,
}

impl ProgramOfAPool {
    /// Returns a program whose pool's active runner is `active`, and which offers it nothing.
    #[must_use]
    pub const fn new(active: RunnerId) -> Self {
        Self {
            active,
            attempts: RefCell::new(Vec::new()),
            plays: RefCell::new(VecDeque::new()),
            calls: RefCell::new(Vec::new()),
        }
    }

    /// Offers the pool the attempt that `claim` hands out once the pool claims it.
    pub fn offer(&self, claim: HandedClaim) {
        self.attempts.borrow_mut().push((claim, Place::Offered));
    }

    /// Stops `attempt`: one that no pool claimed is gone at once, and one whose claim lapsed is stopped from now on.
    pub fn stop(&self, attempt: AttemptRef) {
        self.take_back(attempt, |at| match at {
            Place::Offered | Place::Gone => Place::Gone,
            Place::Unlisted | Place::Listed | Place::Stopped | Place::Lapsed => Place::Stopped,
        });
    }

    /// Lets the claim of `attempt` lapse: one that no pool claimed has none, and is offered still, and one that was stopped is stopped still.
    pub fn lapse(&self, attempt: AttemptRef) {
        self.take_back(attempt, |at| match at {
            Place::Offered | Place::Stopped | Place::Gone => at,
            Place::Unlisted | Place::Listed | Place::Lapsed => Place::Lapsed,
        });
    }

    /// Gives the next calls `plays`, one each, in order. A call after them is acted on and answered.
    pub fn play(&self, plays: Vec<Play>) {
        self.plays.replace(plays.into());
    }

    /// Returns every call that it was given, in order, one that was lost among them.
    #[must_use]
    pub fn calls(&self) -> Vec<ClaimCall> {
        self.calls.borrow().clone()
    }

    /// Moves `attempt` from the place where it stands to the one that `after` says, which a stop and a lapse each say for every place.
    fn take_back(&self, attempt: AttemptRef, after: impl Fn(Place) -> Place) {
        for (claim, at) in self.attempts.borrow_mut().iter_mut() {
            if claim.attempt_ref() == attempt {
                *at = after(*at);
            }
        }
    }

    /// Acts on `call`, and returns the answer. A call that lists attempts tells of each claim whether its pool holds it; one that lists none tells nothing of any.
    fn act(&self, call: &ClaimCall) -> ClaimAnswer {
        if call.runner != self.active {
            return ClaimAnswer::NotActive(NotActive::default());
        }
        let mut answer = Claims {
            claims: Vec::new(),
            stopped: Vec::new(),
            lapsed: Vec::new(),
        };
        for (claim, at) in self.attempts.borrow_mut().iter_mut() {
            let attempt = claim.attempt_ref();
            let held = call.attempts.as_ref().map(|held| held.contains(&attempt));
            *at = match (*at, held) {
                (Place::Offered, None | Some(_)) | (Place::Unlisted, Some(false)) => {
                    answer.claims.push(claim.clone());
                    Place::Unlisted
                }
                (Place::Unlisted, None) => Place::Unlisted,
                (Place::Unlisted | Place::Listed, Some(true)) | (Place::Listed, None) => {
                    Place::Listed
                }
                (Place::Stopped, None | Some(true)) => {
                    answer.stopped.push(attempt);
                    Place::Stopped
                }
                (Place::Lapsed, None | Some(true)) => {
                    answer.lapsed.push(attempt);
                    Place::Lapsed
                }
                (Place::Listed | Place::Stopped | Place::Lapsed, Some(false))
                | (Place::Gone, None | Some(_)) => Place::Gone,
            };
        }
        ClaimAnswer::Claims(answer)
    }
}

impl PoolCalls for ProgramOfAPool {
    fn claim(&self, call: &ClaimCall) -> Result<ClaimAnswer, Unanswered> {
        self.calls.borrow_mut().push(call.clone());
        let play = self.plays.borrow_mut().pop_front();
        match play {
            None => Ok(self.act(call)),
            Some(Play::LoseTheAnswer) => {
                self.act(call);
                Err(Unanswered::Away)
            }
            Some(Play::Return(came)) => came,
        }
    }
}
