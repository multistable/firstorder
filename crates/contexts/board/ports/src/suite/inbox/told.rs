// SPDX-License-Identifier: Apache-2.0
//! What the clauses of the inbox keep: arrivals of an attempt, each told with a word that its body holds, so that a clause says which of two it read back; and that word, read from an arrival as it was kept.

use std::num::NonZeroU32;

use serde_json::Value;
use wire::Open;
use wire::board::CardId;
use wire::flow::{
    AttemptArrival, AttemptNumber, AttemptRef, ClaimedArrival, GoneArrival, ReturnArrival,
    TurnNumber,
};

use crate::suite::given::sure;
use crate::{Arrival, KeptArrival};

/// Returns the attempt of a card, a turn and an attempt, by their numbers.
fn attempt((card, turn, attempt): (u8, u8, u8)) -> AttemptRef {
    let from_one = |n: u8| sure(NonZeroU32::new(n.into()).ok_or(n), "a number from 1");
    AttemptRef {
        card: CardId::numbered(card.into()),
        turn: TurnNumber::new(from_one(turn)),
        attempt: AttemptNumber::new(from_one(attempt)),
    }
}

/// Returns what is told of a claim of the attempt `of`, by its card, its turn and its number, whose runner (of a pool) is `word`.
pub(super) fn claim_of(of: (u8, u8, u8), word: &str) -> ClaimedArrival {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt(of);
    ClaimedArrival {
        card,
        turn,
        attempt,
        pool: sure("main".parse(), "a pool's id"),
        runner: sure(word.parse(), "a runner's id"),
    }
}

/// Returns the arrival that says that the attempt `of` was claimed, told with `word` and no trace.
pub(super) fn claimed(of: (u8, u8, u8), word: &str) -> Arrival {
    Arrival::of_attempt(AttemptArrival::Claimed(claim_of(of, word)), None)
}

/// Returns the arrival that says that the attempt `of` is gone, told with `word` as what took it, and no trace.
pub(super) fn gone(of: (u8, u8, u8), word: &str) -> Arrival {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt(of);
    let told = GoneArrival {
        card,
        turn,
        attempt,
        how: Some(Open::Unknown(word.into())),
    };
    Arrival::of_attempt(AttemptArrival::Gone(told), None)
}

/// Returns the arrival that says that the attempt `of` was given back, told with `word` as what took it, and no trace.
pub(super) fn returned(of: (u8, u8, u8), word: &str) -> Arrival {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt(of);
    let told = ReturnArrival {
        card,
        turn,
        attempt,
        how: Open::Unknown(word.into()),
    };
    Arrival::of_attempt(AttemptArrival::Return(told), None)
}

/// Returns the claim of the first attempt of the card numbered `card`, told with `word`.
pub(super) fn claim(card: u8, word: &str) -> Arrival {
    claimed((card, 1, 1), word)
}

/// Returns the word that `kept` was told with: its body's runner (of a pool), or what took its attempt.
pub(super) fn word(kept: &KeptArrival) -> String {
    let body: Value = sure(serde_json::from_str(&kept.body), "a body");
    let word = body.get("runner").or_else(|| body.get("how"));
    word.and_then(Value::as_str).unwrap_or_default().to_owned()
}
