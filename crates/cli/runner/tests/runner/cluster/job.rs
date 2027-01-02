// SPDX-License-Identifier: Apache-2.0
//! The Job of an attempt: each of its fields, what it is given by its session's kind, the user that it does not name, and the labels by which its attempt is found again.

use firstorder_runner::testing::{ClusterInMemory, sessions};
use firstorder_runner::{Making, Sessions};
use serde_json::{Value, json};
use wire::access::Kind;
use wire::flow::{PoolSessions, WorkOrder};
use wire::{Open, Sample};

use super::{JOBS, NAME, held, labels, made, pool, session, session_of};
use crate::made::attempt;

/// Returns the labels of the Job of `card`'s attempt, a build, and of its pod.
fn labels_of_the_job(card: u128) -> Value {
    let mut labels = labels(card);
    labels["firstorder-kind"] = json!("build");
    labels
}

/// Returns the pod of that Job, whole.
fn pod_of_the_job() -> Value {
    json!({
        "serviceAccountName": "the-build-account",
        "automountServiceAccountToken": false,
        "enableServiceLinks": false,
        "restartPolicy": "Never",
        "activeDeadlineSeconds": 3_600,
        "terminationGracePeriodSeconds": 180,
        "runtimeClassName": "apart",
        "nodeSelector": {"example.com/nodes": "sessions"},
        "tolerations": [
            {"key": "example.com/sessions", "operator": "Exists", "effect": "NoSchedule"},
            {"key": "example.com/kept", "value": "yes"},
        ],
        "securityContext": {
            "runAsNonRoot": true,
            "seccompProfile": {"type": "RuntimeDefault"},
        },
        "containers": [{
            "name": "session",
            "image": "registry.example/firstorder",
            "args": ["scripted-turn"],
            "workingDir": "/run/order",
            "env": [
                {"name": "FIRSTORDER_URL", "value": "https://cells.example"},
                {"name": "FIRSTORDER_ORDER_KEY", "value": "the public half of the engine's key"},
                {"name": "FIRSTORDER_ATTEMPT", "value": "00000000-0000-0000-0000-000000000001/1/1"},
                {"name": "FIRSTORDER_TOKEN_FILE", "value": "/work/token"},
            ],
            "resources": {"limits": {"cpu": "2", "memory": "8Gi", "ephemeral-storage": "20Gi"}},
            "securityContext": {
                "allowPrivilegeEscalation": false,
                "capabilities": {"drop": ["ALL"]},
                "readOnlyRootFilesystem": true,
            },
            "volumeMounts": [
                {"name": "order", "mountPath": "/run/order", "readOnly": true},
                {"name": "scratch", "mountPath": "/work"},
                {"name": "kind-0", "mountPath": "/run/secrets/model", "readOnly": true},
                {"name": "kind-1", "mountPath": "/run/secrets/packages", "readOnly": true},
            ],
        }],
        "volumes": [
            {"name": "order", "secret": {"secretName": NAME}},
            {"name": "scratch", "emptyDir": {"sizeLimit": "20Gi"}},
            {"name": "kind-0", "secret": {"secretName": "model"}},
            {"name": "kind-1", "secret": {"secretName": "packages"}},
        ],
    })
}

/// An attempt's Job runs its session once, with no right in the cluster, and is never started again; it is named for its attempt, says which that is and of which kind by its labels, is given what the chart gives its kind, and waits for the attempt's Secret.
///
/// Scenario: a runner of the pool `main` of `acme` makes the Job of card 1's attempt, a build that its order gives an hour, in a cluster that has nothing; and the chart gave a build no image of its own.
///
/// Expected behavior:
/// - the cluster was asked once, to make a Job in the pool's namespace, and the Job is this one, whole: it runs the program's own image, as a scripted turn, and cannot write its root;
/// - the runner is told that it was made.
#[tokio::test]
async fn an_attempts_job_runs_its_session_once() {
    let cluster = ClusterInMemory::default();
    let pod = pod_of_the_job();

    let made = cluster
        .asked_by(pool())
        .make_job(attempt(1), &session())
        .await;

    let asked = cluster.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!((&*asked[0].method, &*asked[0].path), ("POST", JOBS));
    assert_eq!(
        asked[0].body,
        json!({
            "apiVersion": "batch/v1",
            "kind": "Job",
            "metadata": {
                "name": NAME,
                "namespace": "sessions",
                "labels": labels_of_the_job(1),
                "annotations": {"example.com/evict": "false"},
            },
            "spec": {
                "backoffLimit": 0,
                "parallelism": 1,
                "completions": 1,
                "activeDeadlineSeconds": 3_600,
                "ttlSecondsAfterFinished": 3_600,
                "podFailurePolicy": {"rules": [{
                    "action": "FailJob",
                    "onPodConditions": [{"type": "DisruptionTarget", "status": "True"}],
                }]},
                "template": {
                    "metadata": {
                        "labels": labels_of_the_job(1),
                        "annotations": {"example.com/evict": "false"},
                    },
                    "spec": pod,
                },
            },
        })
    );
    assert!(matches!(made, Ok(Making::Made(_))), "{made:?}");
}

