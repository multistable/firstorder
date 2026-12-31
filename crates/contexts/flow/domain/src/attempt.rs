// SPDX-License-Identifier: Apache-2.0
//! Where a turn's attempt is, from when it is offered until it is known to be gone, and what each thing that the program learns of it makes of it, as the flow's page's table of an attempt says.
//!
//! An attempt is gone only where something says that nothing of it still runs: a return by its runner (of a pool), a call of its pool that no longer lists it, or the word of what ran it that it has ended. A stop and a lapse only ask it to go. So the next attempt of its turn, which is offered only once the one before is gone, never works beside it, and no clock decides that.

use wire::Time;
use wire::flow::{AttemptRef, Loss, ReturnedLoss, Spend, UsdMicros};

use crate::pool::Listing;
use crate::turn::Phase;

/// Where a turn's attempt is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attempt {
    /// It is offered, and no pool has claimed it: it waits in the queue (of offers).
    Offered,
    /// A pool claimed it, and it has not been heard to run.
    Claimed,
    /// It has been heard to run.
    Started,
    /// The program asked it to go, by a stop or since its claim lapsed, and it is not yet known to be gone.
    Leaving,
}

/// An attempt, as the store keeps it from its offer until it is withdrawn (of an offer) or known to be gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptAttempt {
    /// The attempt, by its card, its turn and its number.
    pub attempt: AttemptRef,
    /// Where it is, as the store tells: a claimed attempt is started from its first report on, whether or not its card's log says so yet.
    pub is: Attempt,
    /// When its claim was last heard of, from which [`lapses_at`](crate::lapses_at) counts. None where no pool claimed it.
    pub heard: Option<Time>,
    /// Since when it is stopped. None where no stop asked it to go: a leaving attempt with none is leaving since its claim lapsed.
    pub stopped: Option<Time>,
    /// What it had spent at its last report. None where it reported nothing yet, so that its next report is its first.
    pub spent: Option<UsdMicros>,
}

impl KeptAttempt {
    /// Returns the phase of its turn, as far as the store tells: stopping once a stop asked the attempt to go.
    pub(crate) const fn phase(&self) -> Phase {
        match self.stopped {
            Some(_) => Phase::Stopping,
            None => Phase::Going,
        }
    }

    /// Returns what the attempt had spent when it was last heard of, which is what its last report said. None where it reported nothing, since nothing else that is told of an attempt says it, but its end.
    #[must_use]
    pub fn spend(&self) -> Option<Spend> {
        self.spent.map(|usd_micros| Spend { usd_micros })
    }

    /// Returns what the attempt has spent, where a call now says `told`: the greater of that and what its last report said, since what was spent is never less later, so that of two calls that cross on their way, neither takes back what the other said.
    #[must_use]
    pub fn grown(&self, told: &Spend) -> Spend {
        Spend {
            usd_micros: told.usd_micros.max(self.spent.unwrap_or_default()),
        }
    }
}

/// Why an attempt is not live: as the first of these that is so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotLive {
    /// The store keeps no claimed attempt of its number: it is gone, or no pool has claimed it.
    Gone,
    /// A stop asked it to go, whether or not its claim had lapsed before.
    Stopped,
    /// Its claim lapsed, and no stop asked it to go.
    Lapsed,
}

/// Returns nothing where `kept`, what the store keeps under an attempt's number, is live: a claimed attempt that nothing has asked to go, heard to run or not. What runs an attempt may act for it only while it is.
///
/// It says what the store has, and no more: an attempt that is gone in fact is live until the engine has taken a word that says so, or has marked it to go.
///
/// # Errors
///
/// Why it is not.
pub const fn live(kept: Option<&KeptAttempt>) -> Result<(), NotLive> {
    let Some(kept) = kept else {
        return Err(NotLive::Gone);
    };
    match kept.is {
        Attempt::Offered => Err(NotLive::Gone),
        Attempt::Claimed | Attempt::Started => Ok(()),
        Attempt::Leaving => match kept.phase() {
            Phase::Stopping => Err(NotLive::Stopped),
            Phase::Going => Err(NotLive::Lapsed),
        },
    }
}

/// Where a turn's attempt that runs is, as its card's log has it, which the run keeps. A pool may have claimed the attempt before the line of its claim is written, so of an attempt that is started or leaving it says whether that line is in the log; an attempt that is offered has none, and a claimed one is so by that line. It is a type apart from [`Attempt`], so that what the log has of an attempt is never given for where the attempt is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoggedAttempt {
    /// It is offered, and no line says more of it.
    Offered,
    /// Its claim is written, and it has not been heard to run.
    Claimed,
    /// It has been heard to run.
    Started(ClaimLine),
    /// The program asked it to go, by a stop.
    Leaving(ClaimLine),
}

/// Whether the line of an attempt's claim is in its card's log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimLine {
    /// It is not: no pool claimed the attempt, or one did and its line is still to be written.
    Unwritten,
    /// It is.
    Written,
}

