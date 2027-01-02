// SPDX-License-Identifier: Apache-2.0
//! The log lines of what the engine's loop tells: each failure is one, by its `event`, its organisation and its card where it has one, and its code, with since when the card has failed where that was kept, or, where keeping a card's failure, an arrival's or an effect's failed, the code of that second failure, and never by what a store or the forge said; an arrival of a kind that the program does not know, or whose card holds a newer program's line, is one, by its number, and neither kind is ever written; so is one that the engine set aside; the deliveries (of the forge) that the engine took in a beat and that bring nothing forward are one, by how many of an organisation there were, and where their bodies could not be read by the names of their events and the paths of the fields at fault, and never by a word of a body or by a repository; so is an unread line of an organisation's log that the engine went past, by its number and the card that it names, and never by its kind or a word of it; and each card passed over is one, by its `event`, its organisation and its card, with no code; and so is each call of an effect (an act owed outside) that failed, was late or was left as the engine stopped, by its organisation, the card or the consent that owes the effect, and the effect's id and its kind, with a code where it failed, and never by what it asked.

use std::collections::BTreeSet;

use flow_application::{EffectId, EffectKey, Failing, Failure, read_code};
use flow_processes::{NotAdvanced, NotPerformed, NotTaken, Told};
use tracing::field::display;
use uuid::Uuid;
use wire::Saying;
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};
use wire::landing::EventName;

/// Writes the log line of what the engine's loop told, where it told a failure, a card passed over or deliveries that bring nothing forward, and returns what the program says to its caller instead where it told that the engine stands by, which is no log line. Each failure is a log line at `warn`, since the engine tries again, at its next beat or, a card that keeps failing, at a later one; an arrival set aside is one at `error`, since nothing takes it again until a person has it taken, and so is an unread line, since the engine never comes back to it; a call left as it stopped is tried again once its effect is due, by the engine that has the lease then; and a lease that it could not give back runs out by itself. A card passed over is one at `info`, since it is no failure; and the deliveries that name no pull are one at `debug`, since the forge sends many.
pub(crate) fn told(told: &Told) -> Option<Saying> {
    match told {
        Told::StandsBy => return Some(Saying::StandingBy),
        Told::NotTaken { organisation, why } => not_taken(organisation, why),
        Told::SetAside {
            organisation,
            arrival,
        } => tracing::error!(
            event = "engine.take",
            outcome = "set_aside",
            org = %organisation,
            arrival = arrival.get().get()
        ),
        Told::NoPull {
            organisation,
            count,
        } => tracing::debug!(
            event = "engine.take",
            outcome = "no_pull",
            org = %organisation,
            count
        ),
        Told::UnreadableDeliveries {
            organisation,
            count,
            deliveries,
        } => tracing::warn!(
            event = "engine.take",
            outcome = "unreadable",
            org = %organisation,
            count,
            deliveries = %named(deliveries)
        ),
        Told::Unread {
            organisation,
            line,
            card,
        } => unread(organisation, *line, *card),
        Told::NotAdvanced {
            organisation,
            card,
            why,
        } => not_advanced(organisation, *card, why),
        Told::PassedOver { organisation, card } => tracing::info!(
            event = "engine.advance",
            outcome = "passed_over",
            org = %organisation,
            card = %card
        ),
        Told::NotWorked {
            organisation,
            failure,
        } => tracing::warn!(
            event = "engine.portion",
            outcome = "failed",
            org = %organisation,
            code = failure.code()
        ),
        Told::Failed(failure) => tracing::warn!(
            event = "engine.beat",
            outcome = "failed",
            code = failure.code()
        ),
        Told::NotPerformed {
            organisation,
            effect,
            key,
            why,
        } => called(organisation, *effect, *key, Some(why)),
        Told::Left {
            organisation,
            effect,
            key,
        } => called(organisation, *effect, *key, None),
        Told::NotGivenBack(failure) => tracing::warn!(
            event = "engine.give_back",
            outcome = "failed",
            code = failure.code()
        ),
    }
    None
}

/// Writes the log line, at `error`, of the unread line `line` of `organisation`'s log, which the engine went past, with the card that it names, `card`, where it names one.
fn unread(organisation: &OrganisationId, line: Seq, card: Option<CardId>) {
    tracing::error!(
        event = "engine.follow",
        outcome = "unread",
        org = %organisation,
        line = line.get().get(),
        card = card.map(display)
    );
}

/// Returns `deliveries` in their order, each by the name of its event, with the path of the field at fault in brackets after it where there is one, and with a comma between each two.
fn named(deliveries: &BTreeSet<(EventName, Option<&'static str>)>) -> String {
    let each = deliveries.iter().map(|(event, field)| match field {
        Some(field) => format!("{} ({field})", event.as_str()),
        None => event.as_str().to_owned(),
    });
    each.collect::<Vec<_>>().join(", ")
}

/// Writes the log line, at `warn`, of `card` of `organisation`, whose advance failed, for `why`.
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

/// Writes the log line, at `warn`, of a call of `effect`, of `key`, which `organisation` owes: of one that did not perform it, for `why`, or of one that was in flight still as the engine stopped, where that is none. Each line names the effect alike, so that two of one effect can be joined: by its id, by the word of its kind, and by the card that owes it, or the consent, with no field of the other. One whose try was late, or that was left, has no code, since nothing failed that has one. A failure that was to be kept and was not is one line too, which holds the code of that second failure as `unkept`.
fn called(
    organisation: &OrganisationId,
    effect: EffectId,
    key: EffectKey,
    why: Option<&NotPerformed>,
) {
    let (card, consent) = match key {
        EffectKey::ReadPulls(card) => (Some(display(card)), None),
        EffectKey::BindInstallation(consent) => (None, Some(display(consent))),
    };
    let (effect, kind) = (display(Uuid::from_u128(effect.number())), key.kind().word());
    let (outcome, code, unkept) = match why {
        Some(NotPerformed::NotRead(failed)) => {
            tracing::warn!(
                event = "engine.read",
                outcome = "failed",
                org = %organisation,
                card,
                consent,
                effect,
                kind,
                code = read_code(*failed)
            );
            return;
        }
        Some(NotPerformed::Failed(failed)) => {
            let unkept = failed.unkept.as_ref().map(Failure::code);
            ("failed", Some(failed.failure.code()), unkept)
        }
        Some(NotPerformed::Late) => ("late", None, None),
        None => ("left", None, None),
    };
    tracing::warn!(
        event = "engine.perform",
        outcome,
        org = %organisation,
        card,
        consent,
        effect,
        kind,
        code,
        unkept
    );
}

/// Writes the log line, at `warn`, of the next arrival of `organisation` that the engine did not take, for `why`. A taking whose failure could not be kept is one line too, which holds the code of that second failure as `unkept`; a failure that may pass, as a busy store's, is never kept, and its line has none.
fn not_taken(organisation: &OrganisationId, why: &NotTaken) {
    match why {
        NotTaken::Failed(failed) => tracing::warn!(
            event = "engine.take",
            outcome = "failed",
            org = %organisation,
            code = failed.failure.code(),
            unkept = failed.unkept.as_ref().map(Failure::code)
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
