// SPDX-License-Identifier: Apache-2.0
//! The launcher over a cluster, beside what the suite asks of every launcher: what an attempt's Secret holds, which claims it starts nothing from, what it does where a cluster refuses a making or never answers one, and which Job a removal takes.

use std::time::Duration;

use firstorder_runner::suite::{End, Fault, PoolUnderTest as _};
use firstorder_runner::testing::{ClusterInMemory, ClusterPlay, EngineKey};
use firstorder_runner::{Held, Launcher as _, Standing};
use serde_json::{Value, json};
use wire::flow::{HandedClaim, SignedOrder};

use super::suite::OverACluster;
use super::{JOBS, NAME, PODS, SECRETS, labels, running};
use crate::made::{attempt, claim, claim_with};

/// Returns the method and the last part of the path of each call that `cluster` was asked after the first `before`, in order.
fn asked(cluster: &ClusterInMemory, before: usize) -> Vec<(String, String)> {
    let asked = cluster.asked().into_iter().skip(before);
    asked
        .map(|asked| {
            let last = asked.path.rsplit('/').next().unwrap().to_owned();
            (asked.method, last)
        })
        .collect()
}

/// Returns what a pool holds that holds card 1's attempt alone, as one that runs.
fn the_first() -> Vec<Held> {
    vec![Held {
        attempt: attempt(1),
        standing: Standing::Runs,
    }]
}

/// What an attempt starts from stands in its Secret: the order in the very text that the engine signed, which key signed it and the signature, the attempt's token, and when the claim was handed out, where it says so.
///
/// Scenario: two claims are started. The order of card 1's is signed by a key of an engine in a text with spaces that no program of ours writes, and the claim does not say when it was handed out; card 2's does.
///
/// Expected behavior:
/// - the first Secret holds four files: that text byte for byte, the key's id, the signature, and the token;
/// - the second holds a fifth, the time, as the claim writes it.
#[test]
fn an_attempt_starts_from_the_text_that_was_signed() {
    let pool = OverACluster::default();
    let first = claim(1);
    let text = format!("  {}\n", json!(first.work_order));
    let signed = EngineKey::read(&"e".repeat(43)).unwrap().signs(&text);
    let SignedOrder {
        text,
        key,
        signature,
    } = signed.clone();
    let first = HandedClaim {
        signed_order: Some(signed),
        ..first
    };
    let second = HandedClaim {
        claimed: Some(serde_json::from_value(json!("2026-12-19T12:00:00Z")).unwrap()),
        ..claim(2)
    };

    pool.launcher.start(&first).unwrap();
    pool.launcher.start(&second).unwrap();

    let [files] = pool.cluster.begun(attempt(1)).try_into().unwrap();
    let token = first.attempt_token.as_str();
    let expected = [
        ("order", text.as_str()),
        ("order.key", &key),
        ("order.signature", &signature),
        ("token", token),
    ];
    assert_eq!(
        files,
        expected
            .map(|(name, text)| (name.to_owned(), text.as_bytes().to_vec()))
            .into()
    );
    let [files] = pool.cluster.begun(attempt(2)).try_into().unwrap();
    assert_eq!(files.len(), 5);
    assert_eq!(files["claimed"], b"2026-12-19T12:00:00Z");
}

/// A claim that holds no order that its engine signed, or another one than the order beside it, or one of a kind that is not known here, starts nothing.
///
/// Scenario: a launcher is handed card 1's claim with no signed order; with the signed order of card 2's; and with an order of the kind `review`.
///
/// Expected behavior:
/// - each start fails, and the cluster was asked nothing.
#[test]
fn a_claim_with_no_order_to_start_from_starts_nothing() {
    let pool = OverACluster::default();
    let unsigned = HandedClaim {
        signed_order: None,
        ..claim(1)
    };
    let of_another = HandedClaim {
        signed_order: claim(2).signed_order,
        ..claim(1)
    };
    let unknown = claim_with(1, |order| order["kind"] = json!("review"));

    for claim in [unsigned, of_another, unknown] {
        let start = pool.launcher.start(&claim);
        assert!(start.is_err(), "{claim:?}");
    }

    assert_eq!(pool.cluster.asked(), []);
}

