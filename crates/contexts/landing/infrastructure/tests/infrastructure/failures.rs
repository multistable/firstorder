// SPDX-License-Identifier: Apache-2.0
//! GitHub's answers that hold no pull, each read as the failure (of the forge) that says why, as GitHub's documentation of its statuses and its rate limits states them.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use firstorder_landing_infrastructure::GitHub;
use jiff::Timestamp;
use landing_ports::Forge;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::{Instant, pause, sleep};
use wire::Time;
use wire::landing::{ForgeFailure, PullFound};
use wiremock::ResponseTemplate;

use crate::stand_in::{answer, answering, open_body, path_of, pull, read, recorded};

/// The time of the planted answers, as their `date` header writes it: 21 December 2026, 15:09:42 UTC.
const DATE: &str = "Mon, 21 Dec 2026 15:09:42 GMT";

/// Returns the instant `second` seconds since the Unix epoch.
fn at(second: i64) -> Time {
    Time::from(Timestamp::from_second(second).unwrap())
}

/// GitHub's statuses that hold no pull are read as the failure (of the forge) that says why, and a limit as the time when GitHub takes questions again.
///
/// Scenario: each pull is asked in a call of its own, since a failure of the forge ends a call's asking; the stand-in answers one pull each: 401; 403 with `retry-after: 30` and a date; 403 with no question remaining and the reset `1797869381`; 403 with questions remaining and that reset; 403 with neither; 403 with a date and the message of GitHub's secondary limit, and with that of its primary limit; 403 with a date and another message; 429 with a date and nothing else; 429 with `retry-after` and the reset both; 404; 410; 408; 500; 503; 422; and 304.
///
/// Expected behavior:
/// - 401 is refused;
/// - the first 403 is limited until 30 s after the date, the second until the reset, and the third and the fourth are missing, since GitHub forbids the account the pull; the two whose message names a rate limit are limited until a minute after the date, and the one with another message is missing;
/// - the 429 with a date is limited until a minute after it, and the one with both is limited by `retry-after`, which comes first;
/// - 404 and 410 are missing; 408, 500 and 503 unreachable; 422 and 304 unreadable.
#[tokio::test]
async fn each_status_that_holds_no_pull_is_its_failure() {
    let empty = json!({"message": "planted"});
    let dated = |status: u16| answer(status, &empty).insert_header("date", DATE);
    let spent = |status: u16| {
        answer(status, &empty)
            .insert_header("x-ratelimit-remaining", "0")
            .insert_header("x-ratelimit-reset", "1797869381")
    };
    let planted: Vec<ResponseTemplate> = vec![
        answer(401, &empty),
        dated(403).insert_header("retry-after", "30"),
        spent(403),
        answer(403, &empty)
            .insert_header("x-ratelimit-remaining", "12")
            .insert_header("x-ratelimit-reset", "1797869381"),
        answer(403, &empty),
        answer(403, &json!({"message": "You have exceeded a secondary rate limit. Please wait a few minutes before you try again."})).insert_header("date", DATE),
        answer(403, &json!({"message": "API rate limit exceeded for 192.0.2.1."})).insert_header("date", DATE),
        dated(403),
        dated(429),
        spent(429)
            .insert_header("date", DATE)
            .insert_header("retry-after", "5"),
        answer(404, &empty),
        answer(410, &empty),
        answer(408, &empty),
        answer(500, &empty),
        answer(503, &empty),
        answer(422, &empty),
        answer(304, &empty),
    ];
    let numbers: Vec<u32> = (1..=17).collect();
    let server = answering(
        numbers
            .iter()
            .zip(planted)
            .map(|(n, planted)| (path_of(*n), planted))
            .collect(),
    )
    .await;
    let date = 1_797_865_782;
    let forge = GitHub::new(&server.uri(), None).unwrap();

    let mut answers = Vec::new();
    for n in &numbers {
        answers.extend(forge.read(&[pull(*n)]).await);
    }

    let limited = |second: i64| Err(ForgeFailure::Limited { until: at(second) });
    assert_eq!(
        answers,
        [
            Err(ForgeFailure::Refused),
            limited(date + 30),
            limited(1_797_869_381),
            Err(ForgeFailure::Missing),
            Err(ForgeFailure::Missing),
            limited(date + 60),
            limited(date + 60),
            Err(ForgeFailure::Missing),
            limited(date + 60),
            limited(date + 5),
            Err(ForgeFailure::Missing),
            Err(ForgeFailure::Missing),
            Err(ForgeFailure::Unreachable),
            Err(ForgeFailure::Unreachable),
            Err(ForgeFailure::Unreachable),
            Err(ForgeFailure::Unreadable),
            Err(ForgeFailure::Unreadable),
        ]
    );
}

