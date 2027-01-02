// SPDX-License-Identifier: Apache-2.0
//! What to do about a pause or a resume of a card that was refused, where the fix that its code gives at every other command would send its caller wrong.

use wire::board::Command;
use wire::{Code, Refusal};

use crate::answer::Stop;

#[cfg(test)]
mod tests;

/// The fix of a resume that an agent sends of a card that somebody else than its own person paused, or the program: [`A_PERSON`](crate::answer::A_PERSON)'s own words, with the resume named.
const A_PERSONS_RESUME: &str = "Leave it to a person, who resumes the card, signed in from a browser, by an address of their own, where the program knows its public address: no token that this door reads is such a session, and a laptop's, the owner's own among them, is an agent's.";

/// The fix of a pause under a policy by which it would stop nothing, which only an earlier program kept.
const STOPS_NOTHING: &str = "Send `take` to the card to halt its work now: no turn runs on a card that a person holds, until `hand-back`. A pause works once the organisation is given a policy that declares the tag `paused` with a hold of turns, as each that this program takes does.";

/// Returns `refusal`, which `command` met, with a fix of its own where it is a resume's, of an agent whose own person is not the only one who paused the card, or a pause's under a policy by which it would stop nothing, and else with the fix that its code gives.
pub(crate) fn stopped(command: &Command, refusal: Box<Refusal>) -> Stop {
    match command {
        Command::Pause(_) | Command::Resume(_) => {}
        Command::Create(_)
        | Command::Edit(_)
        | Command::Move(_)
        | Command::Accept(_)
        | Command::Decline(_)
        | Command::Close(_)
        | Command::Reopen(_)
        | Command::Split(_)
        | Command::Take(_)
        | Command::HandBack(_)
        | Command::Assign(_)
        | Command::SetOwner(_)
        | Command::Comment(_)
        | Command::EditComment(_)
        | Command::WithdrawComment(_)
        | Command::Pass(_)
        | Command::Note(_)
        | Command::Tag(_)
        | Command::Untag(_)
        | Command::Link(_)
        | Command::Unlink(_)
        | Command::Attach(_)
        | Command::Ask(_)
        | Command::Answer(_)
        | Command::WithdrawAsk(_)
        | Command::ConfirmShown(_)
        | Command::Check(_)
        | Command::Waive(_)
        | Command::Proof(_)
        | Command::Consult(_)
        | Command::Handover(_) => return refusal.into(),
    }
    let code = refusal.code();
    if code == Code::PersonOnly {
        firstorder_http::Stop::of(*refusal, A_PERSONS_RESUME).into()
    } else if code == Code::NoSuchMove {
        firstorder_http::Stop::of(*refusal, STOPS_NOTHING).into()
    } else {
        refusal.into()
    }
}