/// A making whose answer never came is asked again under the one name, so that it makes no second Job and no second Secret, whatever the first came to.
///
/// Scenario: card 1's claim is started in a cluster of its own each time: where the call that makes its Job is lost, or its answer is, or comes in part, or the cluster acts on it only after the start returned; and then where that is so of the call that makes its Secret.
///
/// Expected behavior:
/// - each start succeeds, and the pool holds the attempt once;
/// - there is one Job, and one session began, before the late call is acted on and after it.
#[test]
fn a_making_whose_answer_never_came_makes_no_second_job() {
    for late in [
        ClusterPlay::LoseTheCall,
        ClusterPlay::LoseTheAnswer,
        ClusterPlay::BreakTheAnswer,
        ClusterPlay::ActLate,
    ] {
        for before in [Vec::new(), vec![ClusterPlay::Answer]] {
            let pool = OverACluster::default();
            let plays = [before, vec![late.clone()]].concat();
            pool.cluster.play(plays.clone());

            let start = pool.launcher.start(&claim(1));
            let begun = pool.started(attempt(1));
            pool.cluster.act_late();

            assert_eq!(start, Ok(()), "{plays:?}");
            assert_eq!(pool.launcher.held(), Ok(the_first()), "{plays:?}");
            let paths = pool.cluster.paths();
            let jobs = paths.iter().filter(|path| path.starts_with(JOBS));
            assert_eq!(jobs.collect::<Vec<_>>(), [&format!("{JOBS}/{NAME}")]);
            let times = [begun, pool.started(attempt(1))];
            assert_eq!(times, [1, 1], "{plays:?}");
        }
    }
}

/// Where nobody can tell what a start came to, it says that it started, and the pool's list tells: so an attempt that is not there is claimed again as the same one, and none that may be there is handed back.
///
/// Scenario: card 1's claim is started where no call is answered: three are lost, and the pool is listed, and then the claim is started again. And it is started in another cluster, where the two calls that make its Secret are acted on only after the start returned.
///
/// Expected behavior:
/// - the first start succeeds, after the making of the Job was asked twice and the Job was read once, and the pool holds nothing; the second starts the attempt, once;
/// - in the other, the start succeeds, the pool holds the attempt, and its session begins once, when the first of the two calls is acted on.
#[test]
fn a_start_that_nobody_can_tell_of_says_that_it_started() {
    let pool = OverACluster::default();
    pool.cluster.play(vec![ClusterPlay::LoseTheCall; 3]);

    let unheard = pool.launcher.start(&claim(1));
    let calls = asked(&pool.cluster, 0);
    let held = pool.launcher.held();
    let again = pool.launcher.start(&claim(1));

    assert_eq!(unheard, Ok(()));
    let job = |method: &str, last: &str| (method.to_owned(), last.to_owned());
    assert_eq!(
        calls,
        [job("POST", "jobs"), job("POST", "jobs"), job("GET", NAME)]
    );
    assert_eq!(held, Ok(Vec::new()));
    assert_eq!(again, Ok(()));
    assert_eq!(pool.started(attempt(1)), 1);

    let pool = OverACluster::default();
    let late = ClusterPlay::ActLate;
    pool.cluster
        .play(vec![ClusterPlay::Answer, late.clone(), late]);
    let unheard = pool.launcher.start(&claim(1));
    let held = pool.launcher.held();
    let before = pool.started(attempt(1));
    pool.cluster.act_late();

    assert_eq!(unheard, Ok(()));
    assert_eq!(held, Ok(the_first()));
    assert_eq!([before, pool.started(attempt(1))], [0, 1]);
}

/// Where a cluster refuses a making, the start fails and leaves nothing; but what it cannot take away again it does not call failed, since the pool holds it.
///
/// Scenario: card 1's claim is started, each time in a cluster of its own: where its Job is refused; where its Job is refused once the first call for it was lost; where its Secret is refused; where its Secret is refused once the first call for it was lost; and where a Secret of its name is there, which somebody else made. Then where its Secret is refused, and its Job does not go once it is asked to.
///
/// Expected behavior:
/// - each of the five starts fails, there is no Job, and nothing of the attempt runs; the Secret of somebody else's is there still;
/// - the last succeeds, and the pool holds the attempt, of which nothing began.
#[test]
fn a_making_that_is_refused_leaves_nothing() {
    let refuse = ClusterPlay::Refuse(403, "Forbidden");
    let (lose, answer) = (ClusterPlay::LoseTheCall, ClusterPlay::Answer);
    let taken = format!("{SECRETS}/{NAME}");
    for (plays, left) in [
        (vec![refuse.clone()], vec![]),
        (vec![lose.clone(), refuse.clone()], vec![]),
        (vec![answer.clone(), refuse.clone()], vec![]),
        (vec![answer, lose, refuse], vec![]),
        (vec![], vec![taken.clone()]),
    ] {
        let cluster = ClusterInMemory::controlled();
        for path in &left {
            cluster.put(path, json!({"metadata": {"name": NAME}, "data": {}}));
        }
        let pool = OverACluster::over(cluster);
        pool.cluster.play(plays.clone());

        let start = pool.launcher.start(&claim(1));

        assert!(start.is_err(), "{plays:?}");
        assert_eq!(pool.cluster.paths(), left, "{plays:?}");
        assert!(!pool.runs(attempt(1)), "{plays:?}");
    }

    let pool = OverACluster::default();
    pool.fail_at(vec![
        Fault::Starting(attempt(1)),
        Fault::Removing(attempt(1)),
    ]);
    let start = pool.launcher.start(&claim(1));

    assert_eq!(start, Ok(()));
    assert_eq!(pool.launcher.held(), Ok(the_first()));
    assert_eq!(pool.started(attempt(1)), 0);
}

