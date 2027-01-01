// SPDX-License-Identifier: Apache-2.0
//! How an attempt stands, read from what a cluster shows of its Job and its pod: each row of what a cluster can show, with the one standing that it is. What a cluster shows is written here as its published documentation has it, and that a real one shows it so is a trial's to say.

use firstorder_runner::Standing;
use firstorder_runner::testing::ClusterInMemory;
use serde_json::{Value, json};
use wire::flow::ReturnedLoss;

use super::{held, made, pool};
use crate::made::attempt;

/// When a session began, or a pod got its node.
const BEGAN: &str = "2026-12-19T11:00:00Z";

/// Returns the status of a pod in `phase`, whose session is as `state` says, and of which each of `conditions` holds since the time beside it.
fn pod(phase: &str, state: &Value, conditions: &[(&str, &str)]) -> Value {
    let conditions: Vec<_> = conditions
        .iter()
        .map(|(name, since)| json!({"type": name, "status": "True", "lastTransitionTime": since}))
        .collect();
    json!({
        "phase": phase,
        "conditions": conditions,
        "containerStatuses": [{"name": "session", "state": state}],
    })
}

/// Returns the state of a session that began and has not ended.
fn running() -> Value {
    json!({"running": {"startedAt": BEGAN}})
}

/// Returns the state of a session that began and ended with `code`.
fn exited(code: i32) -> Value {
    json!({"terminated": {"exitCode": code, "startedAt": BEGAN, "finishedAt": "2026-12-19T11:30:00Z"}})
}

/// Returns the state of a session that waits, for `reason`.
fn waiting(reason: &str) -> Value {
    json!({"waiting": {"reason": reason}})
}

/// Returns the status of a Job of which `condition` holds, for `reason`.
fn over(condition: &str, reason: &str) -> Value {
    json!({"conditions": [{"type": condition, "status": "True", "reason": reason}]})
}

/// Returns the status of a Job that is not over.
fn active() -> Value {
    json!({"active": 1})
}

/// Returns how card 1's attempt stands, where the cluster shows its Job with the status `job`, and a pod of its for each status in `pods`.
async fn standing(job: Value, pods: Vec<Value>) -> Standing {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    made(&asked_by, 1).await;
    cluster.show(attempt(1), job, pods);
    let held = held(&asked_by).await.unwrap();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].attempt, attempt(1));
    held[0].standing
}

/// Holds each of `rows`, what is shown, its Job and its pods, to the standing `expected`.
async fn assert_each_stands(expected: Standing, rows: Vec<(&str, Value, Vec<Value>)>) {
    for (shown, job, pods) in rows {
        assert_eq!(standing(job, pods).await, expected, "{shown}");
    }
}

/// An attempt runs until the cluster says what became of it: a pod that is not over may still begin, whatever time has passed, and whatever the cluster says that is not known here is no end.
///
/// Scenario: a cluster shows an attempt's Job as each row says.
///
/// Expected behavior:
/// - each time, the attempt runs.
#[tokio::test]
async fn an_attempt_runs_until_the_cluster_says_what_became_of_it() {
    let got_a_node = [("PodScheduled", BEGAN)];
    let taken_back = [("DisruptionTarget", "2026-12-19T11:59:00Z")];
    let no_node = json!({
        "phase": "Pending",
        "conditions": [{
            "type": "PodScheduled",
            "status": "False",
            "reason": "Unschedulable",
            "lastTransitionTime": BEGAN,
        }],
    });
    let rows = vec![
        ("a Job that no controller has seen", json!({}), vec![]),
        ("a Job whose pod is not made yet", active(), vec![]),
        ("a pod that has said nothing", active(), vec![json!({})]),
        ("a pod that no node takes", active(), vec![no_node]),
        (
            "a pod that got its node long ago, and says nothing of its session",
            active(),
            vec![pod("Pending", &json!({}), &got_a_node)],
        ),
        (
            "an image that is not pulled, long after its pod got a node",
            active(),
            vec![pod("Pending", &waiting("ImagePullBackOff"), &got_a_node)],
        ),
        (
            "a Secret that is not there, long after its pod got a node",
            active(),
            vec![pod("Pending", &waiting("ContainerCreating"), &got_a_node)],
        ),
        (
            "a session that runs",
            active(),
            vec![pod("Running", &running(), &got_a_node)],
        ),
        (
            "a pod that runs, and says nothing of its session",
            active(),
            vec![pod("Running", &json!({}), &got_a_node)],
        ),
        (
            "a session that ended with 1, whose pod has not said so yet",
            active(),
            vec![pod("Running", &exited(1), &got_a_node)],
        ),
        (
            "a node of which nothing is heard",
            active(),
            vec![pod("Unknown", &waiting("ContainerCreating"), &got_a_node)],
        ),
        (
            "a phase that is not known here",
            active(),
            vec![pod("Paused", &json!({}), &got_a_node)],
        ),
        (
            "a pod that is taken back, and still runs",
            active(),
            vec![pod("Running", &running(), &taken_back)],
        ),
        (
            "a pod that is taken back, whose session ended, and which the cluster has not given up",
            active(),
            vec![pod("Running", &exited(143), &taken_back)],
        ),
        (
            "a Job that is past its deadline, whose session has its grace",
            over("Failed", "DeadlineExceeded"),
            vec![pod("Running", &running(), &[])],
        ),
        (
            "a Job that is past its deadline, whose pod waits for a node still",
            over("Failed", "DeadlineExceeded"),
            vec![json!({"phase": "Pending"})],
        ),
    ];
    assert_each_stands(Standing::Runs, rows).await;
}

