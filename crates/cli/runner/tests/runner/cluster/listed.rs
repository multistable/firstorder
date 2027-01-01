// SPDX-License-Identifier: Apache-2.0
//! What the list of a pool tells beside how each attempt stands: the Jobs that are no attempt's, and the pods that no machine took.

use firstorder_runner::testing::ClusterInMemory;
use firstorder_runner::{AttemptSeen, Untaken};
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

/// The list tells each pod that no machine took yet, by its name, and whether its Job is there, which ends it, or is gone, so that a person must.
///
/// Scenario: a pool has five attempts, each with its Job. Card 1's pod has said nothing; card 2's is said to have no machine; card 3's has one, and waits for its image; card 4's runs; and card 5's has one, and the pod of its Job before, which is gone, has none. And beside them a pod of card 6's, which has no machine, and whose Job is gone.
///
/// Expected behavior:
/// - the pods of cards 1 and 2 wait, and the older one of card 5's and that of card 6's are left;
/// - no other attempt has such a pod.
#[tokio::test]
async fn a_pod_that_no_machine_took_is_told_with_its_attempt() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let scheduled = |said: &str| json!({"phase": "Pending", "conditions": [{"type": "PodScheduled", "status": said}]});
    for (card, pod) in [
        (1, json!({})),
        (2, scheduled("False")),
        (3, scheduled("True")),
        (4, running()),
        (5, scheduled("True")),
    ] {
        made(&asked_by, card).await;
        cluster.show(attempt(card), json!({}), vec![pod]);
    }
    for card in [5, 6] {
        let pod = json!({
            "metadata": {"name": format!("left-{card}"), "labels": labels(card)},
            "status": scheduled("False"),
        });
        cluster.put(&format!("{PODS}/left-{card}"), pod);
    }

    let mut seen = asked_by.held().await.unwrap().attempts;

    seen.sort_by_key(|one| one.held.attempt.card);
    let waits = |one: &AttemptSeen| match one.untaken.clone()? {
        Untaken::Waits(pod) => Some(("waits", pod.starts_with("fo-"))),
        Untaken::Left(pod) => Some(("left", pod.starts_with("left-"))),
    };
    let told: Vec<_> = seen.iter().map(waits).collect();
    let (waits, left) = (Some(("waits", true)), Some(("left", true)));
    assert_eq!(told, [waits, waits, None, None, left, left]);
}
