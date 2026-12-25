// SPDX-License-Identifier: Apache-2.0
//! The log lines of what the engine's loop tells: each failure is one, by its `event`, its card where it has one, and its code, and never by what a store or the forge said.

use flow_application::read_code;
use flow_processes::Told;
use wire::Saying;

/// Writes the log line of what the engine's loop told, where it told a failure, and returns what the program says to its caller instead where it told that the engine stands by, which is no log line. Each failure is a log line at `warn`, since the engine tries again at its next beat.
pub(crate) fn told(told: &Told) -> Option<Saying> {
    match told {
        Told::StandsBy => Some(Saying::StandingBy),
        Told::NotAdvanced { card, failure } => {
            tracing::warn!(
                event = "engine.advance",
                outcome = "failed",
                card = %card,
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
        Told::NotRead { card, failed } => {
            tracing::warn!(
                event = "engine.read",
                outcome = "failed",
                card = %card,
                code = read_code(*failed)
            );
            None
        }
    }
}
