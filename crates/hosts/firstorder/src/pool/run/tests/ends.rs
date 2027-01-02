// SPDX-License-Identifier: Apache-2.0
//! What ends `pool run` but a signal, and what it does about a session that ended.

use cli::Rested;
use runner::testing::ClusterInMemory;
use serde_json::json;
use wire::{Code, RunnerEnd};

use super::stand_in::StandIn;
use super::{Line, TOKEN, after, claim, job, ran};
use crate::refused::parts;

/// A session that ended is named by the next `claim`, and its Job is removed once that was answered, so that the pool holds it no more; and it is not started again.
///
/// Scenario: a program hands the first `claim` one attempt. As the runner rests after that round, the attempt's session ends by itself, with 0; and a signal comes as it rests after its second round.
///
/// Expected behavior:
/// - the program heard `register`, two `claim`s and `retire`: the first `claim` says that the pool holds nothing, and the second names this attempt;
/// - the attempt's Job stood after the first round and is gone in the end, its session began once, and the runner answers that it `retired`.
#[test]
fn a_session_that_ended_is_told_of_and_then_removed() {
    let line = Line::new("pool-ended", TOKEN);
    let handed = claim(1, &line.engine);
    let attempt = handed.attempt_ref();
    let program = StandIn::handing(vec![vec![handed]]);
    let cluster = ClusterInMemory::controlled();
    let (mut rests, mut stood) = (0, false);

    let ended = ran(
        (&program.address, line.running("acme")),
        &cluster,
        &mut |_| {
            rests += 1;
            match rests {
                1 => Rested::Whole,
                2 => {
                    stood = job(&cluster, attempt).is_some();
                    let at = "2026-12-19T11:00:00Z";
                    let state = json!({"terminated": {"exitCode": 0, "startedAt": at}});
                    let session = json!({"name": "session", "state": state});
                    let pod = json!({"phase": "Succeeded", "containerStatuses": [session]});
                    cluster.show(attempt, json!({}), vec![pod]);
                    Rested::Whole
                }
                _ => Rested::Interrupted,
            }
        },
        &mut |_| true,
    );

    assert_eq!(ended.ok().map(|ran| ran.ended), Some(RunnerEnd::Retired));
    assert_eq!(program.calls(), ["register", "claim", "claim", "retire"]);
    let heard = program.heard();
    assert_eq!(heard[1].body["attempts"], json!([]));
    assert_eq!(heard[2].body["attempts"], json!([attempt]));
    assert!(stood, "the attempt had no Job after the first round");
    assert_eq!(job(&cluster, attempt), None);
    assert_eq!(cluster.begun(attempt).len(), 1);
}

/// A runner whose place another took ends, refused for it, and calls no more, not even to retire, which would be of a runner that is not active.
///
/// Scenario: another runner registers for the pool as this one rests after its own `register`.
///
/// Expected behavior:
/// - it is refused `replaced`, with a fix that says to see that the pool is installed once;
/// - the program heard its `register` and the one `claim` that it answered so.
#[test]
fn a_runner_whose_place_another_took_is_refused_replaced() {
    let line = Line::new("pool-replaced", TOKEN);
    let program = StandIn::handing(Vec::new());

    let ended = ran(
        (&program.address, line.running("acme")),
        &ClusterInMemory::controlled(),
        &mut |_| {
            program.is_taken_by("another");
            Rested::Whole
        },
        &mut |_| true,
    );

    let (code, message, fix, _) = parts(&ended.unwrap_err());
    assert_eq!(code, Code::Replaced);
    assert_eq!(
        message,
        "Another runner registered for the pool `main` of the organisation `acme` in this one's place, so this one calls no more."
    );
    assert!(fix.contains("the pool is installed once"), "{fix}");
    assert_eq!(program.calls(), ["register", "claim"]);
}

/// A runner whose line did not go out retires at once, since nobody who reads its lines would know that it runs.
///
/// Scenario: the line that a runner registered is said to one that answers that it did not go out.
///
/// Expected behavior:
/// - it is refused `bug`, and the program heard its `register` and its `retire`, and no `claim`.
#[test]
fn a_runner_whose_line_did_not_go_out_retires() {
    let line = Line::new("pool-unsaid", TOKEN);
    let program = StandIn::handing(Vec::new());

    let ended = ran(
        (&program.address, line.running("acme")),
        &ClusterInMemory::controlled(),
        &mut after(3),
        &mut |_| false,
    );

    assert_eq!(parts(&ended.unwrap_err()).0, Code::Bug);
    assert_eq!(program.calls(), ["register", "retire"]);
}
