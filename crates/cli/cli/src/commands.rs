// SPDX-License-Identifier: Apache-2.0
//! Every command that the program takes, as data: the one list that its answers, what it takes and the census of its tests read. A command is one entry here and its leaf's file, which reads its words and answers it.

use std::ffi::OsString;
use std::io::{self, BufRead};

use wire::Saying;

use crate::answers::{Answer, PROGRAM, Program};
use crate::card::{create, link, moves, roles, show};
use crate::words::{Choice, Flag, Form, Place, Places};
use crate::{cases, describe, doctor, policy, read, serve};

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

/// How a command is run: with the parts of the program, the words after its own, the program's input and what writes a line that it says before its answer, it answers one line and the status to exit with. Only `serve` says before it answers; the sayer answers whether the line went out.
pub(crate) type Run = fn(
    &Program<'_>,
    &[OsString],
    &mut dyn BufRead,
    &mut dyn FnMut(&Saying) -> bool,
) -> io::Result<Answer>;

/// A command: what a caller types and reads of it, and its leaf, which reads the words after its own and answers.
#[derive(Clone, Copy, Debug)]
pub struct Command {
    /// The words that a caller types after the program's name, parted by a space.
    pub words: &'static str,
    /// What running it does, in one sentence.
    pub says: &'static str,
    /// What it does to what it reaches.
    pub effect: Effect,
    /// What it takes after its words, as the refusal of a line that names no command says it, after the command's words.
    pub(crate) given: &'static str,
    /// What it takes after its words, as the one reader of words reads them.
    pub(crate) form: Form,
    /// Whether it takes the words after its own, as its leaf reads them when it runs.
    pub(crate) takes: fn(&[OsString]) -> bool,
    /// Its run.
    pub(crate) run: Run,
}

impl Command {
    /// Returns the line that runs this command, the program's name and then its words, with nothing after them: the one way that its answer names it and a next action begins it.
    pub(crate) fn line(&self) -> String {
        format!("{PROGRAM} {}", self.words)
    }
}

/// Every command, in the order in which they are told. No two commands' words open one another, by whole words, so that a line names one command at most.
pub const COMMANDS: &[Command] = &[
    DESCRIBE,
    DEV_CASES,
    DEV_READ,
    DOCTOR_REPLAY,
    POLICY_CHECK,
    SERVE,
    CARD_CREATE,
    CARD_SHOW,
    CARD_MOVE,
    CARD_LINK,
];

/// The program, described.
pub(crate) const DESCRIBE: Command = Command {
    words: "describe",
    says: "Say what the program is, and the parts that it is made of.",
    effect: Effect::Reads,
    given: "and nothing after it",
    form: Form::NOTHING,
    takes: <[OsString]>::is_empty,
    run: |program, _, _, _| Answer::of(&describe::answer(program.version)),
};

/// The recorded cases, answered by the program's own rules.
pub(crate) const DEV_CASES: Command = Command {
    words: "dev cases",
    says: "Answer each recorded case of standard input, one a line, by the rule that it names, and give the answers in their order; refuse all where one line cannot be answered.",
    effect: Effect::Reads,
    given: "and nothing after it",
    form: Form::NOTHING,
    takes: <[OsString]>::is_empty,
    run: |program, _, input, _| Answer::of(&cases::answer(program.rules, input)?),
};

/// The pulls named, as the forge holds them.
pub(crate) const DEV_READ: Command = Command {
    words: "dev read",
    says: "Ask the forge once for each pull named after these words, as `owner/name#number`, and for none after it refuses the token, says that it is limited, does not answer or answers in a form that cannot be read, and give each as found, or why it was not found, in the order named; the token in `FIRSTORDER_FORGE_TOKEN`, where it is set, says who asks.",
    effect: Effect::Reads,
    given: "and one or more pulls written `owner/name#number`",
    form: Form {
        places: Places::OneOrMore(Place::any("pull")),
        flags: &[],
    },
    takes: |words| read::pulls(words).is_some(),
    run: |program, words, _, _| Answer::of(&read::answer(program.dev_read, words)),
};

/// The board's log replayed, and each card's fold compared with the card as kept.
pub(crate) const DOCTOR_REPLAY: Command = Command {
    words: "doctor --replay",
    says: "Fold every card of the board from its lines, on the database that `--database` or `FIRSTORDER_DATABASE` names, and compare each with the card as kept, writing nothing; say how many cards it folded, how many lines it read and how many hold a line of a newer program, or refuse naming by id each card as kept that differs.",
    effect: Effect::Reads,
    given: "and at most `--database` with its address",
    form: Form {
        places: Places::These(&[]),
        flags: &[Flag::valued("--database")],
    },
    takes: |words| doctor::words(words).is_some(),
    run: |program, words, _, _| {
        Answer::of(&doctor::answer(
            program.doctor_replay,
            program.database,
            words,
        ))
    },
};