/// What a session is given is its own kind's, an order of a kind that this release does not know has no session, and no session may run for longer than a turn may.
///
/// Scenario: the Job of card 1's attempt is made for an order that investigates, where the chart was given nothing for every kind but what each must have, and for an investigation an image of its own and a root that it may write; for one of a kind that is not known here; and for one that gives five hours.
///
/// Expected behavior:
/// - the first runs as the account and the image of an investigation, with no word to start it, so that the image's own command runs, and may write its root; its label says its kind, and it has no Secret but its own, and no annotation, runtime class, node or taint of the chart's;
/// - the second has no session;
/// - the third ends after four hours, on the Job and on its pod.
#[tokio::test]
async fn a_session_is_given_what_its_kind_is() {
    let bare = Sessions {
        values: PoolSessions::samples().remove(1),
        ..sessions()
    };
    let mut order = WorkOrder::samples().remove(0);
    order.kind = Kind::Investigate.into();
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());

    let session = bare.session(&order).unwrap();
    asked_by.make_job(attempt(1), &session).await.unwrap();
    let five_hours = session_of(300);
    asked_by.make_job(attempt(2), &five_hours).await.unwrap();
    order.kind = Open::Unknown(json!("review"));
    let unknown = bare.session(&order);

    let [investigates, longest] = cluster
        .asked()
        .try_into()
        .map(|asked: [_; 2]| asked.map(|asked| asked.body))
        .unwrap();
    let pod = &investigates["spec"]["template"]["spec"];
    assert_eq!(pod["serviceAccountName"], "the-investigate-account");
    let container = &pod["containers"][0];
    assert_eq!(container["image"], "registry.example/sessions/investigate");
    assert_eq!(container.get("args"), None);
    assert_eq!(
        container["securityContext"]["readOnlyRootFilesystem"],
        false
    );
    let labels = &investigates["metadata"]["labels"];
    assert_eq!(labels["firstorder-kind"], "investigate");
    assert_eq!(pod["volumes"].as_array().unwrap().len(), 2, "{pod}");
    for left_out in ["runtimeClassName", "nodeSelector", "tolerations"] {
        assert_eq!(pod.get(left_out), None, "{left_out}");
    }
    for metadata in ["/metadata", "/spec/template/metadata"] {
        let metadata = investigates.pointer(metadata).unwrap();
        assert_eq!(metadata.get("annotations"), None);
    }
    assert!(unknown.is_none(), "{unknown:?}");
    for deadline in [
        "/spec/activeDeadlineSeconds",
        "/spec/template/spec/activeDeadlineSeconds",
    ] {
        assert_eq!(longest.pointer(deadline), Some(&json!(14_400)));
    }
}

/// A Job names no user and no group to run as, so that the image's own number holds, and asks its cluster to refuse one that is root's.
///
/// Scenario: a runner makes the Job of card 1's attempt.
///
/// Expected behavior:
/// - neither its pod nor its container names a user, a group, or a group of its files;
/// - its pod may not run as root.
#[tokio::test]
async fn a_job_names_no_user_and_no_group() {
    let cluster = ClusterInMemory::default();
    made(&cluster.asked_by(pool()), 1).await;

    let job = cluster.asked().remove(0).body;
    let pod = &job["spec"]["template"]["spec"];
    for of in [pod, &pod["containers"][0]] {
        let context = of["securityContext"].as_object().unwrap();
        for named in ["runAsUser", "runAsGroup", "fsGroup", "supplementalGroups"] {
            assert!(!context.contains_key(named), "{named}: {of}");
        }
    }
    assert_eq!(pod["securityContext"]["runAsNonRoot"], true);
}

/// An organisation whose id ends with a hyphen, as one may, has Jobs that a cluster takes, since no value of a label ends so; and its attempts are found by the same value.
///
/// Scenario: a runner of the pool `main` of `acme-` makes the Job of card 1's attempt, and lists its pool; and one of the pool `main` of `acme` lists its own.
///
/// Expected behavior:
/// - the Job's label and its pod's are `acme-_x`, a value that a cluster takes, and that no id has;
/// - the first runner's list asks for that label and has the attempt, and the second's has none.
#[tokio::test]
async fn an_id_that_ends_with_a_hyphen_has_a_label_that_a_cluster_takes() {
    let cluster = ClusterInMemory::default();
    let mut ends_so = pool();
    ends_so.pool.organisation = "acme-".parse().unwrap();
    let asked_by = cluster.asked_by(ends_so);

    made(&asked_by, 1).await;
    let own = held(&asked_by).await.unwrap();
    let of_another = held(&cluster.asked_by(pool())).await.unwrap();

    let asked = cluster.asked();
    for metadata in ["/metadata", "/spec/template/metadata"] {
        let metadata = asked[0].body.pointer(metadata).unwrap();
        assert_eq!(metadata["labels"]["firstorder-organisation"], "acme-_x");
    }
    let asks_for = "firstorder-organisation%3Dacme-_x%2C";
    assert!(asked[1].query.contains(asks_for), "{}", asked[1].query);
    assert_eq!(own.len(), 1);
    assert_eq!(of_another, []);
}
