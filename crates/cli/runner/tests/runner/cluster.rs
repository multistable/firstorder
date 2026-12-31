// SPDX-License-Identifier: Apache-2.0
//! What a runner asks of a cluster, over the cluster in memory: the Job and the Secret that it makes, what it is told of one Job and of every attempt, and how a Job is removed. `standing` holds how an attempt's standing is read from what the cluster shows, and `unheard` what a call comes to that the cluster refuses or does not answer whole.

mod standing;
mod unheard;

use std::num::NonZeroU32;

use firstorder_runner::testing::{ClusterInMemory, ClusterPlay};
use firstorder_runner::{
    Cluster, ClusterFailure, ClusterPool, Held, JobSeen, JobSession, JobUid, Making, Removal,
    SecretFiles, Standing,
};
use serde_json::{Value, json};
use wire::Time;
use wire::board::Seconds;

use crate::made::attempt;

/// The name of the Job and the Secret of card 1's attempt: `fo-`, and the first 32 characters of the sha256 of `acme/main/00000000-0000-0000-0000-000000000001/1/1`, worked out apart from the code.
const NAME: &str = "fo-3cad5b00d15bfc79f97c3a4283e0e9c4";

/// The path of the pool's Jobs.
const JOBS: &str = "/apis/batch/v1/namespaces/sessions/jobs";

/// The path of the pool's Secrets.
const SECRETS: &str = "/api/v1/namespaces/sessions/secrets";

/// The image that each session runs.
const IMAGE: &str = "registry.example/sessions/build@sha256:ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb";

/// Returns the pool `main` of `acme`, whose attempts run in the namespace `sessions`.
fn pool() -> ClusterPool {
    ClusterPool {
        namespace: "sessions".to_owned(),
        organisation: "acme".parse().unwrap(),
        pool: "main".parse().unwrap(),
    }
}

/// Returns a session of [`IMAGE`] that may run for four hours.
fn session() -> JobSession {
    JobSession {
        image: IMAGE.to_owned(),
        longest: Seconds::new(NonZeroU32::new(14_400).unwrap()),
    }
}

/// Returns two of an attempt's files: its order, and when it was claimed.
fn files() -> SecretFiles {
    let files = [("order", "the order"), ("claimed", "the claim")];
    SecretFiles::new(
        files
            .map(|(name, content)| (name.to_owned(), content.into()))
            .into(),
    )
}

/// Returns noon of 19 December 2026.
fn noon() -> Time {
    serde_json::from_value(json!("2026-12-19T12:00:00Z")).unwrap()
}

/// Makes the Job of `card`'s attempt in `cluster`, and returns its uid.
async fn made(cluster: &Cluster, card: u128) -> JobUid {
    match cluster.make_job(attempt(card), &session()).await {
        Ok(Making::Made(uid)) => uid,
        other => panic!("the Job was not made: {other:?}"),
    }
}

/// Returns the labels of card 1's attempt.
fn labels() -> Value {
    json!({
        "firstorder-organisation": "acme",
        "firstorder-pool": "main",
        "firstorder-card": "00000000-0000-0000-0000-000000000001",
        "firstorder-turn": "1",
        "firstorder-attempt": "1",
    })
}

/// An attempt's Job runs its session once, as nobody, with no right in the cluster, and is never started again; it is named for its attempt, says which that is by its labels, and waits for the attempt's Secret.
///
/// Scenario: a runner of the pool `main` of `acme` makes the Job of card 1's attempt, for a session of four hours at most, in a cluster that has nothing.
///
/// Expected behavior:
/// - the cluster was asked once, to make a Job in the pool's namespace, and the Job is this one, whole;
/// - the runner is told that it was made.
#[tokio::test]
async fn an_attempts_job_runs_its_session_once() {
    let cluster = ClusterInMemory::default();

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
            "metadata": {"name": NAME, "namespace": "sessions", "labels": labels()},
            "spec": {
                "backoffLimit": 0,
                "parallelism": 1,
                "completions": 1,
                "activeDeadlineSeconds": 14_400,
                "ttlSecondsAfterFinished": 3_600,
                "podFailurePolicy": {"rules": [{
                    "action": "FailJob",
                    "onPodConditions": [{"type": "DisruptionTarget", "status": "True"}],
                }]},
                "template": {
                    "metadata": {"labels": labels()},
                    "spec": {
                        "automountServiceAccountToken": false,
                        "enableServiceLinks": false,
                        "restartPolicy": "Never",
                        "activeDeadlineSeconds": 14_400,
                        "terminationGracePeriodSeconds": 180,
                        "securityContext": {
                            "runAsNonRoot": true,
                            "runAsUser": 65_532,
                            "runAsGroup": 65_532,
                            "seccompProfile": {"type": "RuntimeDefault"},
                        },
                        "containers": [{
                            "name": "session",
                            "image": IMAGE,
                            "securityContext": {
                                "allowPrivilegeEscalation": false,
                                "capabilities": {"drop": ["ALL"]},
                                "readOnlyRootFilesystem": true,
                            },
                            "volumeMounts": [{"name": "order", "mountPath": "/run/order", "readOnly": true}],
                        }],
                        "volumes": [{"name": "order", "secret": {"secretName": NAME}}],
                    },
                },
            },
        })
    );
    assert!(matches!(made, Ok(Making::Made(_))), "{made:?}");
}

