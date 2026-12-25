// SPDX-License-Identifier: Apache-2.0
//! Every command that the program takes, as data: the one list that its answers, what it takes and the census of its tests read. A command is one entry here and its leaf's file, which answers it from what its form read.

use std::io::{self, BufRead};

use wire::Saying;
use wire::landing::PullRef;

use crate::answers::{Answer, PROGRAM, Program};
use crate::card::{create, link, moves, roles, show};
use crate::words::{Choice, Either, Flag, Form, Given, Place, Places, Written};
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

impl Effect {
    /// Returns whether what a command of this effect does can be undone: one that reads changes nothing, one that writes is put back by a later command, and one that destroys by none. It is said by the effect alone, so that no command declares it apart from its effect.
    #[must_use]
    pub const fn reversible(self) -> bool {
        match self {
            Self::Reads | Self::Writes => true,
            Self::Destroys => false,
        }
    }
}

/// Who meets a command first, from one person on one machine to those who run the program: nothing of a higher level is needed at a lower one, nor shown before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Level 0: one person on one machine, who needs nothing but a request, and meets a card and what is done to it.
    Zero,
    /// Level 1: one person who works on a real repository, and meets the repository and its checks.
    One,
    /// Level 2: a team, which meets its members and how their work is shared.
    Two,
    /// Level 3: those who run the program and study it, who meet the policy and the program's own tools, and write everything as code.
    Three,
}

/// How a command is run: with the parts of the program, what its form read of the words after its own, the program's input and what writes a line that it says before its answer, it answers one line and the status to exit with. Only `serve` says before it answers; the sayer answers whether the line went out.
pub(crate) type Run = fn(
    &Program<'_>,
    &Given<'_>,
    &mut dyn BufRead,
    &mut dyn FnMut(&Saying) -> bool,
) -> io::Result<Answer>;

/// A command: what a caller types and reads of it, and its leaf, which answers from what the command's form read of the words after its own.
#[derive(Clone, Copy, Debug)]
pub struct Command {
    /// The words that a caller types after the program's name, parted by a space.
    pub words: &'static str,
    /// What running it does, in one sentence.
    pub says: &'static str,
    /// What it does to what it reaches; whether that can be undone follows from it, [`Effect::reversible`].
    pub effect: Effect,
    /// Whether it reaches outside the program's own: a system that another runs, as the forge, or a person. The program's own server, database and files are not outside.
    pub external: bool,
    /// Who meets it first.
    pub level: Level,
    /// One to three lines that run it, each the words that a caller types after the program's name, as a caller would type them: the census holds each to be a line of this command that the program takes.
    pub examples: &'static [&'static str],
    /// What it takes after its words, as the refusal of a line that names no command says it, after the command's words: each word by place by what it names, each flag that a line must give and each flag of its pair, or that it takes nothing, which the tests of this file hold to its form.
    pub(crate) given: &'static str,
    /// What it takes after its words, as the one reader of words reads them: the program takes a line that the form takes, and refuses any other before the command runs.
    pub(crate) form: Form,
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
    external: false,
    level: Level::Zero,
    examples: &["describe"],
    given: "and nothing after it",
    form: Form::NOTHING,
    run: |program, _, _, _| Answer::of(&describe::answer(program.version)),
};

/// The recorded cases, answered by the program's own rules.
pub(crate) const DEV_CASES: Command = Command {
    words: "dev cases",
    says: "Answer each recorded case of standard input, one a line, by the rule that it names, and give the answers in their order; refuse all where one line cannot be answered.",
    effect: Effect::Reads,
    external: false,
    level: Level::Three,
    examples: &["dev cases"],
    given: "and nothing after it",
    form: Form::NOTHING,
    run: |program, _, input, _| Answer::of(&cases::answer(program.rules, input)?),
};

/// A pull, written as the published language reads one, so that what the form holds a word to and what `dev read` reads cannot disagree.
pub(crate) const PULL: Written = Written {
    as_written: "owner/name#number",
    reads: |word| word.parse::<PullRef>().is_ok(),
};

/// The pulls named, as the forge holds them.
pub(crate) const DEV_READ: Command = Command {
    words: "dev read",
    says: "Ask the forge once for each pull named after these words, as `owner/name#number`, and for none after it refuses the token, says that it is limited, does not answer or answers in a form that cannot be read, and give each as found, or why it was not found, in the order named; the token in `FIRSTORDER_FORGE_TOKEN`, where it is set, says who asks.",
    effect: Effect::Reads,
    external: true,
    level: Level::Three,
    examples: &[
        "dev read example/widgets#12",
        "dev read example/widgets#12 example/widgets#13",
    ],
    given: "and one or more pulls written `owner/name#number`",
    form: Form {
        places: Places::OneOrMore(Place::written("pull", PULL)),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&read::answer(program.dev_read, given)),
};

/// The board's log replayed, and each card's fold compared with the card as kept. The host's replay names it by its words.
pub const DOCTOR_REPLAY: Command = Command {
    words: "doctor --replay",
    says: "Fold every card of the board from its lines, on the database that `--database` or `FIRSTORDER_DATABASE` names, and compare each with the card as kept, writing nothing; say how many cards it folded, how many lines it read and how many hold a line of a newer program, or refuse naming by id each card as kept that differs.",
    effect: Effect::Reads,
    external: false,
    level: Level::Three,
    examples: &[
        "doctor --replay",
        "doctor --replay --database postgresql://db.example/firstorder",
    ],
    given: "and at most `--database` with its address",
    form: Form {
        places: Places::These(&[]),
        flags: &[Flag::valued("--database")],
        either: None,
    },
    run: |program, given, _, _| {
        Answer::of(&doctor::answer(
            program.doctor_replay,
            program.database,
            given,
        ))
    },
};

