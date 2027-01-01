// SPDX-License-Identifier: Apache-2.0
//! What each call of a cluster comes to where the cluster refuses it, where what answers is not believed to be the cluster, and where no whole answer comes: the first two are known to have done nothing, and of the third nothing is known. And what a start, a removal and a whole runner make of each.

use std::time::Duration;

use client::{Stop, Unbelieved};
use firstorder_runner::suite::PoolUnderTest as _;
use firstorder_runner::testing::{Call, ClusterInMemory, ClusterPlay, ProgramOfAPool};
use firstorder_runner::{ClusterFailure, Finished, Held, Launcher as _, Removed, Standing, Word};
use serde_json::json;
use tokio::time::Instant;
use tracing::Level;
use wire::Code;

use super::suite::OverACluster;
use super::{files, made, pool, session};
use crate::logged::{Kept, written};
use crate::made::{attempt, claim, last_time, runner};

/// Every call of a cluster, by the word that a failure of these tests names it with.
const CALLS: [&str; 5] = [
    "make a Job",
    "make a Secret",
    "read a Job",
    "list the attempts",
    "remove a Job",
];

/// Makes each of [`CALLS`] of a cluster of its own, which has card 1's Job, and in which that call meets `play`. Returns what each failed with, and how long it took by the clock of its test.
async fn failures(play: &ClusterPlay) -> Vec<(&'static str, ClusterFailure, Duration)> {
    let mut failures = Vec::new();
    for call in CALLS {
        let cluster = ClusterInMemory::default();
        let asked_by = cluster.asked_by(pool());
        let uid = made(&asked_by, 1).await;
        cluster.play(vec![play.clone()]);
        let asked = cluster.asked().len();
        let began = Instant::now();
        let failure = match call {
            "make a Job" => asked_by.make_job(attempt(2), &session()).await.map(drop),
            "make a Secret" => asked_by
                .make_secret(attempt(1), &uid, &files())
                .await
                .map(drop),
            "read a Job" => asked_by.job(attempt(1)).await.map(drop),
            "list the attempts" => asked_by.held().await.map(drop),
            _ => asked_by.remove_job(attempt(1), &uid).await.map(drop),
        };
        let took = began.elapsed();
        assert_eq!(cluster.asked().len(), asked + 1, "{call}: asked once");
        failures.push((call, failure.expect_err(call), took));
    }
    failures
}

/// A call that no answer comes to is given up after ten seconds, whether the cluster heard it or not and though its answer began, and is one that may have taken effect.
///
/// Scenario: each call of a cluster is lost on its way; then its answer is lost; and then half of its answer comes, and nothing more.
///
/// Expected behavior:
/// - each time, each call fails as away, with that no whole answer came within 10 seconds, after 10 seconds of the test's clock;
/// - it was made once.
#[tokio::test(start_paused = true)]
async fn a_call_with_no_answer_is_given_up_after_ten_seconds() {
    for play in [
        ClusterPlay::LoseTheCall,
        ClusterPlay::LoseTheAnswer,
        ClusterPlay::StopTheAnswer,
    ] {
        for (call, failure, took) in failures(&play).await {
            let late = "no whole answer came within 10 seconds".to_owned();
            assert_eq!(failure, ClusterFailure::Away(late), "{call}: {play:?}");
            assert_eq!(took.as_secs(), 10, "{call}: {play:?}");
        }
    }
}

/// An answer of which a part is missing is never read as whole, and its call is one that may have taken effect.
///
/// Scenario: the connection breaks after half of the answer to each call of a cluster; and then half of the answer comes as if it were all of it.
///
/// Expected behavior:
/// - each time, each call fails as away, the one that makes a Secret among them, whose answer is read for nothing else;
/// - it was made once.
#[tokio::test]
async fn an_answer_that_is_cut_off_is_not_read_as_whole() {
    for play in [ClusterPlay::BreakTheAnswer, ClusterPlay::CutTheAnswer] {
        for (call, failure, _) in failures(&play).await {
            assert!(
                matches!(failure, ClusterFailure::Away(_)),
                "{call}: {play:?}: {failure:?}"
            );
        }
    }
}

