// SPDX-License-Identifier: Apache-2.0
//! The log lines of what the engine's loop tells: each failure is one, by its `event`, its organisation and its card where it has one, and its code, with since when the card has failed where that was kept, or the code of the failure to keep it, and never by what a store or the forge said; an arrival of a kind that the program does not know, or whose card holds a newer program's line, is one, by its number, and neither kind is ever written; so is one that the engine set aside, with its card where the policy states no board of it; and each card passed over is one, by its `event`, its organisation and its card, with no code.

use flow_application::{ArrivalNumber, Failing, read_code};
use flow_processes::{Aside, NotAdvanced, NotTaken, Told};
use tracing::field::display;
use wire::Saying;
use wire::access::OrganisationId;
use wire::board::CardId;

/// Writes the log line of what the engine's loop told, where it told a failure or a card passed over, and returns what the program says to its caller instead where it told that the engine stands by, which is no log line. Each failure is a log line at `warn`, since the engine tries again, at its next beat or, a card that keeps failing, at a later one; an arrival set aside is one at `error`, since nothing takes it again until a person looks; and a lease that it could not give back runs out by itself. A card passed over is one at `info`, since it is no failure.
pub(crate) fn told(told: &Told) -> Option<Saying> {
    match told {
        Told::StandsBy => Some(Saying::StandingBy),
        Told::NotTaken { organisation, why } => {
            not_taken(organisation, why);
            None
        }
        Told::SetAside {
            organisation,
            arrival,
            why,
        } => {
            set_aside(organisation, *arrival, *why);
            None
        }
        Told::NotAdvanced {
            organisation,
            card,
            why,
        } => {
            not_advanced(organisation, *card, why);
            None
        }
        Told::PassedOver { organisation, card } => {
            tracing::info!(
                event = "engine.advance",
                outcome = "passed_over",
                org = %organisation,
                card = %card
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
        Told::NotGivenBack(failure) => {
            tracing::warn!(
                event = "engine.give_back",
                outcome = "failed",
                code = failure.code()
            );
            None
        }
    }
}

/// Writes the log line, at `warn`, of `card` of `organisation`, whose look or advance failed, for `why`.
fn not_advanced(organisation: &OrganisationId, card: CardId, why: &NotAdvanced) {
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
}

/// Writes the log line, at `error`, of `arrival` of `organisation`, which the engine set aside, for `why`.
fn set_aside(organisation: &OrganisationId, arrival: ArrivalNumber, why: Aside) {
    let card = match why {
        Aside::Failing => None,
        Aside::Unjudged(card) => Some(display(card)),
    };
    tracing::error!(
        event = "engine.take",
        outcome = "set_aside",
        org = %organisation,
        arrival = arrival.get().get(),
        card
    );
}

/// Writes the log line, at `warn`, of the next arrival of `organisation` that the engine did not take, for `why`.
fn not_taken(organisation: &OrganisationId, why: &NotTaken) {
    match why {
        NotTaken::Failed(failure) => tracing::warn!(
            event = "engine.take",
            outcome = "failed",
            org = %organisation,
            code = failure.code()
        ),
        NotTaken::UnknownKind(arrival) => tracing::warn!(
            event = "engine.take",
            outcome = "unknown_kind",
            org = %organisation,
            arrival = arrival.get().get()
        ),
        NotTaken::NewerLine(arrival) => tracing::warn!(
            event = "engine.take",
            outcome = "newer_line",
            org = %organisation,
            arrival = arrival.get().get()
        ),
    }
}
