// SPDX-License-Identifier: Apache-2.0
//! The launcher that a test hands a runner: it holds attempts in memory, and fails where the test says.

use std::cell::RefCell;
use std::rc::Rc;

use wire::flow::{AttemptRef, HandedClaim, ReturnedLoss};

use crate::suite::Fault;
use crate::{Held, Launcher, LauncherFailure, Standing};

/// Something that a launcher did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// It started the attempt of this claim.
    Started(HandedClaim),
    /// It removed this attempt.
    Removed(AttemptRef),
}

impl Fault {
    /// Returns the failure that the launcher in memory gives where the test makes it fail at this.
    #[must_use]
    pub fn failure(self) -> LauncherFailure {
        LauncherFailure::new(format!("The test says so: {self:?}"))
    }
}

/// A launcher that holds attempts in memory, and keeps what it did, in order. All of that is its pool's, which its clones share: a clone is another launcher over the same pool, as a runner that starts again makes one.
#[derive(Clone, Debug, Default)]
pub struct LauncherInMemory {
    /// The attempts that it holds, in the order in which they were started, each with how it stands.
    held: Rc<RefCell<Vec<Held>>>,
    /// Those of them of which something still runs.
    running: Rc<RefCell<Vec<AttemptRef>>>,
    /// What it did, in order.
    acts: Rc<RefCell<Vec<Act>>>,
    /// What it fails at.
    faults: Rc<RefCell<Vec<Fault>>>,
}

impl LauncherInMemory {
    /// Returns a launcher that holds `held` already, each of which runs, as one that another runner left, and has done nothing.
    #[must_use]
    pub fn holding(held: Vec<AttemptRef>) -> Self {
        Self {
            running: Rc::new(RefCell::new(held.clone())),
            held: Rc::new(RefCell::new(held.into_iter().map(running).collect())),
            ..Self::default()
        }
    }

    /// Makes it fail at each of `faults`, and at nothing else, from now on.
    pub fn fail_at(&self, faults: Vec<Fault>) {
        self.faults.replace(faults);
    }

    /// Lets what runs of `attempt` end by itself, well: the launcher holds it still. One of which nothing runs stands as it stood.
    pub fn end(&self, attempt: AttemptRef) {
        self.falls(attempt, Standing::Ended);
    }

    /// Lets what runs of `attempt` be lost, as `how` says: the launcher holds it still. One of which nothing runs stands as it stood.
    pub fn lose(&self, attempt: AttemptRef, how: ReturnedLoss) {
        self.falls(attempt, Standing::Lost(how));
    }

    /// Ends what runs of `attempt`, which then stands as `standing` says.
    fn falls(&self, attempt: AttemptRef, standing: Standing) {
        if !self.runs(attempt) {
            return;
        }
        self.running
            .borrow_mut()
            .retain(|running| *running != attempt);
        for held in self.held.borrow_mut().iter_mut() {
            if held.attempt == attempt {
                held.standing = standing;
            }
        }
    }

    /// Returns whether anything of `attempt` runs.
    #[must_use]
    pub fn runs(&self, attempt: AttemptRef) -> bool {
        self.running.borrow().contains(&attempt)
    }

    /// Returns what it did, in order: an attempt that it was told to start and held already, and one that it was told to remove and did not hold, are no act.
    #[must_use]
    pub fn acts(&self) -> Vec<Act> {
        self.acts.borrow().clone()
    }

    /// Fails where `fault` is one of the faults that the test gave.
    fn unless(&self, fault: Fault) -> Result<(), LauncherFailure> {
        if self.faults.borrow().contains(&fault) {
            return Err(fault.failure());
        }
        Ok(())
    }
}

/// Returns `attempt`, held, as it stands while it runs.
const fn running(attempt: AttemptRef) -> Held {
    Held {
        attempt,
        standing: Standing::Runs,
    }
}

impl Launcher for LauncherInMemory {
    fn held(&self) -> Result<Vec<Held>, LauncherFailure> {
        self.unless(Fault::Reading)?;
        Ok(self.held.borrow().clone())
    }

    fn start(&self, claim: &HandedClaim) -> Result<(), LauncherFailure> {
        let attempt = claim.attempt_ref();
        self.unless(Fault::Starting(attempt))?;
        let mut held = self.held.borrow_mut();
        if !held.iter().any(|one| one.attempt == attempt) {
            held.push(running(attempt));
            self.running.borrow_mut().push(attempt);
            self.acts.borrow_mut().push(Act::Started(claim.clone()));
        }
        Ok(())
    }

    fn remove(&self, attempt: AttemptRef) -> Result<(), LauncherFailure> {
        self.unless(Fault::Removing(attempt))?;
        self.end(attempt);
        let mut held = self.held.borrow_mut();
        if held.iter().any(|one| one.attempt == attempt) {
            held.retain(|kept| kept.attempt != attempt);
            self.acts.borrow_mut().push(Act::Removed(attempt));
        }
        Ok(())
    }
}
