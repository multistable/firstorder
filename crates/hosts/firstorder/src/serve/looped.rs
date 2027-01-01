// SPDX-License-Identifier: Apache-2.0
//! The engine's loop as the program runs it, for `serve --part engine` and for `up` alike: [`looped`] is the loop, and [`beside`] runs it beside the rest of the program, tells it to stop once that ended, and ends the program as a fault where the loop ends before.

use std::future::Future;
use std::pin::pin;
use std::time::Duration;

use cli::Refused;
use flow_application::RENEW_SECONDS;
use flow_processes::Every;
use tokio::sync::{mpsc, oneshot};
use wire::Saying;

use super::engine::Engine;

/// Runs the engine's loop, which `engine` makes, beside `other`, what the program does but for its engine, until that ends or the loop does, and says to `saying` each line that the loop sends. For a program that runs both parts, `other` is the server, as [`answering`](super::answering) runs it; for one that runs the engine alone, its stop, and nothing more. It hands `engine` what ends once the loop is told to stop, which is once `other` ended, and where the loop sends what the program says. The loop then ends after its beat in flight, its calls in flight and the give-back of its lease, which this waits for `bound` at most, together. The loop gives the beat and the calls [`STOP_SECONDS`](flow_processes::STOP_SECONDS) of it, and tells each call that it left, so that what `bound` cuts, and nothing tells, is a give-back that the store holds up. It returns once it has said every line that the loop sent: a stand-by that the last beat told is said too.
///
/// A loop that ends before it is told to stop, by a panic or otherwise, ends this at once, whatever requests the server is answering, so that no program goes on answering with no engine behind it; and where `other` ended at that same moment, the loop's end is the answer.
///
/// # Errors
///
/// `bug` where the loop ended before it was told to stop; what `other` refused; and, where it refused nothing, `bug` where the loop panicked once it was told to stop.
pub(super) async fn beside<L>(
    other: impl Future<Output = Result<(), Box<Refused>>>,
    engine: impl FnOnce(oneshot::Receiver<()>, mpsc::UnboundedSender<Saying>) -> L,
    saying: &mut dyn FnMut(&Saying) -> bool,
    bound: Duration,
) -> Result<(), Box<Refused>>
where
    L: Future<Output = ()> + Send + 'static,
{
    let (halt, halted) = oneshot::channel::<()>();
    let (standing, mut stands) = mpsc::unbounded_channel::<Saying>();
    let mut beating = tokio::spawn(engine(halted, standing));
    let mut other = pin!(other);
    // How the rest of the program ended, or none where the loop ended first.
    let stopped = loop {
        tokio::select! {
            // The loop's end is read first, so that one that is ready with the other's is the same answer at every run.
            biased;
            _ = &mut beating => break None,
            ended = &mut other => break Some(ended),
            Some(said) = stands.recv() => {
                // A line that did not go out is not said again: the next stand-by says it.
                let _ = saying(&said);
            }
        }
    };
    drop(halt);
    let ended = match stopped {
        // The loop has answered, and to ask a task that has answered again is a panic.
        None => Err(unlooped()),
        Some(stopped) => match tokio::time::timeout(bound, beating).await {
            Ok(Err(_)) => stopped.and_then(|()| Err(unlooped())),
            Ok(Ok(())) | Err(_) => stopped,
        },
    };
    while let Ok(said) = stands.try_recv() {
        let _ = saying(&said);
    }
    ended
}

/// Refuses as a `bug` a loop of the engine's that ended otherwise than by its stop. It takes nothing of how the loop ended, since the error of a task that panicked prints the panic's own words, which may hold a value from outside; a panic's place is in its log line.
fn unlooped() -> Box<Refused> {
    Refused::bug(
        "The engine's loop ended, and not by the program's stop, so the program ended with it.",
    )
}

/// Runs `engine`'s loop until `halted` ends, sending to `standing` what the program says each time the engine begins to stand by, and writing each failure that it tells, and each card that it passed over, as a log line. Taking the lease is not said.
pub(super) async fn looped(
    engine: Engine,
    halted: oneshot::Receiver<()>,
    standing: mpsc::UnboundedSender<Saying>,
) {
    // The one place that the loop's ticks are made: as its first beat begins, so that each is counted from when the beat before began.
    let mut ticks = Every::new(Duration::from_secs(RENEW_SECONDS.into()));
    let halted = async move {
        let _ = halted.await;
    };
    flow_processes::run(&engine, &mut ticks, halted, |told| {
        if let Some(said) = crate::logging::told(&told) {
            let _ = standing.send(said);
        }
    })
    .await;
}
