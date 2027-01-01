// SPDX-License-Identifier: Apache-2.0
//! The check `credential` of `doctor`: whom the server takes the caller for, in which organisation, and until when.

use client::{Client, Stop};
use wire::access::{CallerSort, CallerView};
use wire::{Code, LineLevel, Open};

use super::{Check, Found};
use crate::answers::Program;

/// The caller's credential, by what `/v1/caller` answers of it.
pub(super) const CREDENTIAL: Check = Check {
    name: "credential",
    looks,
};

/// Asks the server whom it takes the caller for, and returns what was found. That the server takes the credential for nobody's is a fault, in its own words and with its own fix; any other refusal, and no answer, say nothing of the credential, and leave it unread.
fn looks(program: &Program<'_>) -> Result<Vec<Found>, Box<Stop>> {
    // Where no server is called, the refusal is the client's own, and no server's word of the credential.
    program.transport.server()?;
    let found = match Client::new(program.transport).caller() {
        Ok(caller) => {
            let caller = caller.value;
            Found::at(LineLevel::Ok, &caller.actor.to_string(), taken(&caller))
        }
        Err(stop) if untaken(&stop) => {
            let Stop { refusal, fix } = *stop;
            let says = format!("The server takes this credential for nobody's: {refusal}");
            Found::at(LineLevel::Fail, CREDENTIAL.name, says).mended(fix, None)
        }
        Err(stop) => return Err(stop),
    };
    Ok(vec![found])
}

/// Returns whether `stop` says that the credential is nobody's: one that the server does not keep, or one that has ended.
fn untaken(stop: &Stop) -> bool {
    [Code::NotSignedIn, Code::TokenEnded]
        .map(Open::Known)
        .contains(&stop.refusal.code())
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
