// SPDX-License-Identifier: Apache-2.0
//! The bounds of each question of what stands on a pull: an answer that is late, cut off or too long is a failure, and never one that holds nothing.

use firstorder_landing_infrastructure::GitHub;
use landing_ports::Forge;
use outward::Does;
use tokio::time::Instant;
use wire::landing::ForgeFailure;

use super::everything;
use crate::stand_in::{answers, in_memory, pull};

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

/// GitHub has 30 seconds for the whole of each answer, however steadily it comes: past them it is a forge that did not answer.
///
/// Scenario: for each of the three questions, a stand-in answers 200 with a length of 1000 bytes at once, and sends one of them each second; the test's clock moves by itself where every task waits.
///
/// Expected behavior:
/// - each is unreachable, 30 seconds after it was asked.
#[tokio::test(start_paused = true)]
async fn an_answer_of_what_stands_on_a_pull_has_30_seconds() {
    for asks in EACH {
        let head = "HTTP/1.1 200 OK\r\ncontent-length: 1000\r\n\r\n";
        let (_server, forge) = in_memory(vec![Does::Trickles(head.into(), vec![b' '; 1000])]);
        let asked = Instant::now();

        let failure = asks.fails(&forge).await;

        assert_eq!(failure, Some(ForgeFailure::Unreachable), "{asks:?}");
        assert_eq!(asked.elapsed().as_secs(), 30, "{asks:?}");
    }
}

/// An answer that breaks off before its end is a forge that did not answer, whatever it held so far.
///
/// Scenario: for each of the three questions, a stand-in answers 200 with the whole JSON of an answer, says that one byte more follows, and ends the connection.
///
/// Expected behavior:
/// - each is unreachable, though the stand-in heard it.
#[tokio::test]
async fn an_answer_that_breaks_off_is_no_answer() {
    for asks in EACH {
        let body = asks.answer();
        let length = body.len() + 1;
        let whole = format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\n\r\n{body}");
        let (mut server, forge) = in_memory(vec![Does::Answers(whole.into())]);

        let failure = asks.fails(&forge).await;

        assert_eq!(server.heard().len(), 1, "{asks:?}");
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
        let long = |bytes: usize| {
            let mut body = asks.answer();
            body.push_str(&" ".repeat(bytes - body.len()));
            answers("200 OK", "", &body)
        };
        let (_server, forge) = in_memory(vec![long(read), long(read + 1)]);

        let whole = asks.fails(&forge).await;
        let longer = asks.fails(&forge).await;

        assert_eq!(whole, None, "{asks:?}");
        assert_eq!(longer, Some(ForgeFailure::Unreadable), "{asks:?}");
    }
}
