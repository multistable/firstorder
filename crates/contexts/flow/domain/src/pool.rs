// SPDX-License-Identifier: Apache-2.0
//! A pool, where turns run: its room for each kind of session, how it proves itself, and the runner (of a pool) whose calls the program acts on; and, below it, its claim of an attempt, and the pause of an organisation, which stands over all of its pools.

mod claim;
mod pause;

use wire::flow::{RunnerBuild, RunnerId, RunnerVersion};
use wire::object::Id;

pub use claim::{LAPSES_AFTER_MINUTES, Listing, lapses_at};
pub use pause::Pause;

/// How many turns of each kind of session a pool runs at once: its slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slots {
    /// How many builds.
    pub build: u16,
    /// How many investigations.
    pub investigate: u16,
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
    /// Its active runner (of a pool), the last that registered. None until one has. No door retires a runner (of a pool) yet, so nothing here says that the last one retired and left the pool with none, as law 35 of flow's page asks.
    pub active: Option<RunnerId>,
}

/// A runner (of a pool), as it says itself when it registers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runner {
    /// The id that it gives itself.
    pub id: RunnerId,
    /// The release that it runs.
    pub version: RunnerVersion,
    /// The build of that release.
    pub build: RunnerBuild,
}
