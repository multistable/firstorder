// SPDX-License-Identifier: Apache-2.0
//! The form that a launcher and the supervisor of an attempt share: the name that a supervisor is started under, the files of an attempt's folder, the words that a launcher writes, what a supervisor answers as it starts, and how it writes how a program ended.
//!
//! An attempt can outlive the release that started it, so a launcher of a later release reads what a supervisor of this one wrote, and writes what it reads. **What stands here changes only so that each still reads the other:** a file, a word or an ending is added, and none is renamed or taken away.
//!
//! The folder of an attempt holds:
//!
//! - [`WORK`], the folder that the program works in. The launcher puts the work order there, [`ORDER`], the attempt token, [`TOKEN`], and, where the claim says it, when the claim was handed out, [`CLAIMED`]; the scripted turn reads the three by these names, which its crate writes again. Nothing else of the attempt's folder is the program's.
//! - [`OUT`], what the program prints. The launcher locks it before the attempt's folder can be seen, and the supervisor and the program hold it open: so it is locked for as long as anything of the attempt that holds it runs.
//! - [`WORDS`], a named pipe, which the supervisor reads by the line. A line that is a [`Word`] asks for what the word says, and any other line asks for nothing.
//! - [`BEGAN`], an empty file, which the supervisor makes just before it starts the program.
//! - [`ENDED`], how the program ended, one line that says an [`Ending`]. The supervisor writes it beside, as [`UNSAID`], and renames it, so it is there whole or not at all.
//!
//! A supervisor is started under the name [`SUPERVISOR`], with the path of the attempt's folder, the program and the program's arguments as its own arguments, the program's environment as its own, `OUT` as its standard error, and a pipe as its standard output. It answers there once, in one write: [`STARTED`], once the program runs, or why it does not.

use std::fmt::{self, Display, Formatter};

/// The name that the built program is started under, as the first of its words, to be the supervisor of an attempt and no command.
pub const SUPERVISOR: &str = "firstorder-attempt-supervisor";

/// The folder that the program works in.
pub(super) const WORK: &str = "work";
/// The work order as it came, in [`WORK`].
pub(super) const ORDER: &str = "order";
/// The attempt token, in [`WORK`].
pub(super) const TOKEN: &str = "token";
/// When the claim was handed out, in [`WORK`], as the claim writes it. It is not there where the claim does not say it.
pub(super) const CLAIMED: &str = "claimed";
/// What the program prints, whose lock says that something of the attempt runs.
pub(super) const OUT: &str = "out";
/// The named pipe of the words.
pub(super) const WORDS: &str = "words";
/// The sign that the program began.
pub(super) const BEGAN: &str = "began";
/// How the program ended.
pub(super) const ENDED: &str = "ended";
/// How the program ended, before it is whole.
pub(super) const UNSAID: &str = "ended.new";

/// The supervisor's answer where the program runs.
pub(super) const STARTED: &str = "started\n";

/// The most bytes of a line that says an ending, which a longer file does not.
pub(super) const LONGEST: u64 = 32;

/// What a launcher asks of a supervisor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Word {
    /// That the program's group is asked to end.
    Term,
    /// That the program's group is ended.
    Kill,
}

impl Word {
    /// Returns the word as it is written.
    pub(super) const fn text(self) -> &'static str {
        match self {
            Self::Term => "term",
            Self::Kill => "kill",
        }
    }

    /// Returns the word that `line` is, or nothing where it is none.
    pub(super) fn read(line: &[u8]) -> Option<Self> {
        let line = line.strip_suffix(b"\n")?;
        [Self::Term, Self::Kill]
            .into_iter()
            .find(|word| word.text().as_bytes() == line)
    }
}

/// How an attempt's program ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// It exited with this status.
    Exited(u8),
    /// The signal of this number ended it.
    Signalled(u8),
}

impl Ending {
    /// Returns the ending that `line` says, or nothing where it says none.
    pub(super) fn read(line: &str) -> Option<Self> {
        let (how, number) = line.strip_suffix('\n')?.split_once(' ')?;
        let number = number.parse().ok()?;
        match how {
            "exited" => Some(Self::Exited(number)),
            "signalled" => Some(Self::Signalled(number)),
            _ => None,
        }
    }
}

impl Display for Ending {
    /// Writes the ending as the line that says it.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exited(status) => writeln!(formatter, "exited {status}"),
            Self::Signalled(number) => writeln!(formatter, "signalled {number}"),
        }
    }
}
