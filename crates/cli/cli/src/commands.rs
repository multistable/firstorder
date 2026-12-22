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
pub const COMMANDS: &[Command] = &[DESCRIBE, DEV_CASES, DEV_READ, POLICY_CHECK, SERVE];

/// The program, described.
pub(crate) const DESCRIBE: Command = Command {
    words: "describe",
    says: "Say what the program is, and the parts that it is made of.",
    effect: Effect::Reads,
};

/// The recorded cases, answered by the program's own rules.
pub(crate) const DEV_CASES: Command = Command {
    words: "dev cases",
    says: "Answer each recorded case of standard input, one a line, by the rule that it names, and give the answers in their order; refuse all where one line cannot be answered.",
    effect: Effect::Reads,
};

/// The pulls named, as the forge holds them.
pub(crate) const DEV_READ: Command = Command {
    words: "dev read",
    says: "Ask the forge once for each pull named after these words, as `owner/name#number`, and for none after it says that it is limited, and give each as found, or why it was not found, in the order named; the token in `FIRSTORDER_FORGE_TOKEN`, where it is set, says who asks.",
    effect: Effect::Reads,
};

/// The policy in a folder, read and judged.
pub(crate) const POLICY_CHECK: Command = Command {
    words: "policy check",
    says: "Read the policy in the folder named after these words, and refuse it with each problem that keeps it from holding, or say the files that it read; it is given no card, so it lists none.",
    effect: Effect::Reads,
};

/// The API, served until a signal stops it.
pub(crate) const SERVE: Command = Command {
    words: "serve",
    says: "Bring the tables of the database that `--database` or `FIRSTORDER_DATABASE` names to the program's shape, take the policy in the folder of `--policy`, write the first token to the new file of `--first-token` where no owner holds a live one, serve the API on them and run the engine beside, saying on a line of its own once it serves where it listens, and on another each time its engine begins to stand by while another program's holds the lease, until a signal stops it, waiting 10 s at most for the requests that it is answering, and as long again for the engine's beat in flight, and say the address that it listened on and the policy's number. A signal that comes while it starts ends it, with no line.",
    effect: Effect::Writes,
};