/// An attempt whose session ended with 0 ended well, whatever became of its pod then.
///
/// Scenario: a cluster shows an attempt's Job as each row says.
///
/// Expected behavior:
/// - each time, the attempt ended.
#[tokio::test]
async fn an_attempt_whose_session_ended_with_0_ended() {
    let taken_back = [("DisruptionTarget", "2026-12-19T11:59:00Z")];
    let rows = vec![
        (
            "a pod that succeeded",
            over("Complete", "CompletionsReached"),
            vec![pod("Succeeded", &exited(0), &[])],
        ),
        (
            "a pod that has not said so yet",
            active(),
            vec![pod("Running", &exited(0), &[])],
        ),
        (
            "a pod that was taken back after its session ended",
            over("Failed", "PodFailurePolicy"),
            vec![pod("Failed", &exited(0), &taken_back)],
        ),
        (
            "a Job that is complete, whose pod is gone",
            over("Complete", "CompletionsReached"),
            vec![],
        ),
    ];
    assert_each_stands(Standing::Ended, rows).await;
}

/// An attempt whose session began and ended in any other way crashed, one that the cluster ended for what it used itself among them, and one whose end nobody can read any more is told as crashed too.
///
/// Scenario: a cluster shows an attempt's Job as each row says.
///
/// Expected behavior:
/// - each time, the attempt was lost, crashed.
#[tokio::test]
async fn an_attempt_whose_session_failed_crashed() {
    let mut evicted = pod("Failed", &exited(137), &[]);
    evicted["reason"] = json!("Evicted");
    let mut not_taken_back = pod("Failed", &exited(1), &[]);
    not_taken_back["conditions"] = json!([{"type": "DisruptionTarget", "status": "False"}]);
    let mut past_its_deadline = over("Failed", "DeadlineExceeded");
    past_its_deadline["failed"] = json!(1);
    let mut succeeded_in_its_grace = over("Failed", "DeadlineExceeded");
    succeeded_in_its_grace["succeeded"] = json!(1);
    let rows = vec![
        (
            "a session that ended with 1",
            active(),
            vec![pod("Failed", &exited(1), &[])],
        ),
        (
            "a session that a signal ended",
            over("Failed", "BackoffLimitExceeded"),
            vec![pod("Failed", &exited(137), &[])],
        ),
        (
            "a pod that is evicted for what it used itself",
            active(),
            vec![evicted],
        ),
        (
            "a pod of which it is said that it is not taken back",
            active(),
            vec![not_taken_back],
        ),
        (
            "a pod that failed, whose session was last seen as it ran",
            active(),
            vec![pod("Failed", &running(), &[])],
        ),
        (
            "a Job past its deadline, whose pod is gone",
            past_its_deadline,
            vec![],
        ),
        (
            "a Job past its deadline, whose pod succeeded and is gone: told as crashed, since nobody can read its end any more",
            succeeded_in_its_grace,
            vec![],
        ),
        (
            "a Job that failed for a reason not known here, whose pod is gone",
            over("Failed", "Another"),
            vec![],
        ),
    ];
    assert_each_stands(Standing::Lost(ReturnedLoss::Crashed), rows).await;
}