/// An attempt's Secret has its Job's name, holds the files that its session reads, belongs to that Job and to no other that has the name, and cannot be changed; and no text that says what it is holds a file.
///
/// Scenario: a runner makes the Job of card 1's attempt, and then its Secret, of two files, for that Job.
///
/// Expected behavior:
/// - the cluster was asked to make a Secret in the pool's namespace, and the Secret is this one, whole, its owner the uid that the cluster gave the Job;
/// - the runner is told that it was made;
/// - the files, written for a person, are their names alone.
#[tokio::test]
async fn an_attempts_secret_holds_its_files_and_belongs_to_its_job() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let uid = made(&asked_by, 1).await;

    let secret = asked_by.make_secret(attempt(1), &uid, &files()).await;

    let asked = cluster.asked().pop().unwrap();
    assert_eq!((&*asked.method, &*asked.path), ("POST", SECRETS));
    assert_eq!(
        asked.body,
        json!({
            "apiVersion": "v1",
            "kind": "Secret",
            "metadata": {
                "name": NAME,
                "namespace": "sessions",
                "ownerReferences": [{
                    "apiVersion": "batch/v1",
                    "kind": "Job",
                    "name": NAME,
                    "uid": "uid-1",
                    "controller": false,
                    "blockOwnerDeletion": true,
                }],
            },
            "type": "Opaque",
            "immutable": true,
            "data": {"order": "dGhlIG9yZGVy", "claimed": "dGhlIGNsYWlt"},
        })
    );
    assert_eq!(secret, Ok(Making::Made(())));
    assert_eq!(format!("{:?}", files()), r#"{"claimed", "order"}"#);
}

/// Where something has an attempt's name already, nothing is made, and the runner is told so, and not that a call failed.
///
/// Scenario: the Job and the Secret of card 1's attempt are made, each by a call that reaches the cluster twice, so that the second answer is heard; then each is made again; then the Job is being removed, and is made once more.
///
/// Expected behavior:
/// - each of the five calls is told that the name is taken;
/// - the cluster has one Job and one Secret.
#[tokio::test]
async fn a_name_that_is_taken_is_told_and_nothing_is_made() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    cluster.play(vec![ClusterPlay::Repeat]);
    let first = asked_by.make_job(attempt(1), &session()).await;
    let uid = match asked_by.job(attempt(1)).await {
        Ok(JobSeen::There(uid)) => uid,
        other => panic!("the Job is not there: {other:?}"),
    };
    cluster.play(vec![ClusterPlay::Repeat]);
    let secret = asked_by.make_secret(attempt(1), &uid, &files()).await;

    let again = asked_by.make_job(attempt(1), &session()).await;
    let secret_again = asked_by.make_secret(attempt(1), &uid, &files()).await;
    asked_by.remove_job(attempt(1), &uid).await.unwrap();
    let leaving = asked_by.make_job(attempt(1), &session()).await;

    assert_eq!([first, again, leaving], [const { Ok(Making::Taken) }; 3]);
    assert_eq!([secret, secret_again], [const { Ok(Making::Taken) }; 2]);
    assert_eq!(
        cluster.paths(),
        [format!("{SECRETS}/{NAME}"), format!("{JOBS}/{NAME}")]
    );
}

