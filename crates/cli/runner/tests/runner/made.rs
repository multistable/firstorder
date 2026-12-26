// SPDX-License-Identifier: Apache-2.0
//! What the tests make: the runner, a claim of a card's first attempt, and the last time of its order.

use std::num::NonZeroU32;

use firstorder_runner::Runner;
use serde_json::{Value, json};
use wire::board::{CardId, Seconds};
use wire::flow::{AttemptNumber, AttemptRef, HandedClaim, TurnNumber, WorkOrder};
use wire::{Sample, Time};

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

/// Returns the first attempt of the first turn of the card numbered `card`.
pub(crate) fn attempt(card: u128) -> AttemptRef {
    AttemptRef {
        card: CardId::numbered(card),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    }
}

/// Returns the claim of [`attempt`], whose work order is the first sample's, of that card, changed by `change`.
pub(crate) fn claim_with(card: u128, change: impl FnOnce(&mut Value)) -> HandedClaim {
    let mut order = serde_json::to_value(&WorkOrder::samples()[0]).unwrap();
    order["card"] = json!(CardId::numbered(card));
    change(&mut order);
    serde_json::from_value(json!({
        "card": CardId::numbered(card),
        "turn": 1,
        "attempt": 1,
        "attempt_token": format!("the-token-of-{card}"),
        "work_order": order,
    }))
    .unwrap()
}

/// Returns the claim of [`attempt`], whose work order can be used.
pub(crate) fn claim(card: u128) -> HandedClaim {
    claim_with(card, |_| ())
}

/// Returns the last time at which an attempt may be started from the order of [`claim`].
pub(crate) fn last_time() -> Time {
    WorkOrder::samples()[0].not_after
}