/// An attempt whose session never began never started, once its pod is over, or its Job with no pod made.
///
/// Scenario: a cluster shows an attempt's Job as each row says.
///
/// Expected behavior:
/// - each time, the attempt was lost, never started.
#[tokio::test]
async fn an_attempt_whose_session_never_began_never_started() {
    let no_time = "1970-01-01T00:00:00Z";
    let rows = vec![
        (
            "a pod that its node refused",
            active(),
            vec![json!({"phase": "Failed", "reason": "OutOfcpu"})],
        ),
        (
            "a pod that ended with no session begun, and is said to have succeeded",
            active(),
            vec![json!({"phase": "Succeeded"})],
        ),
        (
            "a session of which only an end is known",
            active(),
            vec![pod(
                "Failed",
                &json!({"terminated": {"exitCode": 137}}),
                &[],
            )],
        ),
        (
            "a session that could not start, whose start is said to be the first second of 1970",
            active(),
            vec![pod(
                "Failed",
                &json!({"terminated": {"exitCode": 128, "startedAt": no_time}}),
                &[],
            )],
        ),
        (
            "a Job past its deadline that made no pod",
            over("Failed", "DeadlineExceeded"),
            vec![],
        ),
    ];
    assert_each_stands(Standing::Lost(ReturnedLoss::NeverStarted), rows).await;
}

/// An attempt whose pod the cluster took back was preempted, whether its session began or not, and did not crash: evicted to make room, drained with its node, or gone with it.
///
/// Scenario: a cluster shows an attempt's Job as each row says.
///
/// Expected behavior:
/// - each time, the attempt was lost, preempted.
#[tokio::test]
async fn an_attempt_whose_pod_was_taken_back_was_preempted() {
    let taken_back = [("DisruptionTarget", "2026-12-19T11:59:00Z")];
    let rows = vec![
        (
            "a pod that was evicted, whose session a signal ended",
            active(),
            vec![pod("Failed", &exited(143), &taken_back)],
        ),
        (
            "a pod whose node is gone, and whose session was last seen as it ran",
            active(),
            vec![pod("Failed", &running(), &taken_back)],
        ),
        (
            "a pod that was taken back before its session began",
            over("Failed", "PodFailurePolicy"),
            vec![pod("Failed", &waiting("ContainerCreating"), &taken_back)],
        ),
        (
            "a pod that was taken back, of whose session only an end is known",
            active(),
            vec![pod(
                "Failed",
                &json!({"terminated": {"exitCode": 137}}),
                &taken_back,
            )],
        ),
        (
            "a Job that failed since its pod was taken back, whose pod is gone",
            over("Failed", "PodFailurePolicy"),
            vec![],
        ),
    ];
    assert_each_stands(Standing::Lost(ReturnedLoss::Preempted), rows).await;
}

/// Where a cluster made a second pod for a Job, as it may, the attempt runs while either does, and ended well where either did.
///
/// Scenario: a cluster shows an attempt's Job with two pods, as each row says.
///
/// Expected behavior:
/// - beside one that runs, one that crashed does not end the attempt;
/// - beside one that ended with 0, one that crashed does not lose it;
/// - where both are lost, it is lost as the first is.
#[tokio::test]
async fn an_attempt_of_two_pods_runs_while_either_does() {
    let crashed = pod("Failed", &exited(1), &[]);
    let refused = json!({"phase": "Failed", "reason": "OutOfcpu"});

    let beside_a_running = standing(
        active(),
        vec![crashed.clone(), pod("Running", &running(), &[])],
    )
    .await;
    let beside_an_ended = standing(
        active(),
        vec![crashed.clone(), pod("Succeeded", &exited(0), &[])],
    )
    .await;
    let both_lost = standing(active(), vec![crashed, refused]).await;

    assert_eq!(beside_a_running, Standing::Runs);
    assert_eq!(beside_an_ended, Standing::Ended);
    assert_eq!(both_lost, Standing::Lost(ReturnedLoss::Crashed));
}
