// SPDX-License-Identifier: Apache-2.0
//! A `return` of an attempt that its pool has not claimed: that it is taken, keeps nothing, and is one log line.

use board_ports::ArrivalKind;
use serde_json::{Value, json};
use wire::Open;
use wire::flow::{Acknowledged, ReturnAnswer};

use super::{Given, answered, begun, claiming, handing, hands, inbox, offered, order, returning};
use crate::captured::Captured;

/// A `return` of an attempt that its pool has not claimed is taken, so that its runner (of a pool) removes it, and nothing is kept of it: one log line says that it named no claim of the pool's.
///
/// Scenario: an attempt is offered to the pool `main` and returned before any call claimed it, while the flow's log lines are kept; then a call claims it, and it is returned.
///
/// Expected behavior:
/// - both returns are taken;
/// - the first alone writes a log line, at `info`, with the organisation, the pool and the attempt;
/// - the claim is handed the attempt, and the inbox holds that it was claimed, and that it was returned after.
#[tokio::test]
async fn a_return_of_an_attempt_that_is_not_claimed_is_taken_and_is_one_log_line() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let given = Given::new(&both, lease);
    let logged = Captured::by(|kept| {
        let logger = tracing_subscriber::fmt().json().flatten_event(true);
        logger.with_writer(kept).finish()
    });

    let early = returning(&given, "one", first.attempt_ref()).await;
    let claim = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    let late = returning(&given, "one", first.attempt_ref()).await;
    let lines = logged.lines();
    drop(logged);
    let held = inbox(&both).await;
    both.remove().await;

    let acknowledged = Some(ReturnAnswer::Acknowledged(Acknowledged::default()));
    assert_eq!([early, late], [acknowledged; 2]);
    assert_eq!(claim, Ok(Some(hands(vec![handing(&first, 1)]))));
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["event"] == "flow.return")
        .map(|mut line| {
            line.as_object_mut().unwrap().remove("timestamp").unwrap();
            line
        })
        .collect();
    assert_eq!(
        lines,
        [json!({
            "level": "INFO",
            "event": "flow.return",
            "outcome": "not_claimed",
            "org": "local",
            "pool": "main",
            "card": first.card.to_string(),
            "turn": "1",
            "attempt": "1",
            "target": "firstorder_flow_application::pool::calls",
        })]
    );
    let kinds: Vec<_> = held.into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(
        kinds,
        [ArrivalKind::Claimed, ArrivalKind::Return].map(Open::Known)
    );
}
