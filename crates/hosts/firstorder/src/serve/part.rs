// SPDX-License-Identifier: Apache-2.0
//! One part of `serve` run alone, by a program that is one of the two of a cell's control plane: the front, which answers requests and has no engine, and the engine, which listens nowhere. `up`, which runs both, runs them by [`run`](super::run).

use std::future::Future;
use std::time::Duration;

use cli::Refused;
use wire::Saying;

use super::engine::Engine;
use super::listens;
use super::looped::{beside, looped};

/// Serves the front alone: says `line`, where it listens, and then runs `answers`, the server, handed what `stops` gives, which ends once it is to stop. It runs no engine, so it takes no lease and advances no card. It calls `stops` before it says its line, as [`run`](super::run) does and for the reason that it gives.
///
/// # Errors
///
/// What `stops` and `answers` refuse; and `bug` where the line did not go out.
pub(super) async fn front<S, F, A>(
    line: &Saying,
    answers: impl FnOnce(F) -> A,
    stops: S,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Result<(), Box<Refused>>
where
    S: FnOnce() -> Result<F, Box<Refused>>,
    A: Future<Output = Result<(), Box<Refused>>>,
{
    let stop = stops()?;
    listens(line, saying)?;
    answers(stop).await
}

/// Runs `engine` alone: says that it beats, and beats until what `stops` gives ends; it then waits for the beat and the calls in flight and the give-back of its lease, together, for `bound` at most, as [`beside`] says. It is given no socket, so that it listens nowhere. It calls `stops` before it says its line, as [`run`](super::run) does, and where that line did not go out it ends before it beats, as a server does before it serves.
///
/// # Errors
///
/// What `stops` refuses; and `bug` where the line did not go out, or the engine's loop ended otherwise than by its stop.
pub(super) async fn engine<S, F>(
    engine: Engine,
    bound: Duration,
    stops: S,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Result<(), Box<Refused>>
where
    S: FnOnce() -> Result<F, Box<Refused>>,
    F: Future<Output = ()>,
{
    let stop = stops()?;
    if !saying(&Saying::Beating) {
        return Err(Refused::bug(
            "The line that says that the engine beats did not go out, so it does not beat.",
        ));
    }
    beside(
        async {
            stop.await;
            Ok(())
        },
        |halted, standing| looped(engine, halted, standing),
        saying,
        bound,
    )
    .await
}