/// A failure is asked no second time by the adapter itself, and a forge that cannot be reached is unreachable.
///
/// Scenario: the stand-in answers 503 for one pull and 200 for nothing else; the pull is asked once, and then a forge at an address where nothing listens is asked.
///
/// Expected behavior:
/// - the pull is unreachable, and the stand-in was asked once;
/// - the forge where nothing listens is unreachable.
#[tokio::test]
async fn a_failure_is_asked_no_second_time_and_a_silent_forge_is_unreachable() {
    let server = answering(vec![(path_of(1), answer(503, &json!({})))]).await;
    let nowhere = GitHub::new("http://127.0.0.1:1", None).unwrap();

    assert_eq!(
        read(&server, &[pull(1)]).await,
        [Err(ForgeFailure::Unreachable)]
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    assert_eq!(
        nowhere.read(&[pull(1)]).await,
        [Err(ForgeFailure::Unreachable)]
    );
}

/// Returns what a forge that gives the raw answer `answer` to one question, and then closes the connection, answers of one pull.
async fn raw(answer: &'static str) -> Vec<Result<PullFound, ForgeFailure>> {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut connection, _) = listener.accept().await.unwrap();
        let mut question = [0_u8; 4096];
        let _ = connection.read(&mut question).await.unwrap();
        connection.write_all(answer.as_bytes()).await.unwrap();
    });
    let forge = GitHub::new(&format!("http://{address}"), None).unwrap();

    let answers = forge.read(&[pull(1)]).await;

    server.await.unwrap();
    answers
}

/// An answer cut short, a body shorter than its length says, is a forge that failed as it answered; and a limit that says no time, not even the answer's own, is one that may answer later.
///
/// Scenario: a server takes the question, answers 200 with a length of 1000 bytes, sends 10 of them and closes the connection; then another answers 429 with no `date` and no other header.
///
/// Expected behavior:
/// - each is unreachable.
#[tokio::test]
async fn an_answer_cut_short_or_a_limit_with_no_time_is_unreachable() {
    let cut = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 1000\r\n\r\n{\"state\":";
    let timeless = "HTTP/1.1 429 Too Many Requests\r\ncontent-length: 0\r\n\r\n";

    assert_eq!(raw(cut).await, [Err(ForgeFailure::Unreachable)]);
    assert_eq!(raw(timeless).await, [Err(ForgeFailure::Unreachable)]);
}

/// Returns what a forge that gives the raw answer `answer` to every question, each on a connection that it then closes, answers of three pulls asked in one call, and how many questions it was asked.
async fn raw_three(answer: &'static str) -> (Vec<Result<PullFound, ForgeFailure>>, usize) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    let server = tokio::spawn(async move {
        loop {
            let (mut connection, _) = listener.accept().await.unwrap();
            let mut question = [0_u8; 4096];
            if connection.read(&mut question).await.unwrap() > 0 {
                counted.fetch_add(1, Ordering::SeqCst);
                connection.write_all(answer.as_bytes()).await.unwrap();
            }
        }
    });
    let forge = GitHub::new(&format!("http://{address}"), None).unwrap();

    let answers = forge.read(&[pull(1), pull(2), pull(3)]).await;

    server.abort();
    (answers, asked.load(Ordering::SeqCst))
}

/// Once GitHub says that it is limited, the call asks no further, whether or not the limit says until when: each pull after it is answered as that pull was, with no question.
///
/// Scenario: the stand-in answers the first of three pulls 429 with `retry-after: 30` and a date, and would give the other two; the three are asked in one call. Then a raw server answers every question 429 with no `date` and no other header; then another answers every question 403 whose message names a rate limit, with no time and no `date`; three pulls are asked of each in one call.
///
/// Expected behavior:
/// - the three of the first are limited until 30 s after the date, and the stand-in was asked one question;
/// - the three of each raw server are unreachable, since the limit says no time, and each server was asked one question.
#[tokio::test]
async fn a_limit_ends_the_asking_of_its_call() {
    let server = answering(vec![
        (
            path_of(1),
            answer(429, &json!({"message": "planted"}))
                .insert_header("date", DATE)
                .insert_header("retry-after", "30"),
        ),
        (path_of(2), answer(404, &json!({"message": "planted"}))),
        (path_of(3), answer(404, &json!({"message": "planted"}))),
    ])
    .await;
    let limited = Err(ForgeFailure::Limited {
        until: at(1_797_865_782 + 30),
    });

    let answers = read(&server, &[pull(1), pull(2), pull(3)]).await;

    assert_eq!(answers, [limited.clone(), limited.clone(), limited]);
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    let unreachable = vec![Err(ForgeFailure::Unreachable); 3];
    for timeless in [
        "HTTP/1.1 429 Too Many Requests\r\nconnection: close\r\ncontent-length: 0\r\n\r\n",
        "HTTP/1.1 403 Forbidden\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: 56\r\n\r\n{\"message\": \"You have exceeded a secondary rate limit.\"}",
    ] {
        assert_eq!(
            raw_three(timeless).await,
            (unreachable.clone(), 1),
            "{timeless}"
        );
    }
}

