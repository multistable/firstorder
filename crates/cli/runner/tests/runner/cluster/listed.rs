// SPDX-License-Identifier: Apache-2.0
//! What the list of a pool tells beside how each attempt stands: the Jobs that are no attempt's, the pods whose session has not begun, and the Jobs that have no pod.

use firstorder_runner::testing::ClusterInMemory;
use firstorder_runner::{AttemptSeen, Unbegun};
use serde_json::json;

use super::{JOBS, NAME, PODS, labels, made, pool, running};
use crate::made::attempt;

/// A Job that is no attempt's hides none: it is passed over and named, whatever it is called, and a pod that says which attempt it is of is held by that, though its Job is no attempt's.
///
/// Scenario: a pool has card 2's attempt, and beside it, each with the pool's labels, a Job that somebody else made, with the name of card 1's attempt and no label of it; one of another name; one by which the pool tries itself, with every label of card 3's attempt and a pod that is labelled so too; and a pod of the first that says that it is card 1's.
///
/// Expected behavior:
/// - the list has card 2's attempt, and card 1's by its pod, and no other;
/// - it names the three Jobs.
#[tokio::test]
async fn a_job_that_is_no_attempts_is_passed_over_and_named() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    made(&asked_by, 2).await;
    let of_the_pool = json!({"firstorder-organisation": "acme", "firstorder-pool": "main"});
    let mut tries_itself = labels(3);
    tries_itself["firstorder-self-test"] = json!("1");
    for (name, labels) in [
        (NAME, &of_the_pool),
        ("nightly", &of_the_pool),
        ("self-test", &tries_itself),
    ] {
        let job = json!({"metadata": {"name": name, "uid": name, "labels": labels}});
        cluster.put(&format!("{JOBS}/{name}"), job);
    }
    for (job, labels) in [(NAME, &labels(1)), ("self-test", &tries_itself)] {
        let owners = json!([{"apiVersion": "batch/v1", "kind": "Job", "name": job, "uid": job}]);
        let pod = json!({
            "metadata": {"name": format!("{job}-0"), "labels": labels, "ownerReferences": owners},
            "status": running(),
        });
        cluster.put(&format!("{PODS}/{job}-0"), pod);
    }

    let seen = asked_by.held().await.unwrap();

    let attempts: Vec<_> = seen.attempts.iter().map(|one| one.held.attempt).collect();
    assert_eq!(attempts, [attempt(2), attempt(1)]);
    assert_eq!(seen.passed_over, [NAME, "nightly", "self-test"]);
}

/// The list tells each pod whose session has not begun, by its name: that a machine took it, or that none did; and then whether its Job is there, which ends it, or is gone, so that a person must. And it tells a Job that has no pod.
///
/// Scenario: a pool has six attempts, each with its Job. Card 1's pod has said nothing; card 2's is said to have no machine; card 3's has one, and waits for its image; card 4's runs; card 5's has one, and the pod of its Job before, which is gone, has none; and card 6's has one, and was over before its session began. And beside them two pods whose Jobs are gone: card 7's, which has no machine, and card 8's, which has one. And card 9's attempt has its Job, and no pod.
///
/// Expected behavior:
/// - the pods of cards 1 and 2 wait, and the older one of card 5's and that of card 7's are left;
/// - those of cards 3 and 8 were taken;
/// - the Job of card 9's is podless;
/// - no other attempt has such a pod.
#[tokio::test]
async fn a_pod_whose_session_has_not_begun_is_told_with_its_attempt() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let scheduled = |said: &str| json!({"phase": "Pending", "conditions": [{"type": "PodScheduled", "status": said}]});
    let mut over = scheduled("True");
    over["phase"] = json!("Failed");
    for (card, pod) in [
        (1, json!({})),
        (2, scheduled("False")),
        (3, scheduled("True")),
        (4, running()),
        (5, scheduled("True")),
        (6, over),
    ] {
        made(&asked_by, card).await;
        cluster.show(attempt(card), json!({}), vec![pod]);
    }
    for (card, has_a_machine) in [(5, "False"), (7, "False"), (8, "True")] {
        let pod = json!({
            "metadata": {"name": format!("left-{card}"), "labels": labels(card)},
            "status": scheduled(has_a_machine),
        });
        cluster.put(&format!("{PODS}/left-{card}"), pod);
    }
    made(&asked_by, 9).await;

    let mut seen = asked_by.held().await.unwrap().attempts;

    seen.sort_by_key(|one| one.held.attempt.card);
    let told = |one: &AttemptSeen| {
        let (how, pod) = match one.unbegun.clone()? {
            Unbegun::Podless(job) => ("podless", job),
            Unbegun::Waits(pod) => ("waits", pod),
            Unbegun::Left(pod) => ("left", pod),
            Unbegun::Taken(pod) => ("taken", pod),
        };
        Some((how, pod.starts_with("left-")))
    };
    let told: Vec<_> = seen.iter().map(told).collect();
    let waits = Some(("waits", false));
    let (left, taken) = (Some(("left", true)), Some(("taken", false)));
    let (without_its_job, podless) = (Some(("taken", true)), Some(("podless", false)));
    assert_eq!(
        told,
        [
            waits,
            waits,
            taken,
            None,
            left,
            None,
            left,
            without_its_job,
            podless
        ]
    );
}
