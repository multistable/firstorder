// SPDX-License-Identifier: Apache-2.0
//! Every command that the program takes, as data: the one list that its answers and the census of its tests read.

/// What a command does to what it reaches. A command cannot be listed without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// It changes nothing.
    Reads,
    /// It changes something, and a later command can put it back.
    Writes,
    /// It changes something that no command can put back.
    Destroys,
}

/// A command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    /// The words that a caller types after the program's name, parted by a space.
    pub words: &'static str,
    /// What running it does, in one sentence.
    pub says: &'static str,
    /// What it does to what it reaches.
    pub effect: Effect,
}

/// Every command, in the order in which they are told.
pub const COMMANDS: &[Command] = &[DESCRIBE, DEV_CASES];

/// The program, described.
pub(crate) const DESCRIBE: Command = Command {
    words: "describe",
    says: "Say what the program is, and the parts that it is made of.",
    effect: Effect::Reads,
};

/// The recorded cases, answered by the program's own rules.
pub(crate) const DEV_CASES: Command = Command {
    words: "dev cases",
    says: "Answer each recorded case on standard input, one JSON line each, by the rule that it names; then print one last line, which is either the closing line, where the input ended, or a refusal, where a line could not be answered.",
    effect: Effect::Reads,
};
