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
pub const COMMANDS: &[Command] = &[DESCRIBE];

/// The program, described.
pub(crate) const DESCRIBE: Command = Command {
    words: "describe",
    says: "Say what the program is, and the parts that it is made of.",
    effect: Effect::Reads,
};