/// A Job that somebody else made under an attempt's name is not taken for the attempt's, and is left as it is.
///
/// Scenario: a cluster has a Job with the name of card 1's attempt and no label of it, and card 1's claim is started.
///
/// Expected behavior:
/// - the start fails, no Secret is made, and the Job is there still.
#[test]
fn a_job_of_somebody_elses_is_not_an_attempts() {
    let pool = OverACluster::default();
    let strange = json!({"metadata": {"name": NAME, "uid": "another"}});
    pool.cluster.put(&format!("{JOBS}/{NAME}"), strange);

    let start = pool.launcher.start(&claim(1));

    assert!(start.is_err());
    let calls = asked(&pool.cluster, 0);
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(pool.cluster.paths().contains(&format!("{JOBS}/{NAME}")));
}

/// A removal takes the Job that the launcher saw, and no other that took its name since.
///
/// Scenario: card 1's attempt runs, and is removed; between the list and the removal its Job goes, and another takes its name. Then it is removed once more.
///
/// Expected behavior:
/// - the first removal fails, and the Job that took the name is not being removed;
/// - the second removes it, since the list names it now, and the pool holds nothing.
#[test]
fn a_removal_takes_no_other_job_of_the_name() {
    let pool = OverACluster::default();
    pool.launcher.start(&claim(1)).unwrap();
    let (answer, another) = (ClusterPlay::Answer, ClusterPlay::AnswerAnother);
    pool.cluster.play(vec![answer.clone(), answer, another]);

    let removal = pool.launcher.remove(attempt(1));
    let left = pool.cluster.object(&format!("{JOBS}/{NAME}"));
    let again = pool.launcher.remove(attempt(1));

    assert!(removal.is_err(), "another Job has the name");
    let ending = left.map(|job| job["metadata"]["deletionTimestamp"].clone());
    assert_eq!(ending, Some(Value::Null));
    assert_eq!(again, Ok(()));
    assert_eq!(pool.launcher.held(), Ok(Vec::new()));
}

/// A list that fails while a removal waits says nothing of the attempt, and is never read as one that has nothing of it: the next attempt of its card would start beside a session that is still ending.
///
/// Scenario: card 1's attempt is removed, each time in a cluster of its own: where the first two lists after its Job was asked to go are refused, and the next ones are not; and where each of them is refused.
///
/// Expected behavior:
/// - the first removal succeeds, once nothing of the attempt runs;
/// - the second fails, after the five seconds that a removal waits, and the attempt runs still.
#[test]
fn a_list_that_fails_while_a_removal_waits_is_not_taken_for_gone() {
    for (refused, succeeds) in [(2, true), (20, false)] {
        let pool = OverACluster::default();
        pool.launcher.start(&claim(1)).unwrap();
        let plays = [
            vec![ClusterPlay::Answer; 3],
            vec![ClusterPlay::Refuse(500, "InternalError"); refused],
        ];
        pool.cluster.play(plays.concat());

        let (removal, took) = pool.timed(|launcher| launcher.remove(attempt(1)));

        assert_eq!(pool.runs(attempt(1)), !succeeds, "{refused}: {removal:?}");
        assert_eq!(removal.is_ok(), succeeds, "{refused}");
        let waited = took >= Duration::from_secs(5);
        assert_eq!(waited, !succeeds, "{refused}: {took:?}");
    }
}

