// SPDX-License-Identifier: Apache-2.0
//! What a runner asks of a cluster, over the cluster in memory: the Job and the Secret that it makes, what it is told of one Job and of every attempt, and how a Job is removed. `job` holds the Job whole, `listed` what the list tells beside its attempts, `standing` how an attempt's standing is read from what the cluster shows, `unheard` what a call comes to that the cluster refuses or does not answer whole, `launcher` the launcher that makes these calls, `suite` that launcher to the suite of every launcher, `dying` what is left where its runner dies, `waits` how long it waits and what it tells a person, and `admitted` the Job that it makes to the chart's rule.

mod admitted;
mod dying;
mod job;
mod launcher;
mod listed;
mod standing;
mod suite;
mod unheard;
mod waits;

use std::sync::LazyLock;

use firstorder_runner::testing::{ClusterInMemory, ClusterPlay, sessions};
use firstorder_runner::{
    Cluster, ClusterFailure, ClusterPool, Held, JobSeen, JobSession, JobUid, Making, PoolName,
    Removal, SecretFiles, Sessions, Standing,
};
use serde_json::{Value, json};
use wire::Sample;
use wire::flow::WorkOrder;

use crate::made::attempt;

/// The name of the Job and the Secret of card 1's attempt: `fo-`, and the first 32 characters of the sha256 of `acme/main/00000000-0000-0000-0000-000000000001/1/1`, worked out apart from the code.
const NAME: &str = "fo-3cad5b00d15bfc79f97c3a4283e0e9c4";

/// The path of the pool's Jobs.
const JOBS: &str = "/apis/batch/v1/namespaces/sessions/jobs";

/// The path of the pool's pods.
const PODS: &str = "/api/v1/namespaces/sessions/pods";

/// The path of the pool's Secrets.
const SECRETS: &str = "/api/v1/namespaces/sessions/secrets";

/// What the pool's sessions are given.
static SESSIONS: LazyLock<Sessions> = LazyLock::new(sessions);

/// Returns the pool `main` of `acme`, whose attempts run in the namespace `sessions`.
fn pool() -> ClusterPool {
    ClusterPool {
        namespace: "sessions".to_owned(),
        pool: PoolName {
            organisation: "acme".parse().unwrap(),
            id: "main".parse().unwrap(),
        },
    }
}

/// Returns the session of an order that builds, and that gives it `minutes`.
fn session_of(minutes: u32) -> JobSession<'static> {
    let mut order = WorkOrder::samples().remove(0);
    order.limits.minutes = minutes.try_into().unwrap();
    SESSIONS.session(&order).unwrap()
}

/// Returns the session of an order that builds, and that gives it an hour.
fn session() -> JobSession<'static> {
    session_of(60)
}

/// Returns every attempt that `cluster` has, in the order of their cards, each with how it stands.
async fn held(cluster: &Cluster) -> Result<Vec<Held>, ClusterFailure> {
    let mut held: Vec<_> = cluster.held().await?.attempts;
    held.sort_by_key(|seen| seen.held.attempt.card);
    Ok(held.into_iter().map(|seen| seen.held).collect())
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

/// Makes the Job of `card`'s attempt in `cluster`, and returns its uid.
async fn made(cluster: &Cluster, card: u128) -> JobUid {
    match cluster.make_job(attempt(card), &session()).await {
        Ok(Making::Made(uid)) => uid,
        other => panic!("the Job was not made: {other:?}"),
    }
}

/// Returns the labels of `card`'s attempt.
fn labels(card: u128) -> Value {
    json!({
        "firstorder-organisation": "acme",
        "firstorder-pool": "main",
        "firstorder-card": format!("00000000-0000-0000-0000-{card:012}"),
        "firstorder-turn": "1",
        "firstorder-attempt": "1",
    })
}

/// Returns the status of a pod whose session runs.
fn running() -> Value {
    json!({"phase": "Running", "containerStatuses": [
        {"name": "session", "state": {"running": {"startedAt": "2026-12-19T11:00:00Z"}}},
    ]})
}

/// Returns the status of a pod whose session ended with 1.
fn crashed() -> Value {
    json!({"phase": "Failed", "containerStatuses": [
        {"name": "session", "state": {"terminated": {"exitCode": 1, "startedAt": "2026-12-19T11:00:00Z"}}},
    ]})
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
        let mut labels = labels(1);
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

/// The list of a pool's attempts has each that has a Job, with how it stands by its own pod, one that is being removed among them; and nothing of another pool or of nobody's is in it.
///
/// Scenario: a cluster is asked for the attempts where there are none; then card 1's runs, card 2's crashed and card 3's is being removed, while its pod runs; and beside them there are a Job of the same namespace whose name is of another form, with the pool's labels, and one of another pool.
///
/// Expected behavior:
/// - the first list is empty;
/// - it asked for the pool's Jobs, and then for its pods, since one may be there with no Job: each by the pool's two labels, and for 500 at the most;
/// - the second holds the three attempts, and no other.
#[tokio::test]
async fn the_list_is_every_attempt_that_has_a_job() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let none = held(&asked_by).await;
    let asked = cluster.asked();
    for (card, pod) in [(1, running()), (2, crashed()), (3, running())] {
        let uid = made(&asked_by, card).await;
        cluster.show(attempt(card), json!({}), vec![pod]);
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

    let held = held(&asked_by).await.unwrap();

    assert_eq!(none, Ok(Vec::new()));
    let calls: Vec<_> = asked
        .iter()
        .map(|asked| (&*asked.method, &*asked.path))
        .collect();
    assert_eq!(calls, [("GET", JOBS), ("GET", PODS)]);
    for asked in &asked {
        let mut query: Vec<_> = asked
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
            ],
            "{}",
            asked.path
        );
    }
    let crashed = Standing::Lost(wire::flow::ReturnedLoss::Crashed);
    assert_eq!(
        held,
        [(1, Standing::Runs), (2, crashed), (3, Standing::Runs),].map(|(card, standing)| Held {
            attempt: attempt(card),
            standing,
        })
    );
}