/// Once GitHub itself fails a question, refusing the token, failing as it answers or answering in a form that the adapter cannot read, the call asks no further: each pull after it is answered as that pull was, with no question; a pull that GitHub does not hold is that pull's own answer, and the asking goes on.
///
/// Scenario: for each of 401, 503 and 422, a stand-in answers the first of three pulls 404, the second that status, and would answer the third 404; the three are asked in one call.
///
/// Expected behavior:
/// - the first is missing, and the second and the third are refused, unreachable or unreadable, as the status says;
/// - each stand-in was asked two questions.
#[tokio::test]
async fn a_failure_of_the_forge_ends_the_asking_of_its_call() {
    let missing = || answer(404, &json!({"message": "planted"}));
    for (status, failure) in [
        (401, ForgeFailure::Refused),
        (503, ForgeFailure::Unreachable),
        (422, ForgeFailure::Unreadable),
    ] {
        let server = answering(vec![
            (path_of(1), missing()),
            (path_of(2), answer(status, &json!({"message": "planted"}))),
            (path_of(3), missing()),
        ])
        .await;

        let answers = read(&server, &[pull(1), pull(2), pull(3)]).await;

        assert_eq!(
            answers,
            [
                Err(ForgeFailure::Missing),
                Err(failure.clone()),
                Err(failure)
            ],
            "{status}"
        );
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            2,
            "{status}"
        );
    }
}

/// An answer is read up to 1 MiB and no byte further: past it a pull is unreadable, and an answer that holds none is the failure that its status says.
///
/// Scenario: a stand-in answers the recorded open pull, with spaces after it until its body is 1 MiB; others answer it a byte longer than that, with the status 200, with 503, and with 429, a date and `retry-after: 30`; each is asked for the pull in a call of its own.
///
/// Expected behavior:
/// - the pull of 1 MiB is found as the recorded one is;
/// - the one a byte longer is unreadable, the 503 unreachable, and the 429 limited until 30 s after the date.
#[tokio::test]
async fn an_answer_is_read_up_to_a_mebibyte_and_no_byte_further() {
    let mebibyte = 1024 * 1024;
    let long = |status: u16, bytes: usize| {
        let mut body = open_body().to_string();
        body.push_str(&" ".repeat(bytes - body.len()));
        ResponseTemplate::new(status).set_body_raw(body, "application/json")
    };
    let recorded = answering(vec![(path_of(18), recorded("pull-18.json"))]).await;
    let found = read(&recorded, &[pull(18)]).await;
    let limited = ForgeFailure::Limited {
        until: at(1_797_865_782 + 30),
    };

    assert!(found[0].is_ok(), "{found:?}");
    for (case, planted, expected) in [
        ("a pull of 1 MiB", long(200, mebibyte), found),
        (
            "a pull a byte longer",
            long(200, mebibyte + 1),
            vec![Err(ForgeFailure::Unreadable)],
        ),
        (
            "a 503 a byte longer",
            long(503, mebibyte + 1),
            vec![Err(ForgeFailure::Unreachable)],
        ),
        (
            "a 429 a byte longer",
            long(429, mebibyte + 1)
                .insert_header("date", DATE)
                .insert_header("retry-after", "30"),
            vec![Err(limited)],
        ),
    ] {
        let server = answering(vec![(path_of(18), planted)]).await;

        assert_eq!(read(&server, &[pull(18)]).await, expected, "{case}");
    }
}

/// GitHub has 30 seconds for the whole of its answer of one pull, however steadily the answer comes: past them it is a forge that did not answer.
///
/// Scenario: a server takes the question, answers 200 with a length of 1000 bytes at once, and sends one of them each 20 seconds, so that no part is waited for as long as 30; from the question on, the test's clock moves by itself where every task waits.
///
/// Expected behavior:
/// - the pull is unreachable;
/// - it was given up 30 seconds after it was asked.
#[tokio::test]
async fn an_answer_that_is_not_whole_within_30_seconds_is_unreachable() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut connection, _) = listener.accept().await.unwrap();
        let mut question = [0_u8; 4096];
        let _ = connection.read(&mut question).await.unwrap();
        pause();
        let head =
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 1000\r\n\r\n";
        connection.write_all(head.as_bytes()).await.unwrap();
        while connection.write_all(b" ").await.is_ok() {
            sleep(Duration::from_secs(20)).await;
        }
    });
    let forge = GitHub::new(&format!("http://{address}"), None).unwrap();
    let asked = Instant::now();

    let answers = forge.read(&[pull(1)]).await;

    server.abort();
    assert_eq!(answers, [Err(ForgeFailure::Unreachable)]);
    assert_eq!(asked.elapsed().as_secs(), 30);
}
