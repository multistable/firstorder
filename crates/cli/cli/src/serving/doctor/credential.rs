// SPDX-License-Identifier: Apache-2.0
//! The check `credential` of `doctor`: whom the server takes the caller for, in which organisation, and until when; and, where a turn calls, whether it takes the token of the turn's attempt.

use client::{Client, Stop};
use wire::access::{CallerSort, CallerView};
use wire::flow::AttemptRef;
use wire::{Code, LineLevel, Open};

use super::{Check, Found, Known, Looked};
use crate::answers::Program;

/// The caller's credential, by what `/v1/caller` answers of it, or, of a turn's, by what the read of that turn's card does.
pub(super) const CREDENTIAL: Check = Check {
    name: "credential",
    looks,
};

/// Asks the server whom it takes the caller for, and returns what was found. Where a turn calls, it asks for that turn's own card instead, the one read that its token opens: the server would tell it no caller, and refuse a token that is live. That the server does not take the credential is a fault, in its own words and with its own fix; any other refusal, and no answer, say nothing of the credential, and leave it unread. Where `known` says that the server lacks its database it asks nothing, since the server would look the credential up there, and wait for it.
fn looks(program: &Program<'_>, known: &mut Known) -> Looked {
    if known.no_database {
        let why = "Credential was not asked about, since the server looks it up in the database that it does not reach.";
        return Ok(vec![Found::not_known(CREDENTIAL.name, why)]);
    }
    let client = Client::new(program.transport);
    let asked = match program.transport.attempt() {
        None => client.caller().map(|caller| {
            let caller = caller.value;
            Found::at(LineLevel::Ok, &caller.actor.to_string(), taken(&caller))
        }),
        Some(own) => client
            .card(&own.card.to_string())
            .map(|_| Found::at(LineLevel::Ok, CREDENTIAL.name, of_a_turn(own))),
    };
    let found = match asked {
        Ok(found) => found,
        Err(stop) if untaken(&stop) => {
            let Stop { refusal, fix } = *stop;
            let says = format!("The server does not take this credential: {refusal}");
            Found::at(LineLevel::Fail, CREDENTIAL.name, says).mended(fix, None)
        }
        Err(stop) => return Err(stop),
    };
    Ok(vec![found])
}

/// Returns whether `stop` says that the credential opens nothing: one that the server does not know, one that has ended, or the token of an attempt that is not live.
fn untaken(stop: &Stop) -> bool {
    [Code::NotSignedIn, Code::TokenEnded, Code::NotLive]
        .map(Open::Known)
        .contains(&stop.refusal.code())
}

/// Returns the sentence that says which turn calls, of which card, by the token of the attempt `own`. It says no end of the token, since nothing tells one.
fn of_a_turn(own: AttemptRef) -> String {
    format!(
        "You call as turn {} of the card `{}`, by the token of its attempt {}.",
        own.turn, own.card, own.attempt
    )
}

/// Returns the sentence that says whom the server takes the caller for: their name, or their actor's id where it gives none; the sort of their credential; their organisation, by its name or else its id; and the day on which the credential ends, in UTC.
fn taken(caller: &CallerView) -> String {
    let who = caller
        .name
        .clone()
        .unwrap_or_else(|| caller.actor.to_string());
    let sort = match &caller.sort {
        Open::Known(CallerSort::Page) => "a browser's sign-in".to_owned(),
        Open::Known(CallerSort::Laptop) => "a laptop's token".to_owned(),
        Open::Known(CallerSort::Automation) => "an automation's token".to_owned(),
        Open::Unknown(_) => format!("a credential of the sort `{}`", caller.sort),
    };
    let organisation = &caller.organisation;
    let organisation = organisation
        .name
        .as_deref()
        .unwrap_or(organisation.id.as_str());
    format!(
        "You call as `{who}`, by {sort}, in `{organisation}`. It ends on {}.",
        caller.ends.day()
    )
}