/// A claim whose Job is being removed is no failed start: a failed one is handed back as never started, and its session may be ending still.
///
/// Scenario: card 1's attempt runs, and is removed, and its pod does not go; then its claim is started again.
///
/// Expected behavior:
/// - the removal fails, since something of the attempt is there still;
/// - the start succeeds, makes nothing, and the pool holds the attempt, of which one session began.
#[test]
fn a_claim_whose_job_is_being_removed_is_no_failed_start() {
    let pool = OverACluster::default();
    pool.launcher.start(&claim(1)).unwrap();
    pool.fail_at(vec![Fault::Removing(attempt(1))]);
    let removal = pool.launcher.remove(attempt(1));
    let there = pool.cluster.paths();

    let start = pool.launcher.start(&claim(1));

    assert!(removal.is_err(), "its pod is there");
    assert_eq!(start, Ok(()));
    assert_eq!(pool.cluster.paths(), there);
    assert_eq!(pool.launcher.held(), Ok(the_first()));
    assert_eq!(pool.started(attempt(1)), 1);
}

/// A removal whose answer never came succeeds once the attempt is gone, and an attempt whose Job somebody removed is removed only once the pod that was left is over, since no runner can end that one.
///
/// Scenario: card 1's attempt is removed, and the answer to that is lost. Then the pod of card 1's attempt runs in a cluster of its own, with no Job; it is removed; the pod is over; and it is removed again.
///
/// Expected behavior:
/// - the first removal succeeds, and nothing of the attempt is there;
/// - the second fails, and the cluster was asked to remove nothing; the third succeeds.
#[test]
fn an_attempt_is_removed_once_nothing_of_it_runs() {
    let pool = OverACluster::default();
    pool.launcher.start(&claim(1)).unwrap();
    let (answer, lose) = (ClusterPlay::Answer, ClusterPlay::LoseTheAnswer);
    pool.cluster.play(vec![answer.clone(), answer, lose]);
    let unheard = pool.launcher.remove(attempt(1));

    assert_eq!(unheard, Ok(()));
    assert_eq!(pool.cluster.paths(), Vec::<String>::new());

    let pool = OverACluster::default();
    let pod = |status: Value| {
        let pod = json!({"metadata": {"name": "left", "labels": labels(1)}, "status": status});
        pool.cluster.put(&format!("{PODS}/left"), pod);
    };
    pod(running());
    let left = pool.launcher.remove(attempt(1));
    let calls = asked(&pool.cluster, 0);
    pod(json!({"phase": "Succeeded"}));
    let over = pool.launcher.remove(attempt(1));

    assert!(left.is_err(), "the pod runs still");
    let lists = [("GET", "jobs"), ("GET", "pods")];
    assert_eq!(
        calls,
        lists.map(|(method, last)| (method.into(), last.into()))
    );
    assert_eq!(over, Ok(()));
}

/// An attempt whose Job was removed and made again is not gone while a pod of the Job before still runs, though the Job that stands is removed: no claim of its card may start beside that pod.
///
/// Scenario: card 1's attempt runs. Somebody removes its Job, whose Secret goes with it, and leaves its pod; and its claim is started again, so that the attempt has a Job anew, whose own pod crashed. The attempt is removed; and, once the pod of the Job before is over, it is removed again.
///
/// Expected behavior:
/// - before the first removal the pool holds the attempt once, as one that runs;
/// - the first removal takes the Job that stands, and fails, and the pool holds the attempt still;
/// - the second succeeds, and the pool holds nothing.
#[test]
fn an_attempt_beside_a_pod_of_the_job_before_is_not_gone() {
    let pool = OverACluster::default();
    pool.launcher.start(&claim(1)).unwrap();
    for path in pool.cluster.paths() {
        pool.cluster.take(&path);
    }
    let left = |status: Value| {
        let owner = json!([{"apiVersion": "batch/v1", "kind": "Job", "name": NAME, "uid": "gone"}]);
        let metadata = json!({"name": "left", "labels": labels(1), "ownerReferences": owner});
        let pod = json!({"metadata": metadata, "status": status});
        pool.cluster.put(&format!("{PODS}/left"), pod);
    };
    left(running());
    pool.launcher.start(&claim(1)).unwrap();
    pool.end(attempt(1), End::Crashed);

    let before = pool.launcher.held();
    let removal = pool.launcher.remove(attempt(1));
    let after = pool.launcher.held();
    let stands = pool.cluster.object(&format!("{JOBS}/{NAME}"));
    left(json!({"phase": "Succeeded"}));
    let again = pool.launcher.remove(attempt(1));

    assert_eq!(before, Ok(the_first()));
    assert!(removal.is_err(), "a pod of the Job before runs");
    assert_eq!(after, Ok(the_first()));
    assert_eq!(stands, None);
    assert_eq!(again, Ok(()));
    assert_eq!(pool.launcher.held(), Ok(Vec::new()));
}
