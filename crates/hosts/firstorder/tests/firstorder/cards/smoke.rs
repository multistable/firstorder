// SPDX-License-Identifier: Apache-2.0
//! `smoke` of the built program over a served one whose organisation has no pool, so that no walk passes there: how it fails, with an engine and with none; that a signal ends it; and that its card is closed each time. And how long it waits, beside the times of the flow that the command line's prose gives.

use std::time::Duration;

use cli::testing::longest_wait;
use flow_domain::{LAPSES_AFTER_MINUTES, LEASE_SECONDS, RENEW_SECONDS};
use serde_json::{Value, json};
use wire::Step;

use super::served::{commanded, commanding};
use crate::calls::{Served, served};
use crate::policy::folder;
use crate::running::Running;
use crate::schema::admitted;
use crate::serve::{beating, engine_of, fresh, halted, heard_out};

/// The schema of `smoke`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../../contracts/smoke.json");

/// Starts `smoke` against `server`, with `more` after its two flags, and returns it once it said that its card was created.
fn created(server: &Served, more: &[&str]) -> Running {
    let words = ["smoke", "--board", "fo", "--pool", "scripted"];
    let mut running = Running::reading(&mut commanding(server, &[&words, more].concat()));
    let line = running.line().expect("the program says a step in time");
    let said: Value = serde_json::from_str(&line).unwrap_or_default();
    assert_eq!(
        (&said["said"], &said["step"]),
        (&json!("step"), &json!("created")),
        "{line}"
    );
    running
}

/// Holds `ended`, how a walk of `created` ended, to a failure for `reason` that came no further than the card's creation, and whose card is closed on `server`.
fn assert_failed(
    server: &Served,
    ended: (Option<i32>, Value, Vec<Value>, Vec<String>),
    reason: &str,
) {
    let (exit, answer, said, errors) = ended;
    let error = &answer["error"];

    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        (exit, &error["code"], &error["reason"]),
        (Some(6), &json!("smoke_failed"), &json!(reason)),
        "{answer}"
    );
    let steps = error["details"]["steps"].as_array().unwrap();
    assert_eq!((steps.len(), &steps[0]["step"]), (1, &json!("created")));
    assert_eq!((said, errors), (Vec::new(), Vec::new()));
    let card = answer["args"]["card"].as_str().unwrap();
    let (_, shown) = commanded(server, &["card", "show", card]);
    let role = &shown["result"]["role"];
    assert_eq!(role, "done", "{shown}");
    assert!(error["details"]["closed"].is_u64(), "{answer}");
}

/// A walk waits for its turn to begin for longer than another engine may take to follow one that stopped, and ends before a claim of its attempt could lapse, so that it neither fails a card that the next engine would have begun nor waits for an attempt that is given up.
///
/// Scenario: the longest wait of each step of a walk is read beside how long flow's lease lasts, how far apart an engine's beats begin, and how long after it was last heard of a claim lapses.
///
/// Expected behavior:
/// - the wait for the turn's beginning is longer than the lease and one beat together;
/// - the six waits together are shorter than a claim's lapse.
#[test]
fn a_walk_outwaits_the_engines_lease_and_ends_before_a_claim_lapses() {
    let another_begins = Duration::from_secs((LEASE_SECONDS + RENEW_SECONDS).into());
    let lapses = Duration::from_mins(LAPSES_AFTER_MINUTES.into());
    let steps = [
        Step::Created,
        Step::Begun,
        Step::Claimed,
        Step::Started,
        Step::Ended,
        Step::Closed,
    ];

    let begun = longest_wait(Step::Begun);
    let walk: Duration = steps.into_iter().map(longest_wait).sum();

    assert!(begun > another_begins, "{begun:?} {another_begins:?}");
    assert!(walk < lapses, "{walk:?} {lapses:?}");
}

/// A walk over a server that begins no turn fails at that step, whether its engine is stopped or its organisation has no pool, and leaves no card open.
///
/// Scenario: the program's front serves the organisation `local`, made on an empty test database with no pool; `smoke` is run with `--within 5` while no engine runs, and again while one does.
///
/// Expected behavior:
/// - each says that its card was created, then answers, as the committed schema of `smoke` admits, and exits 6 `smoke_failed`, with `begun` as its reason;
/// - each names the line by which it closed its card, which `card show` shows as done.
#[tokio::test]
async fn a_walk_where_no_turn_begins_fails_and_closes_its_card() {
    let test = fresh().await;
    let policy = folder("smoke no pool", "OPS", "grace@example.com");
    let server = served(&test, &policy, "smoke no pool", &[]);

    let stopped = heard_out(created(&server, &["--within", "5"]));
    let engine = beating(&mut engine_of(&test));
    let running = heard_out(created(&server, &["--within", "5"]));

    assert_failed(&server, stopped, "begun");
    assert_failed(&server, running, "begun");
    drop((server, engine));
    test.remove().await.unwrap();
}

/// A signal ends a walk between two steps, and its card is closed before the program ends.
///
/// Scenario: the program's front serves the organisation `local`, with no engine; `smoke` is run with no `--within`, and is sent an interrupt once it said that its card was created; and again, and is sent a request to end.
///
/// Expected behavior:
/// - each answers, well before the minute that its next step may take, and exits 6 `smoke_failed`, with `interrupted` as its reason;
/// - each names the line by which it closed its card, which `card show` shows as done.
#[tokio::test]
async fn a_signal_ends_a_walk_and_its_card_is_closed() {
    let test = fresh().await;
    let policy = folder("smoke interrupted", "OPS", "grace@example.com");
    let server = served(&test, &policy, "smoke interrupted", &[]);

    let interrupted = halted(created(&server, &[]), "INT");
    let asked = halted(created(&server, &[]), "TERM");

    assert_failed(&server, interrupted, "interrupted");
    assert_failed(&server, asked, "interrupted");
    drop(server);
    test.remove().await.unwrap();
}
