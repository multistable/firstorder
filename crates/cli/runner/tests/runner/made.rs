// SPDX-License-Identifier: Apache-2.0
//! What the tests make: the runner, a claim of a card's first attempt, and the last time of its order.

use std::num::NonZeroU32;

use firstorder_runner::{Runner, suite};
use serde_json::Value;
use wire::board::Seconds;
use wire::flow::{HandedClaim, WorkOrder};
use wire::{Sample, Time};

/// The first attempt of the first turn of a card, as the suite's clauses name it.
pub(crate) use firstorder_runner::suite::attempt;

/// Returns the runner `runner-1`, of the release 1.2.3 and its build `1a2b3c4`, of the pool `default` of `acme`, whose calls wait for 30 seconds.
pub(crate) fn runner() -> Runner {
    Runner {
        id: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
        org: "acme".parse().unwrap(),
        pool: "default".to_owned().try_into().unwrap(),
        waits: Seconds::new(NonZeroU32::new(30).unwrap()),
    }
}

/// Returns the claim of [`attempt`], whose work order is changed by `change`.
pub(crate) fn claim_with(card: u128, change: impl FnOnce(&mut Value)) -> HandedClaim {
    let mut handed = serde_json::to_value(claim(card)).unwrap();
    change(&mut handed["work_order"]);
    serde_json::from_value(handed).unwrap()
}

/// Returns the claim of [`attempt`], whose work order can be used.
pub(crate) fn claim(card: u128) -> HandedClaim {
    suite::claim(attempt(card))
}

/// Returns the last time at which an attempt may be started from the order of [`claim`].
pub(crate) fn last_time() -> Time {
    WorkOrder::samples()[0].not_after
}
