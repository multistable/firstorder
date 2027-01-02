// SPDX-License-Identifier: Apache-2.0
//! What the engine keeps in memory from one beat to the next, as one value.

use flow_application::LeaseNumber;
use wire::Time;

use crate::calls::{Back, Calls};
use crate::looks::Looks;
use crate::portion::Rotation;

/// What an engine keeps from one beat to the next: each beat begins by what the one before left here, and leaves here what the next one needs. Empty as the engine starts, which has no lease then; and lost as its program ends, since the rows say all that another engine needs. To drop it ends each call that is in flight where it stands.
#[derive(Default)]
pub struct Memory {
    /// The number of the engine's lease, or none where it has none, as the last beat left it.
    pub mine: Option<LeaseNumber>,
    /// How many beats failed, one after another, up to the last, which each renewal of the lease writes.
    pub(crate) failed_beats: u32,
    /// The organisations in which the engine has yet to look under its lease.
    pub(crate) looks: Looks,
    /// The calls in flight, with those that came back and nobody heard yet, and the end of the forge's rest.
    pub(crate) calls: Calls,
    /// The order in which the organisations take their portions.
    pub(crate) rotation: Rotation,
}

impl Memory {
    /// Returns what an engine keeps that holds the lease numbered `lease`, and nothing else yet: it has looked nowhere under that lease, and no beat of it failed.
    #[must_use]
    pub fn holding(lease: LeaseNumber) -> Self {
        Self {
            mine: Some(lease),
            ..Self::default()
        }
    }

    /// Returns the next call that came back, in the order that they came, once there is one, or none where no call is in flight. Nothing is lost where the wait is dropped.
    pub async fn back(&mut self) -> Option<Back> {
        self.calls.back().await
    }

    /// Returns when the forge's rest ends, by the calls that came back, or none where none of them began one. It holds back each effect whose kind waits for it, and nothing else that the engine does.
    #[must_use]
    pub const fn rest(&self) -> Option<Time> {
        self.calls.rest()
    }
}