/// What a thing that the program learns of an attempt makes of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Afterwards {
    /// The attempt is now as this says.
    Is(Attempt),
    /// Its pool's call shows that the claim never reached it, so that the attempt never ran: it is handed out again, to the same pool.
    HandedAgain,
    /// It is withdrawn (of an offer), since no pool had claimed it: nothing ran, and nothing was lost.
    Withdrawn,
    /// The attempt is known to be gone, taken as this says.
    Gone(Loss),
    /// It went while its turn was stopping, whether the stop or an earlier lapse of its claim asked it to go: its turn ends, stopped, and no loss is written.
    Stopped,
}

impl LoggedAttempt {
    /// Returns the attempt once the line of its claim is written: claimed where it was offered, and where it was otherwise.
    pub(crate) const fn claimed(self) -> Self {
        match self {
            Self::Offered | Self::Claimed => Self::Claimed,
            Self::Started(_) => Self::Started(ClaimLine::Written),
            Self::Leaving(_) => Self::Leaving(ClaimLine::Written),
        }
    }

    /// Returns the attempt once the line that it was heard to run is written: started, unless it is leaving.
    pub(crate) const fn started(self) -> Self {
        match self {
            Self::Offered => Self::Started(ClaimLine::Unwritten),
            Self::Claimed => Self::Started(ClaimLine::Written),
            Self::Started(_) | Self::Leaving(_) => self,
        }
    }

    /// Returns the attempt once the line that asks it to go is written: leaving, with the line of its claim written or not, as it was.
    pub(crate) const fn leaving(self) -> Self {
        match self {
            Self::Offered => Self::Leaving(ClaimLine::Unwritten),
            Self::Claimed => Self::Leaving(ClaimLine::Written),
            Self::Started(claim) | Self::Leaving(claim) => Self::Leaving(claim),
        }
    }
}

impl Attempt {
    /// Returns what a pool's claim makes of the attempt: an attempt still offered is claimed, and an attempt already claimed stays as it is.
    #[must_use]
    pub const fn claimed(self) -> Afterwards {
        match self {
            Self::Offered => Afterwards::Is(Self::Claimed),
            Self::Claimed | Self::Started | Self::Leaving => Afterwards::Is(self),
        }
    }

    /// Returns what being heard to run makes of the attempt: it is started, unless it is leaving, which nothing it says undoes.
    #[must_use]
    pub const fn started(self) -> Afterwards {
        match self {
            Self::Offered | Self::Claimed | Self::Started => Afterwards::Is(Self::Started),
            Self::Leaving => Afterwards::Is(self),
        }
    }

    /// Returns what a stop makes of the attempt: an attempt still offered is withdrawn (of an offer), and a claimed attempt is asked to go.
    #[must_use]
    pub const fn stopped(self) -> Afterwards {
        match self {
            Self::Offered => Afterwards::Withdrawn,
            Self::Claimed | Self::Started | Self::Leaving => Afterwards::Is(Self::Leaving),
        }
    }

    /// Returns what the lapse of its claim makes of the attempt: it is asked to go. An attempt still offered holds no claim, and does not lapse.
    #[must_use]
    pub const fn lapsed(self) -> Afterwards {
        match self {
            Self::Offered => Afterwards::Is(self),
            Self::Claimed | Self::Started | Self::Leaving => Afterwards::Is(Self::Leaving),
        }
    }

    /// Returns what a return of it by its runner (of a pool), taken as `how` says, makes of the attempt: a claimed attempt is gone so. An attempt still offered is held by no runner (of a pool), and a return of it changes nothing.
    #[must_use]
    pub const fn returned(self, how: ReturnedLoss) -> Afterwards {
        match self {
            Self::Offered => Afterwards::Is(self),
            Self::Claimed | Self::Started | Self::Leaving => Afterwards::Gone(match how {
                ReturnedLoss::NeverStarted => Loss::NeverStarted,
                ReturnedLoss::Crashed => Loss::Crashed,
                ReturnedLoss::Preempted => Loss::Preempted,
                ReturnedLoss::Unreachable => Loss::Unreachable,
            }),
        }
    }

    /// Returns what a call of its pool that names every attempt that the pool holds, and not this one, makes of it, where the pool's calls have listed it as `listing` says, while its turn is in `phase`. A claim that no call has listed never reached the pool, and is handed out again; one that a call listed has gone, vanished, and so has an attempt that was heard to run, listed or not, since its claim reached its pool. A leaving attempt has gone as it was asked, whether or not a call listed it: while its turn is going, only the lapse of its claim asked it to go, and it is lost, lapsed; while its turn is stopping, its turn ends, stopped, whether the stop or an earlier lapse of its claim asked it to go. An attempt still offered is no pool's to list.
    #[must_use]
    pub const fn not_named(self, listing: Listing, phase: Phase) -> Afterwards {
        match self {
            Self::Offered => Afterwards::Is(self),
            Self::Claimed => match listing {
                Listing::Unlisted => Afterwards::HandedAgain,
                Listing::Listed => Afterwards::Gone(Loss::Vanished),
            },
            Self::Started => Afterwards::Gone(Loss::Vanished),
            Self::Leaving => match phase {
                Phase::Going => Afterwards::Gone(Loss::Lapsed),
                Phase::Stopping => Afterwards::Stopped,
            },
        }
    }
}
