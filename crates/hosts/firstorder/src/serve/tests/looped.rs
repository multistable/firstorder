// SPDX-License-Identifier: Apache-2.0
//! How the program ends with its engine's loop: beside a server and a loop of the test's own, with no database, since no run of the built program can make its engine's loop end before its stop.

use std::future::{Future, pending, ready};
use std::io;

use cli::Refused;
use tokio::sync::{mpsc, oneshot};
use wire::{Code, Saying};

use super::super::ended;
use super::super::looped::beside;
use super::{QUICK, WAIT, parts};

/// A loop that ends by itself ends the program at once, as a fault, though a request is still being answered.
///
/// Scenario: a server that never ends runs beside a loop that returns as it begins, before it is told to stop.
///
/// Expected behavior:
/// - the program ends within the test's wait, refused `bug`, exit 1, with the sentence that the engine's loop ended;
/// - it says nothing.
#[tokio::test]
async fn a_loop_that_returns_before_its_stop_ends_the_program_as_a_fault() {
    let (said, ended) = outcome(pending(), |_, _| ready(())).await;

    check_ended_with_its_loop(ended);
    assert_eq!(said, []);
}

/// A loop that panics ends the program at once, as a fault whose refusal holds none of the panic's words, and what the loop had told before is still said.
///
/// Scenario: a server that never ends runs beside a loop that sends a stand-by and then panics with made-up words, before it is told to stop.
///
/// Expected behavior:
/// - the program ends within the test's wait, refused `bug`, exit 1, with the sentence that the engine's loop ended, the fix of every bug and no details, so that no word of the panic is in it;
/// - it says the stand-by, once.
#[tokio::test]
async fn a_loop_that_panics_before_its_stop_ends_the_program_and_its_words_are_nowhere() {
    let (said, ended) = outcome(pending(), |_, standing| async move {
        standing.send(Saying::StandingBy).unwrap();
        panic!("tapir words");
    })
    .await;

    check_ended_with_its_loop(ended);
    assert_eq!(said, [Saying::StandingBy]);
}

/// A loop that ends as the server does, at one moment, is the same fault as one that ends before it, at every run.
///
/// Scenario: a server that ends cleanly at its second turn runs beside a loop that returns at its first, so that both have ended when the program looks again.
///
/// Expected behavior:
/// - the program ends refused `bug`, exit 1, with the sentence that the engine's loop ended.
#[tokio::test]
async fn a_loop_that_ends_as_the_server_does_is_a_fault() {
    let server = async {
        tokio::task::yield_now().await;
        Ok(())
    };

    let (_, ended) = outcome(server, |_, _| ready(())).await;

    check_ended_with_its_loop(ended);
}

/// A loop that panics in its last beat ends the program as the fault that one before the stop does.
///
/// Scenario: a server that ends cleanly runs beside a loop that waits until it is told to stop, and then panics with made-up words.
///
/// Expected behavior:
/// - the program ends refused `bug`, exit 1, with the sentence that the engine's loop ended, the fix of every bug and no details, so that no word of the panic is in it.
#[tokio::test]
async fn a_loop_that_panics_after_its_stop_is_the_same_fault() {
    let (_, ended) = outcome(ready(Ok(())), panics_once_stopped).await;

    check_ended_with_its_loop(ended);
}

/// A loop that runs past the bound of a stop is cut there, which is no fault.
///
/// Scenario: a server that ends cleanly runs beside a loop that waits until it is told to stop, sends a stand-by, and then never ends, as a beat or a give-back that waits on its database; the bound is 300 ms.
///
/// Expected behavior:
/// - the program ends within the test's wait, and is not refused;
/// - it says the stand-by, once.
#[tokio::test]
async fn a_loop_that_runs_past_the_bound_is_cut_and_the_stop_is_clean() {
    let (said, ended) = outcome(ready(Ok(())), |halted, standing| async move {
        let _ = halted.await;
        standing.send(Saying::StandingBy).unwrap();
        pending::<()>().await;
    })
    .await;

    assert!(ended.is_ok());
    assert_eq!(said, [Saying::StandingBy]);
}

/// Where the server itself failed, its refusal is the program's answer, whatever its engine's loop does then.
///
/// Scenario: a server that fails, with words of the test's own, runs beside a loop that waits until it is told to stop, and then panics.
///
/// Expected behavior:
/// - the program ends refused `bug`, with the sentence that the server stopped, and why.
#[tokio::test]
async fn a_server_that_failed_is_the_answer_though_its_loop_panicked() {
    let failed = ready(Err(io::Error::other("no more sockets")));

    let (_, ended) = outcome(failed, panics_once_stopped).await;

    let (code, message, _, _) = parts(&ended.err().unwrap());
    assert_eq!(code, Code::Bug);
    assert_eq!(message, "The server stopped: no more sockets.");
}

/// Runs `server` beside the loop that `engine` makes, as the program does, where no stop ever cuts the server's requests and the bound is the tests' short one, and returns what the program said and how it ended, which it does within the tests' wait.
async fn outcome<L>(
    server: impl Future<Output = io::Result<()>>,
    engine: impl FnOnce(oneshot::Receiver<()>, mpsc::UnboundedSender<Saying>) -> L,
) -> (Vec<Saying>, Result<(), Box<Refused>>)
where
    L: Future<Output = ()> + Send + 'static,
{
    let mut said = Vec::new();
    let mut saying = |line: &Saying| {
        said.push(line.clone());
        true
    };
    let ended = tokio::time::timeout(
        WAIT,
        beside(ended(server, pending()), engine, &mut saying, QUICK.stop),
    )
    .await
    .expect("the program ends");
    (said, ended)
}

/// A loop that waits until it is told to stop, and then panics with made-up words.
async fn panics_once_stopped(
    halted: oneshot::Receiver<()>,
    _standing: mpsc::UnboundedSender<Saying>,
) {
    let _ = halted.await;
    panic!("tapir words");
}

/// Fails the test where `ended` is not the refusal of a program that ended with its engine's loop, whole: its code and exit, its sentence, its fix and that it has no details.
fn check_ended_with_its_loop(ended: Result<(), Box<Refused>>) {
    let refused = ended.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Bug);
    assert_eq!(refused.refusal.exit(), 1);
    assert_eq!(
        message,
        "The engine's loop ended, and not by the program's stop, so the program ended with it."
    );
    assert_eq!(
        fix,
        "Report the refusal, with the line that ran the program."
    );
    assert!(details.is_null(), "{details}");
}
