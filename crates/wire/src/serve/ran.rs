// SPDX-License-Identifier: Apache-2.0
//! What `pool run` answers once a signal has had its runner (of a pool) retire.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Sample;

/// What `pool run` answers once a signal has had its runner (of a pool) retire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PoolRan {
    /// How the runner ended.
    pub ended: RunnerEnd,
}

/// How a runner (of a pool) ended that was asked to, from a set that may grow. What its pool holds runs on either way, for the runner that takes its place to find.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum RunnerEnd {
    /// The server took its `retire`: the pool has no active runner until another registers.
    Retired,
    /// Nothing answered its `retire`, or the server failed at it, and it was made once: the pool may have this one for its active runner still, until another registers.
    RetiredUnheard,
}

impl Sample for PoolRan {
    fn samples() -> Vec<Self> {
        [RunnerEnd::Retired, RunnerEnd::RetiredUnheard]
            .map(|ended| Self { ended })
            .to_vec()
    }
}
