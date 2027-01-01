// SPDX-License-Identifier: Apache-2.0
//! Why a store did not do what it was asked.

use wire::board::BoardId;

/// Why a store did not do what it was asked, from a closed set: each case says what its caller does next. A unit that met one before [`Store::finish`](crate::Store::finish) wrote nothing; a connection lost during it leaves it unknown whether the unit was kept.
///
/// A failure that the database itself reports is read into the case that it is: a lock or a connection not given in time is [`Failure::Busy`], as is a policy's number that another writer kept first, a connection that went, or a new one whose login the database refuses, or to a database that is no longer there, is [`Failure::Lost`], a card of an id that another unit kept first is [`Failure::Raced`], and every other failure that the database reports is [`Failure::Corrupt`], with its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The store could not do it this time, for the reason that it holds. The caller may run the command again, in a new unit, where it may pass.
    Busy(Busy),
    /// The connection was lost, and with it the unit. Lost before [`Store::finish`](crate::Store::finish), the unit wrote nothing, and the caller may run the command again; lost during it, whether the unit was kept is unknown, so the caller does not run the command again by itself, and says that it does not know whether the command was kept.
    Lost,
    /// Another unit kept a card of the same id first, on another board. Two units of this port cannot race for anything else, since a card is created under its board's lock, and a policy is kept under the policy's, where a second unit waits and then reads what the first kept. It shows at the call that writes the new thing, never at [`Store::finish`](crate::Store::finish). The caller runs the command once more, and then finds what the other unit kept.
    Raced,
    /// The caller broke the port's order, or gave a line that has no canonical text, as the sentence says: a lock out of order, as the policy's after any other; the policy's, a key's, a board's or a card's lock after the time was read; a policy, or anything of an object, kept without the policy's lock, after a lock that comes after it, or after the time was read; a line on a card that the unit did not name by [`Store::lock`](crate::Store::lock), or on one that the store does not hold; or an arrival taken that the inbox does not hold or that a unit has taken. The caller refuses with `bug`.
    Misused(&'static str),
    /// A line of a kind and a shape that this program knows, which the call folds a card from or reads a fact from, does not read. The caller refuses with `bug`, as for [`Failure::Corrupt`], and says it in the same words, but for two who tell it apart: a page of the feed goes on without the card, since such a line stands until a person mends its row, where a failure of the database may pass, and is not gone past; and a read of a card tells whoever may not read the card nothing of the line, by the board that the failure holds. A replay meets none: it names each such line, and goes past it.
    Unread(Unread),
    /// What the store holds, or would write, breaks a bound of its shape, as the sentence says: a number past its bound, or a part of the store's shape that is missing; or the system gave no random bytes for a line's salt; or the database failed in a way that no other case names, and the sentence says its code. The caller refuses with `bug`.
    Corrupt(String),
    /// What the store of another context failed with, by that context's own code; never a failure that may pass, since busy and lost are the one database's. The caller refuses with `bug`.
    AnotherStore {
        /// The failure's code, a word of that context's.
        code: &'static str,
        /// What that store says of it, in a sentence.
        sentence: String,
    },
}

impl Failure {
    /// Returns the failure's code, a word that names its case, and nothing of the sentence that the case holds: what a line about the failure, or the refusal of whoever met it, says of it. A line of the log that does not read has the code of what the store holds and cannot read, and what another context's store failed with has that context's code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Busy(_) => "board_busy",
            Self::Lost => "board_lost",
            Self::Raced => "board_raced",
            Self::Misused(_) => "board_misused",
            Self::Unread(_) | Self::Corrupt(_) => "board_corrupt",
            Self::AnotherStore { code, sentence: _ } => code,
        }
    }

    /// Returns whether the same call, made again, may succeed: the store was busy, or was lost, and says nothing of what was asked. A race is none, since its caller runs the command once more itself.
    #[must_use]
    pub const fn may_pass(&self) -> bool {
        match self {
            Self::Busy(_) | Self::Lost => true,
            Self::Raced
            | Self::Misused(_)
            | Self::Unread(_)
            | Self::Corrupt(_)
            | Self::AnotherStore {
                code: _,
                sentence: _,
            } => false,
        }
    }
}

/// A line that does not read, as the call that it failed says of it: nothing that its row holds but which it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// The board of the card that the call folds, as the store keeps it beside the card's lines, by which a caller decides who is told of the card, as by the board of [`Read::Newer`](crate::Read::Newer). Absent where what the store keeps is no board's id, and where the call folds no card.
    pub board: Option<BoardId>,
    /// Which line it is, by its number and its kind, in a sentence.
    pub sentence: String,
}

/// Why a store was busy, from a closed set. The caller does the same after each, and says which it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    /// A lock or a connection was not given in time.
    NotGiven,
    /// The number that the unit's policy was to take is taken: another writer kept a policy of that number first. Only a writer that takes no lock of the policy can, as a program built without it; a new unit reads that policy as the last, and keeps its own after it.
    NumberTaken,
    /// A policy was kept after a use case had read the one that it judges by, and before its unit, so that the unit did nothing. No store fails so, the use case does; and, run again, it judges by the policy kept last.
    Overtaken,
}
