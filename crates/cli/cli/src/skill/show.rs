// SPDX-License-Identifier: Apache-2.0
//! `skill show`: the skill that the program carries, whole, for an agent that reads it before it works, in a repository that holds none. The text is the program's own, so no server is asked.

use wire::{Effect, Envelope, Level, SkillShown};

use super::carried::{NAME, page};
use crate::answers::Answer;
use crate::commands::Command;
use crate::words::{Choice, Form, Given, Place, Places};

/// A skill that the program carries, whole.
pub(crate) const SKILL_SHOW: Command = Command {
    words: "skill show",
    says: "Give the text of the skill named after these words, a page that the program carries and that teaches an agent to work by it, as this version of the program writes it: byte for byte what `skill install` writes into a repository.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::One,
    examples: &["skill show using-the-board"],
    given: "and one skill",
    form: Form {
        places: Places::These(&[Place::one_of("skill", SKILL)]),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program.version, given)),
};

/// The skills that the program carries, the one.
const SKILL: Choice = Choice {
    valid: || vec![NAME.to_owned()],
};

/// Answers `skill show` with what its form read of the words after its own, which is the name of the one skill that the program carries: its page, as the program of `version` writes it.
fn answer(version: &str, given: &Given<'_>) -> Envelope<SkillShown> {
    let shown = SkillShown {
        name: NAME.to_owned(),
        version: version.to_owned(),
        text: page(version),
    };
    Envelope::answered(&SKILL_SHOW.line(), shown, Vec::new()).with_args(SKILL_SHOW.args(given))
}
