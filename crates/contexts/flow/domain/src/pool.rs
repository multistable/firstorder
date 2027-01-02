// SPDX-License-Identifier: Apache-2.0
//! A pool, where turns run: its room for each kind of session, how it proves itself, the audience of a token that proves it, and the runner (of a pool) whose calls the program acts on; and, below it, its claim of an attempt, the order in which the offers (of an attempt) that wait for it go, and the pause of an organisation, which stands over all of its pools.

mod claim;
mod pause;
mod queue;

use wire::access::{Kind, OrganisationId};
use wire::flow::{RunnerBuild, RunnerId, RunnerVersion};
use wire::object::Id;

pub use claim::{
    ClaimedAttempt, GoneAttempt, JudgedClaim, LAPSES_AFTER_MINUTES, Listing, SILENT_AFTER_MINUTES,
    free_slots, judge_claim, lapses_at,
};
pub(crate) use claim::{silent, silent_at};
pub use pause::Pause;
pub use queue::{Queued, claim_order};

/// How many turns of each kind of session a pool runs at once: its slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slots {
    /// How many builds.
    pub build: u16,
    /// How many investigations.
    pub investigate: u16,
}

impl Slots {
    /// Returns each kind of session that this program knows, once, with how many of its turns the pool runs at once: the one list from which whatever counts slots, or finds an offer (of an attempt) for them, takes its kinds. A kind that the program gains, and that is not here, does not compile.
    #[must_use]
    pub const fn by_kind(self) -> [(Kind, u16); 2] {
        // The slots are named in full, so that a count that they gain is given here too.
        let Self { build, investigate } = self;
        [(Kind::Build, build), (Kind::Investigate, investigate)]
    }

    /// Returns the place of how many turns of `kind` the pool runs at once.
    const fn of_mut(&mut self, kind: Kind) -> &mut u16 {
        match kind {
            Kind::Build => &mut self.build,
            Kind::Investigate => &mut self.investigate,
        }
    }
}

/// How a pool proves itself: what its runner (of a pool) shows when it calls the program. Whoever makes the pool answers for the texts, which nothing here judges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proof {
    /// A token that `issuer` signs for `subject`, as a cluster signs one for each program that it runs.
    Issued {
        /// The issuer, by its name.
        issuer: String,
        /// The one subject that it signs the pool's tokens for.
        subject: String,
    },
    /// A token that the program itself gives the pool.
    PoolToken,
}

/// Returns the audience that a token must be for to prove that whoever shows it is the runner (of a pool) of the pool `pool` of `organisation`: a text that names both, so that a token signed for one pool proves itself at no other.
#[must_use]
pub fn pool_audience(organisation: &OrganisationId, pool: &Id) -> String {
    format!("firstorder:{organisation}/pool/{pool}")
}

/// A pool, as its maker says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pool {
    /// Its id, which its maker chooses, and which names it in its organisation alone.
    pub id: Id,
    /// Its slots.
    pub slots: Slots,
    /// How it proves itself.
    pub proof: Proof,
}

/// A pool, as the store keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptPool {
    /// The pool, as its maker said it.
    pub pool: Pool,
    /// Its active runner (of a pool): the last whose `register` the program acted on, though that call was given up. None until one has registered, and none again from when the active one retired until another registers: nothing here tells the two apart.
    pub active: Option<RunnerId>,
}

impl KeptPool {
    /// Returns whether `runner` is the pool's active runner (of a pool), on whose `claim`s and `return`s alone the program is to act. One whose place another took is not, nor one that retired; where the pool has none, no runner (of a pool) is.
    #[must_use]
    pub fn is_active(&self, runner: &RunnerId) -> bool {
        self.active.as_ref() == Some(runner)
    }
}

/// A runner (of a pool), as it says itself in each of its calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runner {
    /// The id that it gives itself.
    pub id: RunnerId,
    /// The release that it runs.
    pub version: RunnerVersion,
    /// The build of that release.
    pub build: RunnerBuild,
}
