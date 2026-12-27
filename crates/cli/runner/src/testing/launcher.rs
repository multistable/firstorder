// SPDX-License-Identifier: Apache-2.0
//! The launcher that a test hands a runner: it holds attempts in memory, and fails where the test says.

use std::cell::RefCell;

use wire::flow::{AttemptRef, HandedClaim};

use crate::{Launcher, LauncherFailure};

/// Something that a launcher did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// It started the attempt of this claim.
    Started(HandedClaim),
    /// It removed this attempt.
    Removed(AttemptRef),
}

/// Something that a launcher fails at for as long as the test says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Reading every attempt that it holds.
    Reading,
    /// Starting this attempt.
    Starting(AttemptRef),
    /// Removing this attempt.
    Removing(AttemptRef),
}

/// A launcher that holds attempts in memory, and keeps what it did, in order.
#[derive(Debug, Default)]
pub struct LauncherInMemory {
    /// The attempts that it holds, in the order in which they were started.
    held: RefCell<Vec<AttemptRef>>,
    /// What it did, in order.
    acts: RefCell<Vec<Act>>,
    /// What it fails at.
    faults: RefCell<Vec<Fault>>,
}

impl LauncherInMemory {
    /// Returns a launcher that holds `held` already, as one that another runner left, and has done nothing.
    #[must_use]
    pub fn holding(held: Vec<AttemptRef>) -> Self {
        Self {
            held: RefCell::new(held),
            ..Self::default()
        }
    }

    /// Makes it fail at each of `faults`, and at nothing else, from now on.
    pub fn fail_at(&self, faults: Vec<Fault>) {
        self.faults.replace(faults);
    }

    /// Returns what it did, in order: an attempt that it was told to start and held already, and one that it was told to remove and did not hold, are no act.
    #[must_use]
    pub fn acts(&self) -> Vec<Act> {
        self.acts.borrow().clone()
    }

    /// Fails where `fault` is one of the faults that the test gave.
    fn unless(&self, fault: Fault) -> Result<(), LauncherFailure> {
        if self.faults.borrow().contains(&fault) {
            return Err(LauncherFailure::new(format!("The test says so: {fault:?}")));
        }
        Ok(())
    }
}

impl Launcher for LauncherInMemory {
    fn held(&self) -> Result<Vec<AttemptRef>, LauncherFailure> {
        self.unless(Fault::Reading)?;
        Ok(self.held.borrow().clone())
    }

    fn start(&self, claim: &HandedClaim) -> Result<(), LauncherFailure> {
        let attempt = claim.attempt_ref();
        self.unless(Fault::Starting(attempt))?;
        let mut held = self.held.borrow_mut();
        if !held.contains(&attempt) {
            held.push(attempt);
            self.acts.borrow_mut().push(Act::Started(claim.clone()));
        }
        Ok(())
    }

    fn remove(&self, attempt: AttemptRef) -> Result<(), LauncherFailure> {
        self.unless(Fault::Removing(attempt))?;
        let mut held = self.held.borrow_mut();
        if held.contains(&attempt) {
            held.retain(|kept| *kept != attempt);
            self.acts.borrow_mut().push(Act::Removed(attempt));
        }
        Ok(())
    }
}
