// SPDX-License-Identifier: Apache-2.0
//! What the program says of a `return` that says why its attempt never started: a log line, since nothing is kept of it.

use flow_application::PoolCalls as _;
use serde_json::{Value, json};
use wire::Open;
use wire::flow::{
    Acknowledged, AttemptRef, ReturnAnswer, ReturnCall, ReturnedLoss, WhyNeverStarted,
};

use super::{Given, POOL, answered, begun, calls, claiming, inbox, offered, order, runner};
use crate::captured::Captured;

/// Answers the `return` of `attempt` by the runner `one` of the pool `main`, which never started for `why`, in a unit at 7 s.
async fn never_started(
    given: &Given<'_>,
    attempt: AttemptRef,
    why: Option<Open<WhyNeverStarted>>,
) -> Option<ReturnAnswer> {
    let by = runner("one");
    let call = ReturnCall {
        runner: by.id,
        version: by.version,
        build: by.build,
        card: attempt.card,
        turn: attempt.turn,
        attempt: attempt.attempt,
        how: ReturnedLoss::NeverStarted,
        why,
    };
    let (main, program) = (POOL.parse().unwrap(), calls(given.both(), 7, given));
    program.take_return(&main, &call).await.unwrap()
}

/// A return that says why its attempt never started is taken as any other, and is one log line, which gives the reason by its code where the program knows it, and none of the caller's own words where it does not.
///
/// Scenario: the attempts of four cards are offered to a pool of 3 slots, and a call claims three. The first is returned since its order's signature was wrong, the second for a reason that this program does not know, the third for none, and the fourth, which was never claimed, since it was too late, while the flow's log lines are kept.
///
/// Expected behavior:
/// - each return is taken, and the inbox holds, of the three that were claimed, the same arrival, which says no reason;
/// - the first, the second and the fourth are a log line each, at `info`, with the organisation, the pool, the attempt, whether it was claimed, and the code `wrong_signature`, `unknown` or `too_late`.
#[tokio::test]
async fn a_return_that_says_why_its_attempt_never_started_is_one_log_line() {
    let (both, lease) = begun(3).await;
    let orders = [1, 2, 3, 4].map(|n| order(&both, n, 1));
    for (seconds, order) in (2..).zip(&orders) {
        assert!(offered(&both, &both.attempts(), seconds, lease, order).await);
    }
    let given = Given::new(&both, lease);
    let claimed = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    let logged = Captured::by(|kept| {
        let logger = tracing_subscriber::fmt().json().flatten_event(true);
        logger.with_writer(kept).finish()
    });

    let whys = [
        Some(Open::Known(WhyNeverStarted::WrongSignature)),
        Some(Open::Unknown(json!("a newer reason"))),
        None,
        Some(Open::Known(WhyNeverStarted::TooLate)),
    ];
    let mut taken = Vec::new();
    for (order, why) in orders.iter().zip(whys) {
        taken.push(never_started(&given, order.attempt_ref(), why).await);
    }
    let lines = logged.lines();
    drop(logged);
    let held = inbox(&both).await;
    both.remove().await;

    assert!(claimed.unwrap().is_some());
    let acknowledged = Some(ReturnAnswer::Acknowledged(Acknowledged::default()));
    assert_eq!(taken, [acknowledged; 4]);
    let told: Vec<_> = held.into_iter().skip(3).map(|(_, body)| body).collect();
    let returned = [0, 1, 2].map(|n: usize| {
        let card = orders[n].card.to_string();
        json!({"card": card, "turn": 1, "attempt": 1, "how": "never_started"})
    });
    assert_eq!(told, returned);
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["event"] == "flow.return")
        .map(|mut line| {
            line.as_object_mut().unwrap().remove("timestamp").unwrap();
            line
        })
        .collect();
    let expected = [
        (0, "returned", "wrong_signature"),
        (1, "returned", "unknown"),
        (3, "not_claimed", "too_late"),
    ]
    .map(|(n, outcome, code): (usize, _, _)| {
        json!({
            "level": "INFO",
            "event": "flow.return",
            "outcome": outcome,
            "org": "local",
            "pool": "main",
            "card": orders[n].card.to_string(),
            "turn": "1",
            "attempt": "1",
            "code": code,
            "target": "firstorder_flow_application::pool::calls",
        })
    });
    assert_eq!(lines, expected);
}
