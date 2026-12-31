// SPDX-License-Identifier: Apache-2.0
//! What to do about a pause or a resume of a card that was refused, where the fix that its code gives at every other command would send its caller wrong.

use firstorder_http::A_PERSONS_PAUSE;
use wire::board::Command;
use wire::{Code, Refusal};

use crate::answer::Stop;

#[cfg(test)]
mod tests;

/// The fix of a pause under a policy by which it would stop nothing, which only an earlier program kept.
const STOPS_NOTHING: &str = "Send `take` to the card to halt its work now: no turn runs on a card that a person holds, until `hand-back`. A pause works once the organisation is given a policy that declares the tag `paused` with a hold of turns, as each that this program takes does.";

/// Returns `refusal`, which `command` met, with a fix of its own where it is a pause's or a resume's, of a caller that is no person or under a policy by which a pause would stop nothing, and else with the fix that its code gives.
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
        | Command::Proof(_) => return refusal.into(),
    }
    let code = refusal.code();
    if code == Code::PersonOnly {
        firstorder_http::Stop::of(*refusal, A_PERSONS_PAUSE).into()
    } else if code == Code::NoSuchMove {
        firstorder_http::Stop::of(*refusal, STOPS_NOTHING).into()
    } else {
        refusal.into()
    }
}
