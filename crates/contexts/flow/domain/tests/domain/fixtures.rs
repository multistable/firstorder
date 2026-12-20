// SPDX-License-Identifier: Apache-2.0
//! What the tests build their cases from: the numbers of turns, attempts and sessions, the events of a turn, and the run that a list of events folds into.

use std::num::NonZeroU32;

use firstorder_flow_domain::{Run, fold};
use serde_json::json;
use wire::access::Kind;
use wire::board::{ActorId, CardId, PolicyNumber, Seq, Spot, Via};
use wire::flow::{
    AttemptLost, AttemptNumber, Ending, Loss, Occasion, SessionNumber, Spend, TurnEnded,
    TurnNumber, TurnStarted, TurnStopping, UsdMicros,
};
use wire::log::{Entry, Event};
use wire::{Open, Time};

/// Returns the turn numbered `n`.
pub(crate) fn turn(n: u32) -> TurnNumber {
    TurnNumber::new(NonZeroU32::new(n).unwrap())
}

/// Returns the attempt numbered `n`.
pub(crate) fn attempt(n: u32) -> AttemptNumber {
    AttemptNumber::new(NonZeroU32::new(n).unwrap())
}

/// Returns the session numbered `n`.
pub(crate) fn session(n: u32) -> SessionNumber {
    SessionNumber::new(NonZeroU32::new(n).unwrap())
}

/// Returns the number `n` of a line (of the log).
pub(crate) fn seq(n: u64) -> Seq {
    Seq::new(n).unwrap()
}

/// Returns the start of turn `n` in session `s` of `kind`, the card's first turn of its kind.
pub(crate) fn started(n: u32, s: u32, kind: Kind) -> Event {
    Event::TurnStarted(TurnStarted {
        turn: turn(n),
        session: session(s),
        kind: Open::Known(kind),
        occasion: Open::Known(Occasion::First),
    })
}

/// Returns the loss of attempt `a` of turn `n`, as `how` says.
pub(crate) fn lost(n: u32, a: u32, how: Loss) -> Event {
    Event::AttemptLost(AttemptLost {
        turn: turn(n),
        attempt: attempt(a),
        how: Open::Known(how),
    })
}

/// Returns the program's asking attempt `a` of turn `n` to stop.
pub(crate) fn stopping(n: u32, a: u32) -> Event {
    Event::TurnStopping(TurnStopping {
        turn: turn(n),
        attempt: attempt(a),
    })
}

/// Returns the end of turn `n` by its attempt `a`, as `how` says, at a cost of $2, naming no line (of the log) that its session read through, as an end that brought no result does.
pub(crate) fn ended(n: u32, a: u32, how: Ending) -> Event {
    Event::TurnEnded(TurnEnded {
        turn: turn(n),
        attempt: attempt(a),
        how: Open::Known(how),
        spend: Spend {
            usd_micros: UsdMicros::new(2_000_000).unwrap(),
        },
        read_through: None,
    })
}

/// Returns the end of turn `n` by its attempt `a` in a way that a newer program writes, `newer`, with a result that read through the line (of the log) numbered `read_through`, at no cost.
pub(crate) fn newer_end(n: u32, a: u32, read_through: u64) -> Event {
    Event::TurnEnded(TurnEnded {
        turn: turn(n),
        attempt: attempt(a),
        how: Open::Unknown(json!("newer")),
        spend: Spend {
            usd_micros: UsdMicros::new(0).unwrap(),
        },
        read_through: Some(seq(read_through)),
    })
}

/// Returns the entry that writes `event` about the card of the tests, numbered `n`, by the program itself, under the first policy.
pub(crate) fn entry(n: u64, event: Event) -> Entry {
    let card: CardId = "00000000-0000-0000-0000-000000000100".parse().unwrap();
    let actor: ActorId = "00000000-0000-0000-0000-000000000009".parse().unwrap();
    let at: Time = serde_json::from_value(json!("2026-12-20T12:00:00Z")).unwrap();
    Entry {
        seq: seq(n),
        spot: Some(Spot {
            card,
            revision: NonZeroU32::new(u32::try_from(n).unwrap()).unwrap(),
        }),
        at,
        actor,
        via: Open::Known(Via::Engine),
        event,
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    }
}

/// Returns the run that `events` fold into, from the run of a card on which nothing happened, each written as an entry numbered from 1 in its order.
pub(crate) fn folded(events: &[Event]) -> Run {
    events
        .iter()
        .zip(1..)
        .map(|(event, n)| entry(n, event.clone()))
        .fold(Run::default(), |run, entry| fold(run, &entry))
}
