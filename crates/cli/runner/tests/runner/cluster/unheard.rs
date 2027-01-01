// SPDX-License-Identifier: Apache-2.0
//! What each call of a cluster comes to where the cluster refuses it, and where no whole answer comes: the first is known to have done nothing, and of the second nothing is known.

use std::time::Duration;

use firstorder_runner::ClusterFailure;
use firstorder_runner::testing::{ClusterInMemory, ClusterPlay};
use tokio::time::Instant;
use tracing::Level;

use super::{files, made, pool, session};
use crate::logged::Kept;
use crate::made::attempt;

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

/// Each failure is a sentence for a person, who is told what to look at.
///
/// Scenario: one failure of each kind is written, and a refusal both with the cluster's sentence and without it.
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
            ClusterFailure::NotWhole,
            "The cluster holds more of the pool than one list asks for, and listed a part.",
        ),
        (
            ClusterFailure::Strange("fo-1".to_owned()),
            "The Job `fo-1` has the name of an attempt's, and its labels name no such attempt, so somebody else made it.",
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
