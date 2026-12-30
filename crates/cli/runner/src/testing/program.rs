// SPDX-License-Identifier: Apache-2.0
//! The program that a test hands a runner: a small model of a pool's attempts, which acts on each call as flow's page says of a claim and a return, and loses calls and answers, or acts on a call late, where the test says. A test of the program's host, which alone may import flow too, holds it to flow's table of an attempt.

use std::cell::RefCell;
use std::collections::VecDeque;

use wire::flow::{
    Acknowledged, AttemptRef, ClaimAnswer, ClaimCall, Claims, HandedClaim, NotActive, RegisterCall,
    RetireCall, ReturnAnswer, ReturnCall, RunnerId,
};

use crate::{ProgramCalls, Unanswered};

/// A call that the program was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    /// `register`.
    Register(RegisterCall),
    /// `claim`.
    Claim(ClaimCall),
    /// `return`.
    HandBack(ReturnCall),
    /// `retire`.
    Retire(RetireCall),
}

/// What becomes of one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Play {
    /// The program acts on it and answers it, as it does a call with no play.
    Answer,
    /// The call reaches the program twice, which acts on it each time, and the second answer comes back.
    Repeat,
    /// The program acts on it, and its answer is lost.
    LoseTheAnswer,
    /// Nothing answers it, and the program has not acted on it yet: it does once the test calls [`ProgramOfAPool::act_late`], or never.
    ActLate,
    /// The program does not act on it, and this comes back: an answer that it gave before, a refusal, or [`Unanswered::Away`], where the call was lost. The answer is a `claim`'s: another call that is given one is acted on and answered.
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
    /// The program has it no longer: nothing of it is left to hand out, and it is to be removed wherever a call still names it.
    Gone,
}

/// The program, as one pool's runner calls it. It acts on each call and answers it, but where the test gave a [`Play`] for that call, and it keeps every call.
#[derive(Debug)]
pub struct ProgramOfAPool {
    /// The pool's active runner, the last that registered, or none from when the program took its `retire` until another registers.
    active: RefCell<Option<RunnerId>>,
    /// The attempts, each with the claim that hands it out, in the order in which they were offered.
    attempts: RefCell<Vec<(HandedClaim, Place)>>,
    /// What becomes of the next calls, in order.
    plays: RefCell<VecDeque<Play>>,
    /// Every call, in order, one that was lost among them.
    calls: RefCell<Vec<Call>>,
    /// The calls that nothing answered and that it has not acted on yet, in order.
    late: RefCell<Vec<Call>>,
}

