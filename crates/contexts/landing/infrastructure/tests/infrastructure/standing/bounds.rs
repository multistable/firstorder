// SPDX-License-Identifier: Apache-2.0
//! The bounds of each question of what stands on a pull: an answer that is late, cut off or too long is a failure, and never one that holds nothing.

use std::time::Duration;

use firstorder_landing_infrastructure::GitHub;
use landing_ports::Forge;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::{Instant, pause, resume, sleep};
use wire::landing::ForgeFailure;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::everything;
use crate::stand_in::pull;

/// One of the three questions.
#[derive(Clone, Copy, Debug)]
enum Asks {
    /// What stands on a pull.
    On,
    /// The pulls of a branch.
    OfBranch,
    /// Whether a person may write.
    MayWrite,
}

/// The three questions.
const EACH: [Asks; 3] = [Asks::On, Asks::OfBranch, Asks::MayWrite];

impl Asks {
    /// Asks `forge`, and returns the failure, or none where it answered.
    async fn fails(self, forge: &GitHub) -> Option<ForgeFailure> {
        let repository = pull(1).repository;
        match self {
            Self::On => forge.on(&pull(1)).await.err(),
            Self::OfBranch => {
                let branch = "reminder".parse().unwrap();
                forge.of_branch(&repository, &branch).await.err()
            }
            Self::MayWrite => {
                let person = "ada".parse().unwrap();
                forge.may_write(&repository, &person).await.err()
            }
        }
    }

    /// Returns an answer of GitHub's to the question, as JSON.
    fn answer(self) -> String {
        match self {
            Self::On => everything().to_string(),
            Self::OfBranch => "[]".to_owned(),
            Self::MayWrite => r#"{"permission": "write"}"#.to_owned(),
        }
    }
}

/// Returns a socket that waits for a question, and the forge that asks there.
async fn listening() -> (TcpListener, GitHub) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    (listener, GitHub::new(&address, None).unwrap())
}

/// GitHub has 30 seconds for the whole of each answer, however steadily it comes: past them it is a forge that did not answer.
///
/// Scenario: for each of the three questions, a server takes it, answers 200 with a length of 1000 bytes at once, and sends one of them each 20 seconds; from the question on, the test's clock moves by itself where every task waits.
///
/// Expected behavior:
/// - each is unreachable, 30 seconds after it was asked.
#[tokio::test]
async fn an_answer_of_what_stands_on_a_pull_has_30_seconds() {
    for asks in EACH {
        let (listener, forge) = listening().await;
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
        let asked = Instant::now();

        let failure = asks.fails(&forge).await;

        server.abort();
        assert_eq!(failure, Some(ForgeFailure::Unreachable), "{asks:?}");
        assert_eq!(asked.elapsed().as_secs(), 30, "{asks:?}");
        resume();
    }
}

/// An answer that breaks off before its end is a forge that did not answer, whatever it held so far.
///
/// Scenario: for each of the three questions, a server answers 200 with the whole JSON of an answer, says that one byte more follows, and closes the connection.
///
/// Expected behavior:
/// - each is unreachable.
#[tokio::test]
async fn an_answer_that_breaks_off_is_no_answer() {
    for asks in EACH {
        let (listener, forge) = listening().await;
        let body = asks.answer();
        let whole = format!(
            "HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
            body.len() + 1
        );
        let server = tokio::spawn(async move {
            let (mut connection, _) = listener.accept().await.unwrap();
            let mut question = [0_u8; 4096];
            let _ = connection.read(&mut question).await.unwrap();
            connection.write_all(whole.as_bytes()).await.unwrap();
        });

        let failure = asks.fails(&forge).await;

        server.await.unwrap();
        assert_eq!(failure, Some(ForgeFailure::Unreachable), "{asks:?}");
    }
}

/// An answer is read up to 1 MiB and no byte further: past it, it cannot be read.
///
/// Scenario: for each of the three questions, GitHub gives an answer with spaces after it until it is 1 MiB, and then one a byte longer.
///
/// Expected behavior:
/// - the first is read, and the second is unreadable.
#[tokio::test]
async fn an_answer_of_what_stands_on_a_pull_is_read_up_to_a_mebibyte() {
    let read = 1024 * 1024;
    for asks in EACH {
        let server = MockServer::start().await;
        for bytes in [read, read + 1] {
            let mut body = asks.answer();
            body.push_str(&" ".repeat(bytes - body.len()));
            let answer = ResponseTemplate::new(200).set_body_raw(body, "application/json");
            Mock::given(any())
                .respond_with(answer)
                .up_to_n_times(1)
                .mount(&server)
                .await;
        }
        let forge = GitHub::new(&server.uri(), None).unwrap();

        let whole = asks.fails(&forge).await;
        let longer = asks.fails(&forge).await;

        assert_eq!(whole, None, "{asks:?}");
        assert_eq!(longer, Some(ForgeFailure::Unreadable), "{asks:?}");
    }
}