/// An attempt whose Job is gone runs still where a pod of its is not over, as where a person removed the Job and left the pod; and the list has it, named by the pod's labels, since an attempt that is left out would be taken for gone.
///
/// Scenario: a cluster has no Job, and the pod of card 1's attempt, which runs, and whose Job is gone; and then beside it the pod of card 2's, which crashed; that of card 3's, which waits, and of which no Job is said to be the owner any more; card 4's Job, made anew, whose own pod crashed, and the pod of its Job before, which runs; and a pod that runs and has the pool's two labels and no attempt's.
///
/// Expected behavior:
/// - card 1's attempt runs, by the first list, though its Job is not there, and there is none to remove;
/// - by the second, those of cards 1, 3 and 4 run, each named once, and there is no other.
#[tokio::test]
async fn a_pod_that_outlives_its_job_is_an_attempt_that_runs() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let left = |name: &str, labels: Value, owner: Option<&str>, status: Value| {
        let owners = owner
            .map(|uid| json!([{"apiVersion": "batch/v1", "kind": "Job", "name": "", "uid": uid}]));
        let pod = json!({
            "metadata": {"name": name, "labels": labels, "ownerReferences": owners},
            "status": status,
        });
        cluster.put(&format!("{PODS}/{name}"), pod);
    };
    left("left-1", labels(1), Some("gone"), running());
    let alone = held(&asked_by).await;
    let job = asked_by.job(attempt(1)).await;

    let uid = made(&asked_by, 4).await;
    let removal = asked_by.remove_job(attempt(1), &uid).await;
    cluster.show(attempt(4), json!({}), vec![crashed()]);
    left("left-2", labels(2), Some("gone"), crashed());
    left("left-3", labels(3), None, json!({"phase": "Pending"}));
    left("left-4", labels(4), Some("gone"), running());
    let of_the_pool = json!({"firstorder-organisation": "acme", "firstorder-pool": "main"});
    left("another", of_the_pool, None, running());
    let beside = held(&asked_by).await.unwrap();

    let runs = |card| Held {
        attempt: attempt(card),
        standing: Standing::Runs,
    };
    assert_eq!(alone, Ok(vec![runs(1)]));
    assert_eq!(job, Ok(JobSeen::NotThere));
    assert_eq!(removal, Ok(Removal::NotThere));
    assert_eq!(beside, [1, 3, 4].map(runs));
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
    for (path, others) in [(JOBS, 499), (JOBS, 500), (PODS, 500), (PODS, 501)] {
        let cluster = ClusterInMemory::default();
        let asked_by = cluster.asked_by(pool());
        made(&asked_by, 1).await;
        for which in 0..others {
            cluster.put(
                &format!("{path}/other-{which}"),
                labelled(format!("other-{which}")),
            );
        }
        lists.push(held(&asked_by).await);
    }

    let whole = Ok(vec![Held {
        attempt: attempt(1),
        standing: Standing::Runs,
    }]);
    let part = Err(ClusterFailure::NotWhole);
    assert_eq!(lists, [whole.clone(), part.clone(), whole, part]);
}