/// The policy in a folder, read and judged.
pub(crate) const POLICY_CHECK: Command = Command {
    words: "policy check",
    says: "Read the policy in the folder named after these words, and refuse it with each problem that keeps it from holding, or say the files that it read; it is given no card, so it lists none.",
    effect: Effect::Reads,
    external: false,
    level: Level::Three,
    examples: &["policy check policy"],
    given: "and one folder",
    form: Form {
        places: Places::These(&[Place::path("folder")]),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&policy::answer(program.judgements, given)),
};

/// The API, served until a signal stops it. It is published so that the host's server can name it by its words, as the host's replay names `doctor --replay`.
pub const SERVE: Command = Command {
    words: "serve",
    says: "Bring the tables of the database that `--database` or `FIRSTORDER_DATABASE` names to the program's shape, take the policy in the folder of `--policy`, write the first token to the new file of `--first-token` where no owner holds a live one, serve the API on them and run the engine beside, saying on a line of its own once it serves where it listens, and on another each time its engine begins to stand by while another program's holds the lease, until a signal stops it, waiting 10 s at most for the requests that it is answering, and as long again for the engine's beat in flight, and say the address that it listened on and the policy's number. A signal that comes while it starts ends it, with no line.",
    effect: Effect::Writes,
    external: true,
    level: Level::Three,
    examples: &[
        "serve --policy policy",
        "serve --listen 127.0.0.1:0 --policy policy",
        "serve --policy policy --database postgresql://db.example/firstorder --first-token token",
    ],
    given: "and `--policy` with its folder",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::required("--policy"),
            Flag::valued("--database"),
            Flag::valued("--listen"),
            Flag::valued("--first-token"),
        ],
        either: None,
    },
    run: |program, given, _, say| {
        Answer::of(&serve::answer(
            program.database,
            program.serve,
            program.judgements,
            given,
            say,
        ))
    },
};

/// A new card, made on the server.
pub(crate) const CARD_CREATE: Command = Command {
    words: "card create",
    says: "Create a card titled as `--title` says, with the body of `--body` and on the board of `--board` where they are given, under the key of `--key` or a new one that it prints, and give what the create wrote.",
    effect: Effect::Writes,
    external: false,
    level: Level::Zero,
    examples: &[
        "card create --title Mend",
        "card create --title Mend --body Why --board ABC --key k1",
    ],
    given: "and `--title` with its title",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::required("--title"),
            Flag::valued("--body"),
            Flag::valued("--board"),
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&create::answer(program, given)),
};

/// A card, as the server answers it.
pub(crate) const CARD_SHOW: Command = Command {
    words: "card show",
    says: "Give the card named after these words, by its id or its key, as the server answers it.",
    effect: Effect::Reads,
    external: false,
    level: Level::Zero,
    examples: &["card show ABC-1"],
    given: "and one card",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&show::answer(program, given)),
};

/// The roles that a card may be moved to: each role of the published language, so that the choice and the move that reads its value cannot disagree.
const ROLE: Choice = Choice { valid: roles };

/// The role that `card move` moves a card to, its second word by place, held to the roles: the one statement of it, which the move's leaf reads too.
pub(crate) const MOVED_TO: Place = Place::one_of("role", ROLE);

/// A card moved to a role, on the server.
pub(crate) const CARD_MOVE: Command = Command {
    words: "card move",
    says: "Move the card named after these words, by its id or the card's key, to the role named after it, citing the comment of `--cites` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the move wrote.",
    effect: Effect::Writes,
    external: false,
    level: Level::Zero,
    examples: &[
        "card move ABC-1 working",
        "card move --key k1 ABC-1 done --cites 7",
    ],
    given: "and one card and a role",
    form: Form {
        places: Places::These(&[Place::any("card"), MOVED_TO]),
        flags: &[
            Flag::valued("--cites"),
            Flag::valued("--expect"),
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&moves::answer(program, given)),
};

/// What a link points at: another card, by `--card`, or a thing outside the board, by `--address`, of which a line gives one.
pub(crate) const LINK_TARGET: Either = Either {
    one: "--card",
    other: "--address",
};

/// A card linked to another card or to a thing outside the board, on the server.
pub(crate) const CARD_LINK: Command = Command {
    words: "card link",
    says: "Link the card named after these words, by its id or the card's key, to the card of `--card` or the address of `--address`, by a link of the kind of `--kind`, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the link wrote.",
    effect: Effect::Writes,
    external: false,
    level: Level::Zero,
    examples: &[
        "card link ABC-1 --kind pull --address example/widgets#12",
        "card link --kind duplicate --card 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f ABC-1",
    ],
    given: "and one card with `--kind` and `--card` or `--address`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::required("--kind"),
            Flag::valued("--card"),
            Flag::valued("--address"),
            Flag::valued("--expect"),
            Flag::valued("--key"),
        ],
        either: Some(LINK_TARGET),
    },
    run: |program, given, _, _| Answer::of(&link::answer(program, given)),
};

#[cfg(test)]
mod tests;
