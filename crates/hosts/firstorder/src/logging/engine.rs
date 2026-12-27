// SPDX-License-Identifier: Apache-2.0
//! The log lines of what the engine's loop tells: each failure is one, by its `event`, its organisation and its card where it has one, and its code, with since when the card has failed where that was kept, or the code of the failure to keep it, and never by what a store or the forge said.

use flow_application::{Failing, read_code};
use flow_processes::Told;
use tracing::field::display;
use wire::Saying;

/// Writes the log line of what the engine's loop told, where it told a failure, and returns what the program says to its caller instead where it told that the engine stands by, which is no log line. Each failure is a log line at `warn`, since the engine tries again, at its next beat or, a card that keeps failing, at a later one.
pub(crate) fn told(told: &Told) -> Option<Saying> {
    match told {
        Told::StandsBy => Some(Saying::StandingBy),
        Told::NotAdvanced {
            organisation,
            card,
            why,
        } => {
            let (since, unkept) = match &why.kept {
                Ok(Failing::Since(since)) => (Some(display(since)), None),
                Ok(Failing::Superseded) => (None, None),
                Err(failure) => (None, Some(failure.code())),
            };
            tracing::warn!(
                event = "engine.advance",
                outcome = "failed",
                org = %organisation,
                card = %card,
                code = why.failure.code(),
                failing_since = since,
                unkept
            );
            None
        }
        Told::NotWorked {
            organisation,
            failure,
        } => {
            tracing::warn!(
                event = "engine.portion",
                outcome = "failed",
                org = %organisation,
                code = failure.code()
            );
            None
        }
        Told::Failed(failure) => {
            tracing::warn!(
                event = "engine.beat",
                outcome = "failed",
                code = failure.code()
            );
            None
        }
        Told::NotRead {
            organisation,
            card,
            failed,
        } => {
            tracing::warn!(
                event = "engine.read",
                outcome = "failed",
                org = %organisation,
                card = %card,
                code = read_code(*failed)
            );
            None
        }
    }
}
