// SPDX-License-Identifier: Apache-2.0
//! `policy show`: the policy that an organisation runs by, whole, as the server answers it.

use client::{Client, Read, Stop};
use wire::policy::PolicyWhole;
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program};
use crate::commands::Command;
use crate::describe::offered;
use crate::words::{Form, Given};

/// The policy in force, whole. Its level is `policy check`'s: who owns an organisation's policy reads it first.
pub(crate) const POLICY_SHOW: Command = Command {
    words: "policy show",
    says: "Show the policy in force, what the organisation runs by, whole: its number, and the text of each of its files as it was written, comments among it; it gives every file, or none to whoever lacks one of the permissions `policy.read`, `member.read`, `repository.read` and `settings.read` at the organisation.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Three,
    examples: &["policy show"],
    given: "and nothing after it",
    form: Form::NOTHING,
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `policy show`, whose form takes nothing after its words: the policy as the server wrote it, with nothing to run next; or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<PolicyWhole>> {
    match Client::new(program.transport).policy() {
        Ok(policy) => Envelope::answered(&POLICY_SHOW.line(), policy, Vec::new()),
        Err(stop) => {
            let Stop { refusal, fix } = *stop;
            let next = offered(&refusal, Some(POLICY_SHOW.again(given)));
            Envelope::passed(&POLICY_SHOW.line(), refusal, fix, next)
        }
    }
}
