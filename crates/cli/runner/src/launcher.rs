// SPDX-License-Identifier: Apache-2.0
//! The launcher: what runs a pool's attempts where the pool runs turns, and why it did not do what it was asked.

use std::fmt::{self, Display, Formatter};

use client::Stop;
use wire::Code;
use wire::flow::{AttemptRef, HandedClaim, ReturnedLoss};

use crate::Unremoved;

/// What runs a pool's attempts where the pool runs turns. It knows what the pool holds from that place alone, and never from memory, so that a runner that starts again finds what the one before it left.
pub trait Launcher {
    /// Returns every attempt that the pool holds, with how it stands: each from its start until what was started for it is removed, by the runner, or by the place itself once it is long over, whether or not anything of it still runs. One that ended by itself is among them, since an attempt that no call listed, and that a call leaves out, is handed out again, and would be started twice.
    ///
    /// # Errors
    ///
    /// Returns why they could not all be read. Those that could be are never returned alone, since an attempt left out would be taken for gone. A failure that is [`lasting`](LauncherFailure::lasting) ends the runner.
    fn held(&self) -> Result<Vec<Held>, LauncherFailure>;

    /// Starts the attempt of `claim`, from its `work_order` as it came, its attempt token and, where it says when it was handed out, that time; and, where what runs the attempt is to check the order again, from the text that its engine signed, which is then that same order. It starts from nothing else of the claim: the runner has checked who wrote that order, where it can, and one that did hands on no such time. One that the pool holds already is left as it is.
    ///
    /// # Errors
    ///
    /// Returns why the start failed, and then the pool is as it was: it holds nothing of an attempt that it did not hold, and holds still one that it held. The runner hands the attempt back as never started on that word, and its turn may go on with another at once, so a launcher that does not know whether its start took effect finds out, or undoes it, before it says that it failed; where it can do neither, it says that it started, and the next list tells. A start that fails for an attempt that the pool held already would have the runner hand back one that may still run: no program hands out a claim of an attempt that the call named, and a runner starts none where it could not name them all.
    fn start(&self, claim: &HandedClaim) -> Result<(), LauncherFailure>;

    /// Ends what runs of `attempt`, and returns once nothing of it that the launcher can see runs, and the pool no longer holds it. On a machine, that is the attempt's group of processes and whatever holds its output: a process that left the group and closed the output is not seen, and runs on. One that the pool does not hold is removed already.
    ///
    /// # Errors
    ///
    /// Returns why it was not removed, or that it is not gone yet, and then the pool holds it still.
    fn remove(&self, attempt: AttemptRef) -> Result<(), LauncherFailure>;

    /// Removes each of `attempts`, as [`remove`](Self::remove) does one, and returns which are gone and which failed. One that it returns in neither was not asked for, since `in_time` said by then that nothing more is to begin, and the pool may hold it still. A launcher that can end many at once waits for them together, so that they take no longer than one.
    fn remove_all(&self, attempts: &[AttemptRef], in_time: impl Fn() -> bool) -> Removed {
        let mut removed = Removed::default();
        for attempt in attempts.iter().copied().take_while(|_| in_time()) {
            match self.remove(attempt) {
                Ok(()) => removed.gone.push(attempt),
                Err(why) => removed.unremoved.push(Unremoved { attempt, why }),
            }
        }
        removed
    }
}

/// What became of the attempts that a launcher was asked to remove together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Removed {
    /// Each of which nothing runs any more, and which the pool no longer holds.
    pub gone: Vec<AttemptRef>,
    /// Each that was asked for and could not be removed, or is not gone yet, with why: the pool holds it still.
    pub unremoved: Vec<Unremoved>,
}

/// An attempt that a pool holds, and how it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    /// The attempt.
    pub attempt: AttemptRef,
    /// How it stands.
    pub standing: Standing,
}

/// How an attempt that a pool holds stands, a closed set. It decides what a runner does with one that ended, so where a launcher cannot read what became of one, it says that it runs. What runs of an attempt is what its launcher can see of it, as [`Launcher::remove`] says: one that hides what it runs may be said to be lost while it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Something of it still runs, or is yet to.
    Runs,
    /// Nothing of it runs any more, and the launcher knows of no loss: it ended well. One that went with no word of how it ended is lost, as one that crashed is, so that it is returned.
    Ended,
    /// Nothing of it runs any more, and the launcher knows what took it.
    Lost(ReturnedLoss),
}

/// Why a launcher did not do what it was asked, in a sentence for a person: no code tells two of them apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherFailure {
    /// The sentence.
    sentence: String,
    /// What the runner ends with, where the failure may last until a person mends what it says. None where the runner is to go on, since a later round may find it well.
    stop: Option<Box<Stop>>,
}

impl LauncherFailure {
    /// Returns the failure that `sentence` says, which a later round may not meet.
    #[must_use]
    pub const fn new(sentence: String) -> Self {
        Self {
            sentence,
            stop: None,
        }
    }

    /// Returns the failure that `sentence` says, which may last until a person does what `fix` says: a runner whose pool cannot be listed for it ends with both. Some of these pass by themselves within minutes, and end the runner all the same, since whatever keeps it running starts it again, and a start reads anew what it goes by.
    #[must_use]
    pub fn lasting(sentence: String, fix: &str) -> Self {
        let stop = Stop::new(Code::Usage, &sentence, fix);
        Self {
            sentence,
            stop: Some(Box::new(stop)),
        }
    }

    /// Returns what the runner ends with, where the failure may last until a person mends what it says.
    #[must_use]
    pub fn stop(&self) -> Option<&Stop> {
        self.stop.as_deref()
    }
}

impl Display for LauncherFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.sentence)
    }
}
