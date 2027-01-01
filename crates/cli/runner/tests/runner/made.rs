// SPDX-License-Identifier: Apache-2.0
//! What the tests make: the runner, a claim of a card's first attempt, and the last time of its order; and what they read of the calls that the program was given.

use std::num::NonZeroU32;

use firstorder_runner::testing::{Call, ProgramOfAPool};
use firstorder_runner::{Orders, PoolName, Runner, suite};
use serde_json::Value;
use wire::board::Seconds;
use wire::flow::{AttemptRef, HandedClaim, ReturnedLoss, WorkOrder};
use wire::{Sample, Time};

/// The first attempt of the first turn of a card, as the suite's clauses name it.
pub(crate) use firstorder_runner::suite::attempt;

/// Returns the runner `runner-1`, of the release 1.2.3 and its build `1a2b3c4`, of the pool `default` of `acme`, whose calls wait for 30 seconds, and which was given no key to check its work orders by.
pub(crate) fn runner() -> Runner {
    Runner {
        id: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
        pool: PoolName {
            organisation: "acme".parse().unwrap(),
            id: "default".parse().unwrap(),
        },
        waits: Seconds::new(NonZeroU32::new(30).unwrap()),
        orders: Orders::Unchecked,
    }
}

/// Returns the claim of [`attempt`], whose work order is changed by `change`.
pub(crate) fn claim_with(card: u128, change: impl FnOnce(&mut Value)) -> HandedClaim {
    suite::claim_with(attempt(card), change)
}

/// Returns the claim of [`attempt`], whose work order can be used.
pub(crate) fn claim(card: u128) -> HandedClaim {
    suite::claim(attempt(card))
}

/// Returns what each `claim` that `program` was given says that the pool holds, in order.
pub(crate) fn lists(program: &ProgramOfAPool) -> Vec<Option<Vec<AttemptRef>>> {
    program
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            Call::Claim(call) => Some(call.attempts),
            Call::Register(_) | Call::HandBack(_) | Call::Retire(_) => None,
        })
        .collect()
}

/// Returns each attempt that `program` was handed back, in order, with how it was lost.
pub(crate) fn returns(program: &ProgramOfAPool) -> Vec<(AttemptRef, ReturnedLoss)> {
    program
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            Call::HandBack(call) => {
                let attempt = AttemptRef {
                    card: call.card,
                    turn: call.turn,
                    attempt: call.attempt,
                };
                Some((attempt, call.how))
            }
            Call::Register(_) | Call::Claim(_) | Call::Retire(_) => None,
        })
        .collect()
}

/// Returns the last time at which an attempt may be started from the order of [`claim`].
pub(crate) fn last_time() -> Time {
    WorkOrder::samples()[0].not_after
}
