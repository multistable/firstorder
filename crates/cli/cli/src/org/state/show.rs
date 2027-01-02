// SPDX-License-Identifier: Apache-2.0
//! `org show`: how an organisation stands, as the server answers it.

use client::{Client, Read};
use wire::flow::OrganisationState;
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, ended};
use crate::commands::Command;
use crate::words::{Form, Given};

/// How the caller's organisation stands.
pub(crate) const ORG_SHOW: Command = Command {
    words: "org show",
    says: "Show how your organisation stands, the one that your token is of: whether it is paused, since when, by whom and why, and how many turns are still to stop; whether its policy names a repository; and whether a turn was ever begun. Each person whom the policy lists reads it, but a guest.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Two,
    examples: &["org show"],
    given: "and nothing after it",
    form: Form::NOTHING,
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `org show`, whose form takes nothing after its words: how the organisation stands, as the server wrote it, with nothing to run next; or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<OrganisationState>> {
    let state = Client::new(program.transport).state();
    ended(&ORG_SHOW, given, state, |_| None)
}
