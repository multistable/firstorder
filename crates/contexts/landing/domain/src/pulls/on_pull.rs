// SPDX-License-Identifier: Apache-2.0
//! What stands on a pull: what the forge says at one moment of what an open pull has gathered since it was opened, in landing's words.
//!
//! It holds no word that anybody wrote, no title and no path: a word (on a pull) is known by its number, its account and its time, so that nothing that a stranger wrote goes further than the adapter that read it.

use wire::Time;
use wire::landing::{Account, Commit, StatusRun};

/// What stands on one open pull, as the forge says at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnPull {
    /// Its latest commit, which its runs were reported on.
    pub latest: Commit,
    /// The runs (of a named status) on its latest commit.
    pub runs: Runs,
    /// Whether it conflicts with its base.
    pub conflict: Conflict,
    /// The words (on a pull) that the forge told of, in no order that a rule relies on.
    pub words: Vec<Word>,
}

/// The runs (of a named status) on a pull's latest commit. A closed set: every one was read, or there are more than are read, and then none is said, since one that was not read may still run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Runs {
    /// Every one, none where none has reported.
    All(Vec<StatusRun>),
    /// More than are read.
    TooMany,
}

/// Whether a pull conflicts with its base. A closed set of three, since the forge works it out some time after the pull or its base changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    /// It does.
    Yes,
    /// It does not.
    No,
    /// The forge has not worked it out yet, or said what the program does not know.
    NotKnown,
}

/// A word (on a pull): one thing that an account wrote on it, and never what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    /// Its number at the forge.
    pub number: WordNumber,
    /// The account that gave it; none where the forge names none, or one that is neither a person's nor a bot's.
    pub by: Option<Account>,
    /// When it was given: a review when it was submitted, with all that it says of lines, and a comment (on a pull) when it was written.
    pub at: Time,
    /// What sort of word it is.
    pub wrote: Wrote,
}

/// The number that the forge gives a word (on a pull), or one comment of a thread, by which its address is written. The forge may give a review its number long before it is submitted, so a greater number is no later word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WordNumber(u64);

impl WordNumber {
    /// Returns the word that the forge numbers `number`.
    #[must_use]
    pub const fn numbered(number: u64) -> Self {
        Self(number)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// What sort of word (on a pull) one is. A closed set of two: a review, or a comment beside every review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrote {
    /// A review, whatever the forge calls one: an answer in a thread is given in a review of its own.
    Review {
        /// What it says of the pull as a whole.
        said: Reviewed,
        /// The newest comment that it holds in a thread, on a line of the change; none where it holds none.
        thread: Option<WordNumber>,
    },
    /// A comment (on a pull).
    Comment,
}

/// What a review says of a pull as a whole, now. A closed set: a review that was not submitted yet is none that stands on the pull.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reviewed {
    /// It may merge.
    Approved,
    /// It needs changes first.
    ChangesAsked,
    /// Neither: words alone.
    Words,
    /// What it said was taken back.
    TakenBack,
}