/// A cluster that cannot answer now, and a page of what stands before it, are no refusals: the call may have taken effect.
///
/// Scenario: each call of a cluster is answered at 404, 408, 429, 500, 502, 503 and 504, with a page of a gateway's; and then at 404 with an object that says its status alone, and at 502 with one that says nothing.
///
/// Expected behavior:
/// - each time, each call fails as away, with the status, where the answer has one that is read, and with that no cluster answered, where it has none: the calls that read and remove a Job too, which a cluster's own 404 tells that there is none;
/// - it was made once.
#[tokio::test]
async fn a_cluster_that_cannot_answer_now_refuses_nothing() {
    let page = "<html>A gateway</html>";
    let pages = [404, 408, 429, 500, 502, 503, 504].map(|status| (status, page));
    for (status, page) in pages.into_iter().chain([(404, r#"{"code": 404}"#)]) {
        for (call, failure, _) in failures(&ClusterPlay::Page(status, page)).await {
            let why = format!("it answered {status}");
            assert_eq!(failure, ClusterFailure::Away(why), "{call}");
        }
    }
    for (call, failure, _) in failures(&ClusterPlay::Page(502, "{}")).await {
        let why = "what answered is no cluster".to_owned();
        assert_eq!(failure, ClusterFailure::Away(why), "{call}");
    }
}

/// A yes that names nothing is no cluster's: what was asked may have been done or not, and nobody else is said to have made what it does not name.
///
/// Scenario: the calls that make a Job and a Secret, that read a Job and that list the attempts are each answered at 200 with an object that says nothing.
///
/// Expected behavior:
/// - each fails as away: the first two with that the answer has no uid, the third with that it has no name, and the last too, since a list that says nothing is no empty pool.
#[tokio::test]
async fn a_yes_that_names_nothing_is_no_clusters() {
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let uid = made(&asked_by, 1).await;
    cluster.play(vec![ClusterPlay::Page(200, "{}"); 4]);

    let job = asked_by.make_job(attempt(2), &session()).await.map(drop);
    let secret = asked_by.make_secret(attempt(1), &uid, &files()).await;
    let seen = asked_by.job(attempt(1)).await.map(drop);
    let held = asked_by.held().await;

    let lacks = |what| Err(ClusterFailure::Away(format!("its answer has no {what}")));
    assert_eq!(
        [job, secret.map(drop), seen],
        [lacks("uid"), lacks("uid"), lacks("name")]
    );
    assert!(matches!(held, Err(ClusterFailure::Away(_))), "{held:?}");
}

/// No log line at `warn` or above holds what a Secret holds, though the library writes there the whole of an answer that does not read as what was asked for, and the answer to a Secret is that Secret.
///
/// Scenario: the log lines at `warn` and above are read, while the answer to a Job comes in part, and then the answer to its Secret does, after the two files that it holds.
///
/// Expected behavior:
/// - the part of the first is in a line, so the library's own lines are read;
/// - neither file of the second is in any.
#[tokio::test]
async fn no_log_line_holds_what_a_secret_holds() {
    let kept = Kept::default();
    let writer = kept.clone();
    let logger = tracing_subscriber::fmt()
        .with_max_level(Level::WARN)
        .with_writer(move || writer.clone())
        .finish();
    let cluster = ClusterInMemory::default();
    let asked_by = cluster.asked_by(pool());
    let uid = made(&asked_by, 1).await;
    cluster.play(vec![
        ClusterPlay::Page(201, "a part of a Job"),
        ClusterPlay::Page(
            201,
            r#"{"kind": "Secret", "data": {"order": "dGhlIG9yZGVy", "claimed": "dGhlIGNsYWlt"}, "meta"#,
        ),
    ]);

    let reading = tracing::subscriber::set_default(logger);
    let job = asked_by.make_job(attempt(2), &session()).await;
    let secret = asked_by.make_secret(attempt(1), &uid, &files()).await;
    drop(reading);

    assert!(matches!(job, Err(ClusterFailure::Away(_))), "{job:?}");
    assert!(matches!(secret, Err(ClusterFailure::Away(_))), "{secret:?}");
    let written = kept.text();
    assert!(written.contains("a part of a Job"), "{written}");
    for file in ["dGhlIG9yZGVy", "dGhlIGNsYWlt"] {
        assert!(!written.contains(file), "{written}");
    }
}

/// A refusal is told with its status, the cluster's one word for it and its sentence, but for the call that makes a Secret, since that sentence may repeat what the Secret holds. A name that is taken is told from every other conflict.
///
/// Scenario: a cluster refuses each call at 403, as one that the runner's role does not let it make; and then at 409, as a call that met another one at the same quota.
///
/// Expected behavior:
/// - each time, each call fails as refused, with the status and the word;
/// - each holds the cluster's sentence but the one that makes a Secret;
/// - it was made once.
#[tokio::test]
async fn a_refusal_is_told_with_its_reason() {
    for (code, reason) in [(403, "Forbidden"), (409, "Conflict")] {
        for (call, failure, _) in failures(&ClusterPlay::Refuse(code, reason)).await {
            let sentence = (call != "make a Secret").then(|| "The test says so.".to_owned());
            let refused = ClusterFailure::Refused {
                code,
                reason: reason.to_owned(),
                sentence,
            };
            assert_eq!(failure, refused, "{call}");
        }
    }
}

/// A call for which no connection was made to a cluster that is believed is told as one that was sent to nobody, and not as one that may have taken effect.
///
/// Scenario: what answers each call of a cluster shows a certificate that no authority vouches for.
///
/// Expected behavior:
/// - each call fails as unbelieved, for want of an authority;
/// - it was made once.
#[tokio::test]
async fn a_cluster_that_is_not_believed_is_told_from_one_that_is_away() {
    for (call, failure, _) in failures(&ClusterPlay::Disbelieve).await {
        let unbelieved = ClusterFailure::Unbelieved(Unbelieved::Authority);
        assert_eq!(failure, unbelieved, "{call}");
    }
}

/// A start that nothing was sent for fails, and is asked for no second time, since nothing of it can be there.
///
/// Scenario: card 1's claim is started, and what answers the call for its Job is not believed to be the cluster, which would take every call after that one.
///
/// Expected behavior:
/// - the start fails, and the cluster was asked once;
/// - it has nothing of the attempt.
#[test]
fn a_start_in_a_cluster_that_is_not_believed_fails_and_is_asked_for_once() {
    let pool = OverACluster::default();
    pool.cluster.play(vec![ClusterPlay::Disbelieve]);

    let start = pool.launcher.start(&claim(1));

    assert!(start.is_err(), "nothing was started");
    assert_eq!(pool.cluster.asked().len(), 1);
    assert_eq!(pool.cluster.paths(), Vec::<String>::new());
}

/// A cluster that is not believed ends a runner at its list, before it calls `claim`, since it could start nothing, and each of its calls would have its pool look alive; and a person is told what to look at.
///
/// Scenario: a runner registers and goes round, where card 1's attempt is offered, and what answers its first call of the cluster is not believed to be it. Its caller has it retire after that round.
///
/// Expected behavior:
/// - the runner ended by itself with a refusal, `usage`, which says why the cluster is not believed and that nothing was sent, with the fix to see its address, its authority, whether its certificate has ended and the machine's clock;
/// - the program was called to register it, and for nothing more;
/// - after the line of a runner that checks no order, one line was written, at `warn`: the list failed, `unbelieved`.
#[test]
fn a_cluster_that_is_not_believed_ends_a_runner_before_its_claim() {
    let pool = OverACluster::default();
    pool.cluster.play(vec![ClusterPlay::Disbelieve]);
    let program = ProgramOfAPool::new(runner().id);
    program.offer(claim(1));
    let mut words = [Word::GoOn, Word::Retire].into_iter();
    let mut ended = None;

    let lines = written(|| {
        let rest = |_| words.next().unwrap();
        ended = Some(runner().run(&program, &pool.launcher, last_time, rest));
    });

    let stop = Stop::new(
        Code::Usage,
        "What answered is not believed to be the cluster, and nothing was sent to it: no authority that the cluster gives its pods vouches for its certificate.",
        "See that `KUBERNETES_SERVICE_HOST` and `KUBERNETES_SERVICE_PORT` in the runner's pod are the address of the cluster's own API, with nothing before it that shows a certificate of its own; that `/var/run/secrets/kubernetes.io/serviceaccount/ca.crt` there holds the authority that signed that API's certificate; that this certificate has not ended, and have it renewed if it has; and that the clock of the pod's machine is right. Then start the runner again.",
    );
    assert_eq!(ended, Some(Finished::Refused(Box::new(stop))));
    let calls = program.calls();
    assert!(matches!(calls[..], [Call::Register(_)]), "{calls:?}");
    let list = json!({
        "level": "WARN", "event": "launcher.call", "outcome": "failed",
        "call": "list", "code": "unbelieved", "message": "A call of the cluster failed.",
    });
    assert_eq!(lines[1..], [list]);
}

/// A list that failed otherwise ends no runner: where the cluster is away, or refused the call, the next list may go well, and the pool's claims are started then.
///
/// Scenario: card 1's attempt is offered to a runner whose first list is answered 503, as by a cluster that is busy; and to another, whose first is answered 403, as where its role is not there yet. Every call after it is answered. Its caller has each retire after two rounds.
///
/// Expected behavior:
/// - each went on until its caller had it retire;
/// - each started card 1's attempt, once.
#[test]
fn a_cluster_that_is_away_or_refuses_a_list_ends_no_runner() {
    for (status, reason) in [(503, "ServiceUnavailable"), (403, "Forbidden")] {
        let pool = OverACluster::default();
        pool.cluster.play(vec![ClusterPlay::Refuse(status, reason)]);
        let program = ProgramOfAPool::new(runner().id);
        program.offer(claim(1));
        let mut words = [Word::GoOn, Word::GoOn, Word::Retire].into_iter();
        let rest = |_| words.next().unwrap();

        let ended = runner().run(&program, &pool.launcher, last_time, rest);

        assert_eq!(ended, Finished::Retired, "{status}");
        assert_eq!(pool.started(attempt(1)), 1, "{status}");
    }
}

/// A making that is refused once an earlier one was heard and its answer lost is no failed start: the Job is there, so it is read before anything is said, and the attempt is never handed back while it may begin.
///
/// Scenario: card 1's claim is started, where the cluster makes its Job and the answer is lost, and the same making, asked again, is refused, as where a role was taken away between the two.
///
/// Expected behavior:
/// - the start succeeds;
/// - the pool holds the attempt, which runs, and one session of it began.
#[test]
fn a_making_refused_after_a_lost_answer_is_no_failed_start() {
    let pool = OverACluster::default();
    pool.cluster.play(vec![
        ClusterPlay::LoseTheAnswer,
        ClusterPlay::Refuse(403, "Forbidden"),
    ]);

    let start = pool.launcher.start(&claim(1));

    assert_eq!(start, Ok(()));
    let first = Held {
        attempt: attempt(1),
        standing: Standing::Runs,
    };
    assert_eq!(pool.launcher.held(), Ok(vec![first]));
    assert_eq!(pool.started(attempt(1)), 1);
}

/// Of removals that are asked for together, each that the cluster refused failed alone, one whose answer never came is waited for, and none is gone where what the pool holds could not be read.
///
/// Scenario: a pool holds the attempts of cards 1 to 3, which are removed together: where the list fails; and then where the removal of card 1's Job is refused, and the answer to card 2's is lost.
///
/// Expected behavior:
/// - the first time, none is gone, each of the three failed, and the cluster was asked for one list and no removal;
/// - the second time, card 1's failed, since the cluster refused it, and the other two are gone; and the pool holds card 1's alone.
#[test]
fn a_removal_that_is_refused_holds_back_no_other_that_was_asked_for_with_it() {
    let pool = OverACluster::default();
    let three = [1, 2, 3].map(attempt);
    for card in 1..=3 {
        pool.launcher.start(&claim(card)).unwrap();
    }
    let failed = |removed: &Removed| -> Vec<_> {
        let failed = removed.unremoved.iter();
        failed.map(|one| one.attempt).collect()
    };
    let before = pool.cluster.asked().len();

    pool.cluster
        .play(vec![ClusterPlay::Refuse(500, "InternalError")]);
    let unread = pool.launcher.remove_all(&three, || true);
    let asked = pool.cluster.asked().len() - before;
    pool.cluster.play(vec![
        ClusterPlay::Answer,
        ClusterPlay::Answer,
        ClusterPlay::Refuse(403, "Forbidden"),
        ClusterPlay::LoseTheAnswer,
    ]);
    let refused = pool.launcher.remove_all(&three, || true);

    assert_eq!(unread.gone, []);
    assert_eq!(failed(&unread), three);
    assert_eq!(asked, 1);
    assert_eq!(refused.gone, [2, 3].map(attempt));
    assert_eq!(failed(&refused), [attempt(1)]);
    assert_eq!(
        refused.unremoved[0].why.to_string(),
        "The cluster refused the call with 403, `Forbidden`: The test says so."
    );
    let held = pool.launcher.held().unwrap();
    let held: Vec<_> = held.iter().map(|one| one.attempt).collect();
    assert_eq!(held, [attempt(1)]);
}

/// Each failure is a sentence for a person, who is told what to look at.
///
/// Scenario: one failure of each kind is written, a refusal both with the cluster's sentence and without it, and one of a cluster that is not believed for each of three reasons: for want of an authority, for its days, and for what the library says.
///
/// Expected behavior:
/// - each is the sentence beside it.
#[test]
fn each_failure_is_a_sentence_for_a_person() {
    let refused = |sentence: Option<&str>| ClusterFailure::Refused {
        code: 403,
        reason: "Forbidden".to_owned(),
        sentence: sentence.map(str::to_owned),
    };
    let cases = [
        (
            refused(Some("jobs.batch is forbidden")),
            "The cluster refused the call with 403, `Forbidden`: jobs.batch is forbidden",
        ),
        (
            refused(None),
            "The cluster refused the call with 403, `Forbidden`.",
        ),
        (
            ClusterFailure::Away("it answered 503".to_owned()),
            "The cluster gave no answer to go by, and the call may have taken effect: it answered 503.",
        ),
        (
            ClusterFailure::Unbelieved(Unbelieved::Authority),
            "What answered is not believed to be the cluster, and nothing was sent to it: no authority that the cluster gives its pods vouches for its certificate.",
        ),
        (
            ClusterFailure::Unbelieved(Unbelieved::Date),
            "What answered is not believed to be the cluster, and nothing was sent to it: its certificate has ended, or has not begun, by this machine's clock.",
        ),
        (
            ClusterFailure::Unbelieved(Unbelieved::Unspoken("no version is shared".to_owned())),
            "What answered is not believed to be the cluster, and nothing was sent to it: no version is shared.",
        ),
        (
            ClusterFailure::NotWhole,
            "The cluster holds more of the pool than one list asks for, and listed a part.",
        ),
        (
            ClusterFailure::Outside("no such file".to_owned()),
            "This process has no cluster to ask, by what a cluster gives a pod: no such file.",
        ),
    ];
    for (failure, sentence) in cases {
        assert_eq!(failure.to_string(), sentence);
    }
}