impl ProgramOfAPool {
    /// Returns a program whose pool's active runner is `active`, as one that registered before, and which offers it nothing.
    #[must_use]
    pub const fn new(active: RunnerId) -> Self {
        Self {
            active: RefCell::new(Some(active)),
            attempts: RefCell::new(Vec::new()),
            plays: RefCell::new(VecDeque::new()),
            calls: RefCell::new(Vec::new()),
            late: RefCell::new(Vec::new()),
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

    /// Returns how many calls it has yet to act on, since their play was [`Play::ActLate`].
    #[must_use]
    pub fn late(&self) -> usize {
        self.late.borrow().len()
    }

    /// Acts on one of those calls, the one at `which` in the order in which they were made, as it does on a call that comes now, and answers nobody: its caller gave it up. Where there is none at `which`, it does nothing.
    pub fn act_late(&self, which: usize) {
        let mut late = self.late.borrow_mut();
        if which >= late.len() {
            return;
        }
        match late.remove(which) {
            Call::Register(call) => {
                self.take_register(&call);
            }
            Call::Claim(call) => {
                self.act(&call);
            }
            Call::HandBack(call) => {
                self.take_return(&call);
            }
            Call::Retire(call) => {
                self.take_retire(&call);
            }
        }
    }

    /// Returns every call that it was given, in order, one that was lost among them.
    #[must_use]
    pub fn calls(&self) -> Vec<Call> {
        self.calls.borrow().clone()
    }

    /// Returns whether the program knows that nothing of `attempt` runs or will: it was returned, or no call names it any more, or it was stopped before any pool claimed it. The next attempt of its turn may be offered only then.
    #[must_use]
    pub fn gone(&self, attempt: AttemptRef) -> bool {
        self.attempts
            .borrow()
            .iter()
            .any(|(claim, at)| claim.attempt_ref() == attempt && *at == Place::Gone)
    }

    /// Moves `attempt` from the place where it stands to the one that `after` says, which a stop and a lapse each say for every place.
    fn take_back(&self, attempt: AttemptRef, after: impl Fn(Place) -> Place) {
        for (claim, at) in self.attempts.borrow_mut().iter_mut() {
            if claim.attempt_ref() == attempt {
                *at = after(*at);
            }
        }
    }

    /// Returns whether `runner` is the pool's active one.
    fn is_active(&self, runner: &RunnerId) -> bool {
        self.active.borrow().as_ref() == Some(runner)
    }

    /// Makes the runner of `call` the pool's active one, whichever was before it, and returns the answer.
    fn take_register(&self, call: &RegisterCall) -> Acknowledged {
        self.active.replace(Some(call.runner.clone()));
        Acknowledged::default()
    }

    /// Leaves the pool with no active runner until another registers, where the runner of `call` is that one, and returns the answer. The pool's claims stand, nothing new is handed out, and a later `claim` or `return` of that runner is answered that it is to retire, and changes nothing.
    fn take_retire(&self, call: &RetireCall) -> Acknowledged {
        if self.is_active(&call.runner) {
            self.active.replace(None);
        }
        Acknowledged::default()
    }

    /// Takes the attempt of `call` for gone, whatever it was asked before, and returns the answer. One that no pool claimed is offered still, since no runner holds it.
    fn take_return(&self, call: &ReturnCall) -> ReturnAnswer {
        if !self.is_active(&call.runner) {
            return ReturnAnswer::NotActive(NotActive::default());
        }
        let returned = AttemptRef {
            card: call.card,
            turn: call.turn,
            attempt: call.attempt,
        };
        self.take_back(returned, |at| match at {
            Place::Offered => Place::Offered,
            Place::Unlisted | Place::Listed | Place::Stopped | Place::Lapsed | Place::Gone => {
                Place::Gone
            }
        });
        ReturnAnswer::Acknowledged(Acknowledged::default())
    }

    /// Keeps `call`, and gives it what its play says: what `act` returns, each time that the program acts on it, or what comes back where it does not. `said` makes the answer of this call from a `claim`'s that a play gives, where it is one.
    fn given<T>(
        &self,
        call: Call,
        act: impl Fn() -> T,
        said: impl Fn(ClaimAnswer) -> Option<T>,
    ) -> Result<T, Unanswered> {
        self.calls.borrow_mut().push(call.clone());
        let play = self.plays.borrow_mut().pop_front();
        match play {
            None | Some(Play::Answer) => Ok(act()),
            Some(Play::Repeat) => {
                act();
                Ok(act())
            }
            Some(Play::LoseTheAnswer) => {
                act();
                Err(Unanswered::Away)
            }
            Some(Play::ActLate) => {
                self.late.borrow_mut().push(call);
                Err(Unanswered::Away)
            }
            Some(Play::Return(Ok(answer))) => Ok(said(answer).unwrap_or_else(act)),
            Some(Play::Return(Err(why))) => Err(why),
        }
    }

    /// Acts on `call`, and returns the answer. A call that lists attempts tells of each claim whether its pool holds it; one that lists none tells nothing of any, and is handed nothing. An attempt that a call names, and that the program no longer has, is answered as stopped, so that its pool removes it before it starts the next of its turn.
    fn act(&self, call: &ClaimCall) -> ClaimAnswer {
        if !self.is_active(&call.runner) {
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
                (Place::Offered, None) => Place::Offered,
                (Place::Offered, Some(_)) | (Place::Unlisted, Some(false)) => {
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
                (Place::Gone, Some(true)) => {
                    answer.stopped.push(attempt);
                    Place::Gone
                }
                (Place::Listed | Place::Stopped | Place::Lapsed, Some(false))
                | (Place::Gone, None | Some(false)) => Place::Gone,
            };
        }
        ClaimAnswer::Claims(answer)
    }
}

impl ProgramCalls for ProgramOfAPool {
    fn register(&self, call: &RegisterCall) -> Result<Acknowledged, Unanswered> {
        let act = || self.take_register(call);
        self.given(Call::Register(call.clone()), act, |_| None)
    }

    fn claim(&self, call: &ClaimCall) -> Result<ClaimAnswer, Unanswered> {
        self.given(Call::Claim(call.clone()), || self.act(call), Some)
    }

    fn hand_back(&self, call: &ReturnCall) -> Result<ReturnAnswer, Unanswered> {
        let act = || self.take_return(call);
        self.given(Call::HandBack(call.clone()), act, |_| None)
    }

    fn retire(&self, call: &RetireCall) -> Result<Acknowledged, Unanswered> {
        let act = || self.take_retire(call);
        self.given(Call::Retire(call.clone()), act, |_| None)
    }
}