/// What stands under the name of an attempt's Job is the attempt's own only where its labels say so: a name alone is anybody's to take.
///
/// Scenario: a cluster is asked for the Job of card 1's attempt: where there is none; once it was made; while it is being removed; and where somebody else made a Job of that name, with no label, with the labels of card 2's attempt, with one label that does not read, and with those of the same attempt of another pool.
///
/// Expected behavior:
/// - it is not there, then there, then leaving, the last two with the uid of the Job that was made;
/// - each of the four of somebody else's is strange.
#[tokio::test]
async fn a_job_is_an_attempts_own_only_by_its_labels() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let before = asked_by.job(attempt(1)).await;
    let uid = made(&asked_by, 1).await;
    let there = asked_by.job(attempt(1)).await;
    asked_by.remove_job(attempt(1), &uid).await.unwrap();
    let leaving = asked_by.job(attempt(1)).await;

    let but = |label: &str, value: &str| {
        let mut labels = labels();
        labels[label] = json!(value);
        labels
    };
    let mut strange = Vec::new();
    for labels in [
        json!({}),
        but("firstorder-card", "00000000-0000-0000-0000-000000000002"),
        but("firstorder-turn", "first"),
        but("firstorder-pool", "other"),
    ] {
        cluster.put(
            &format!("{JOBS}/{NAME}"),
            json!({"metadata": {"name": NAME, "uid": "another", "labels": labels}}),
        );
        strange.push(asked_by.job(attempt(1)).await);
    }

    assert_eq!(before, Ok(JobSeen::NotThere));
    assert_eq!(there, Ok(JobSeen::There(uid.clone())));
    assert_eq!(leaving, Ok(JobSeen::Leaving(uid)));
    assert_eq!(strange, [const { Ok(JobSeen::Strange) }; 4]);
}

/// A Job is removed by its uid, after its pod, so that it is there until nothing of it runs, and one of its name that is another Job is left.
///
/// Scenario: the Job of card 1's attempt is removed; the cluster lets it go once its pod is gone; it is removed again; and a Job of the same attempt is made anew, and removed by the uid of the first.
///
/// Expected behavior:
/// - the removal is underway, and the Job is there still, leaving, until the cluster lets it go, with its Secret;
/// - the second removal finds no Job;
/// - the third is refused, at 409, and the new Job is there.
#[tokio::test]
async fn a_job_is_removed_by_its_uid_and_after_its_pod() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let uid = made(&asked_by, 1).await;
    asked_by
        .make_secret(attempt(1), &uid, &files())
        .await
        .unwrap();

    let removal = asked_by.remove_job(attempt(1), &uid).await;
    let underway = asked_by.job(attempt(1)).await;
    cluster.let_go(attempt(1));
    let left = cluster.paths();
    let again = asked_by.remove_job(attempt(1), &uid).await;
    let anew = made(&asked_by, 1).await;
    let by_the_first = asked_by.remove_job(attempt(1), &uid).await;
    let there = asked_by.job(attempt(1)).await;

    assert_eq!(removal, Ok(Removal::Underway));
    assert_eq!(underway, Ok(JobSeen::Leaving(uid)));
    assert_eq!(left, Vec::<String>::new());
    assert_eq!(again, Ok(Removal::NotThere));
    assert!(
        matches!(by_the_first, Err(ClusterFailure::Refused { code: 409, .. })),
        "{by_the_first:?}"
    );
    assert_eq!(there, Ok(JobSeen::There(anew)));
}