/// The policy in a folder, read and judged.
pub(crate) const POLICY_CHECK: Command = Command {
    words: "policy check",
    says: "Read the policy in the folder named after these words, and refuse it with each problem that keeps it from holding, or say the files that it read; it is given no card, so it lists none.",
    effect: Effect::Reads,
    given: "and one folder",
    form: Form {
        places: Places::These(&[Place::path("folder")]),
        flags: &[],
    },
    takes: |words| policy::folder(words).is_some(),
    run: |program, words, _, _| Answer::of(&policy::answer(program.judgements, words)),
};

/// The API, served until a signal stops it.
pub(crate) const SERVE: Command = Command {
    words: "serve",
    says: "Bring the tables of the database that `--database` or `FIRSTORDER_DATABASE` names to the program's shape, take the policy in the folder of `--policy`, write the first token to the new file of `--first-token` where no owner holds a live one, serve the API on them and run the engine beside, saying on a line of its own once it serves where it listens, and on another each time its engine begins to stand by while another program's holds the lease, until a signal stops it, waiting 10 s at most for the requests that it is answering, and as long again for the engine's beat in flight, and say the address that it listened on and the policy's number. A signal that comes while it starts ends it, with no line.",
    effect: Effect::Writes,
    given: "and `--policy` with its folder",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::valued("--policy"),
            Flag::valued("--database"),
            Flag::valued("--listen"),
            Flag::valued("--first-token"),
        ],
    },
    takes: |words| serve::words(words).is_some(),
    run: |program, words, _, say| {
        Answer::of(&serve::answer(
            program.database,
            program.serve,
            program.judgements,
            words,
            say,
        ))
    },
};

/// A new card, made on the server.
pub(crate) const CARD_CREATE: Command = Command {
    words: "card create",
    says: "Create a card titled as `--title` says, with the body of `--body` and on the board of `--board` where they are given, under the key of `--key` or a new one that it prints, and give what the create wrote.",
    effect: Effect::Writes,
    given: "and `--title` with its title",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::valued("--title"),
            Flag::valued("--body"),
            Flag::valued("--board"),
            Flag::valued("--key"),
        ],
    },
    takes: |words| create::words(words).is_some(),
    run: |program, words, _, _| Answer::of(&create::answer(program, words)),
};

/// A card, as the server answers it.
pub(crate) const CARD_SHOW: Command = Command {
    words: "card show",
    says: "Give the card named after these words, by its id or its key, as the server answers it.",
    effect: Effect::Reads,
    given: "and one card",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[],
    },
    takes: |words| show::card(words).is_some(),
    run: |program, words, _, _| Answer::of(&show::answer(program, words)),
};

/// The roles that a card may be moved to: each role of the published language, so that the choice and the move that reads its value cannot disagree.
const ROLE: Choice = Choice { valid: roles };

/// A card moved to a role, on the server.
pub(crate) const CARD_MOVE: Command = Command {
    words: "card move",
    says: "Move the card named after these words, by its id or the card's key, to the role named after it, citing the comment of `--cites` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the move wrote.",
    effect: Effect::Writes,
    given: "and one card and a role",
    form: Form {
        places: Places::These(&[Place::any("card"), Place::one_of("role", ROLE)]),
        flags: &[
            Flag::valued("--cites"),
            Flag::valued("--expect"),
            Flag::valued("--key"),
        ],
    },
    takes: |words| moves::words(words).is_some(),
    run: |program, words, _, _| Answer::of(&moves::answer(program, words)),
};

/// A card linked to another card or to a thing outside the board, on the server.
pub(crate) const CARD_LINK: Command = Command {
    words: "card link",
    says: "Link the card named after these words, by its id or the card's key, to the card of `--card` or the address of `--address`, by a link of the kind of `--kind`, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the link wrote.",
    effect: Effect::Writes,
    given: "and one card with `--kind` and `--card` or `--address`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--kind"),
            Flag::valued("--card"),
            Flag::valued("--address"),
            Flag::valued("--expect"),
            Flag::valued("--key"),
        ],
    },
    takes: |words| link::words(words).is_some(),
    run: |program, words, _, _| Answer::of(&link::answer(program, words)),
};