/// The list of a pool's attempts is each that has a Job, with how it stands by its own pod, one that is being removed among them; and nothing of another pool or of nobody's is in it.
///
/// Scenario: a cluster is asked for the attempts where there are none; then card 1's runs, card 2's crashed and card 3's is being removed, while its pod runs; and beside them there are a Job of the same namespace whose name is of another form, with the pool's labels, and one of another pool.
///
/// Expected behavior:
/// - the first list is empty, and asked for no pods;
/// - it asked for the Jobs of the pool by its two labels, and for 500 at the most;
/// - the second holds the three attempts, and no other.
#[tokio::test]
async fn the_list_is_every_attempt_that_has_a_job() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let none = asked_by.held(noon()).await;
    let asked = cluster.asked();
    let running = json!({"phase": "Running", "containerStatuses": [
        {"name": "session", "state": {"running": {"startedAt": "2026-12-19T11:00:00Z"}}},
    ]});
    let crashed = json!({"phase": "Failed", "containerStatuses": [
        {"name": "session", "state": {"terminated": {"exitCode": 1, "startedAt": "2026-12-19T11:00:00Z"}}},
    ]});
    for (card, pod) in [(1, &running), (2, &crashed), (3, &running)] {
        let uid = made(&asked_by, card).await;
        cluster.show(attempt(card), json!({}), vec![pod.clone()]);
        if card == 3 {
            asked_by.remove_job(attempt(3), &uid).await.unwrap();
        }
    }
    let of_the_pool = json!({"firstorder-organisation": "acme", "firstorder-pool": "main"});
    let of_another = json!({"firstorder-organisation": "acme", "firstorder-pool": "other"});
    for (name, labels) in [
        ("nightly", of_the_pool),
        ("fo-00000000000000000000000000000000", of_another),
    ] {
        let job = json!({"metadata": {"name": name, "labels": labels}});
        cluster.put(&format!("{JOBS}/{name}"), job);
    }

    let mut held = asked_by.held(noon()).await.unwrap();

    held.sort_by_key(|held| held.attempt.card);
    assert_eq!(none, Ok(Vec::new()));
    assert_eq!(asked.len(), 1);
    assert_eq!((&*asked[0].method, &*asked[0].path), ("GET", JOBS));
    let mut query: Vec<_> = asked[0]
        .query
        .split('&')
        .filter(|part| !part.is_empty())
        .collect();
    query.sort_unstable();
    assert_eq!(
        query,
        [
            "labelSelector=firstorder-organisation%3Dacme%2Cfirstorder-pool%3Dmain",
            "limit=500",
        ]
    );
    let crashed = Standing::Lost(wire::flow::ReturnedLoss::Crashed);
    assert_eq!(
        held,
        [(1, Standing::Runs), (2, crashed), (3, Standing::Runs),].map(|(card, standing)| Held {
            attempt: attempt(card),
            standing,
        })
    );
}

/// A list that is not whole is a failure, and never the part that came: an attempt that is left out would be taken for gone.
///
/// Scenario: a pool has one attempt; its cluster holds 499 other Jobs that have the pool's labels, and then 500; and then none, and 500 pods, and then 501.
///
/// Expected behavior:
/// - at 500 Jobs, and at 500 pods, the attempt is listed;
/// - at 501 of either, the list is not whole.
#[tokio::test]
async fn a_list_that_is_not_whole_is_a_failure() {
    let labelled = |name: String| {
        json!({"metadata": {
            "name": name,
            "labels": {"firstorder-organisation": "acme", "firstorder-pool": "main"},
        }})
    };
    let mut lists = Vec::new();
    for (path, others) in [
        (JOBS, 499),
        (JOBS, 500),
        ("/api/v1/namespaces/sessions/pods", 500),
        ("/api/v1/namespaces/sessions/pods", 501),
    ] {
        let cluster = ClusterInMemory::default();
        let asked_by = cluster.asked_by(pool());
        made(&asked_by, 1).await;
        for which in 0..others {
            cluster.put(
                &format!("{path}/other-{which}"),
                labelled(format!("other-{which}")),
            );
        }
        lists.push(asked_by.held(noon()).await);
    }

    let whole = Ok(vec![Held {
        attempt: attempt(1),
        standing: Standing::Runs,
    }]);
    let part = Err(ClusterFailure::NotWhole);
    assert_eq!(lists, [whole.clone(), part.clone(), whole, part]);
}

/// A Job that has the name of an attempt's, and labels that do not say that attempt, fails the list whole, since it is not known what runs under that name.
///
/// Scenario: a pool has card 2's attempt, and beside it a Job that somebody else made, with the pool's labels and the name of card 1's attempt.
///
/// Expected behavior:
/// - the list fails, with the name of that Job.
#[tokio::test]
async fn a_strange_job_under_an_attempts_name_fails_the_list() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    made(&asked_by, 2).await;
    cluster.put(
        &format!("{JOBS}/{NAME}"),
        json!({"metadata": {
            "name": NAME,
            "labels": {"firstorder-organisation": "acme", "firstorder-pool": "main"},
        }}),
    );

    let held = asked_by.held(noon()).await;

    assert_eq!(held, Err(ClusterFailure::Strange(NAME.to_owned())));
}
