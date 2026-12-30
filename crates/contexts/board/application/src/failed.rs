// SPDX-License-Identifier: Apache-2.0
//! What a command, a read, and a write of an object, is answered where the store failed: `busy` where the same, sent again, may pass, and `bug` where the program broke a bound of its own. A command is sent again under its key; a write has none, and its etag keeps it from being kept twice; and a read, which keeps nothing, is asked again as it is.

use board_ports::{Busy, Failure};
use wire::{Code, Refusal};

/// What a request does, so that whoever sent it is told in words that are true of it what they may send again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    /// It sends a command, under its key.
    Sending,
    /// It reads, and keeps nothing.
    Reading,
}

/// Returns the refusal that a failure of the store answers a request that does `doing`, met before anything of it was kept: a command's, as [`before_finish`] says, or a read's.
pub(crate) fn met(failure: Failure, doing: Doing) -> Box<Refusal> {
    Box::new(match doing {
        Doing::Sending => before_finish(failure),
        Doing::Reading => while_reading(failure),
    })
}

/// Returns the refusal that a failure of the store answers a read: `busy` for a connection not given in time and for one gone; `bug` as [`before_finish`] says.
fn while_reading(failure: Failure) -> Refusal {
    match failure {
        Failure::Busy(Busy::NotGiven | Busy::NumberTaken) | Failure::Lost => Refusal::new(
            Code::Busy,
            "The store was busy, or its connection went, before what was asked for was read. Ask for it again.",
        ),
        Failure::Raced | Failure::Misused(_) | Failure::Unread(_) | Failure::Corrupt(_) => {
            before_finish(failure)
        }
    }
}

/// Returns the refusal that a failure of the store answers before [`finish`](board_ports::Store::finish), where nothing of the unit was kept: `busy` for a lock or a connection not given in time, for a policy's number that another writer kept first and for a connection gone, `bug` for a call out of the port's order, for a line of the log that does not read, for what the store holds that breaks its shape, and for a race that the command met again after running once more.
pub(crate) fn before_finish(failure: Failure) -> Refusal {
    match failure {
        Failure::Busy(Busy::NotGiven) => Refusal::new(
            Code::Busy,
            "The store did not give a lock or a connection in time, and nothing of the command was kept. Send the same command again under its key.",
        ),
        Failure::Busy(Busy::NumberTaken) => Refusal::new(
            Code::Busy,
            "Another writer kept a policy first, under the number that this one was to take, and nothing of the command was kept. Send the same command again under its key.",
        ),
        Failure::Lost => Refusal::new(
            Code::Busy,
            "The connection to the store went before the command was kept, and nothing of it was. Send the same command again under its key.",
        ),
        Failure::Raced => Refusal::new(
            Code::Bug,
            "Another unit kept a card of the same id first, on another board, and again when the command ran once more, though a card of one id is kept once.",
        ),
        Failure::Misused(sentence) => Refusal::new(Code::Bug, sentence),
        Failure::Unread(sentence) | Failure::Corrupt(sentence) => {
            Refusal::new(Code::Bug, &sentence)
        }
    }
}

/// Returns the refusal that a failure of [`finish`](board_ports::Store::finish) answers: `busy` for a connection gone during it, or one that did not answer in time, which leaves it unknown whether the unit was kept, since the same command sent again under its key is answered as it was kept, or kept then, once; `bug` for a unit that the database refused to keep, which kept nothing, and for any failure that the port does not give there.
pub(crate) fn at_finish(failure: Failure) -> Refusal {
    match failure {
        Failure::Lost | Failure::Busy(_) => Refusal::new(
            Code::Busy,
            "The connection to the store went while the command was being kept, so it is not known whether it was. Send the same command again under its key: it is answered as it was kept, or kept now, once.",
        ),
        Failure::Raced | Failure::Misused(_) | Failure::Unread(_) | Failure::Corrupt(_) => {
            before_finish(failure)
        }
    }
}

/// Returns the refusal that a failure of the store answers a write of an object before [`finish`](board_ports::Store::finish), where nothing of it was kept: `busy` for a lock or a connection not given in time, for a policy's number that another writer kept first and for a connection gone; `bug` as [`before_finish`] says.
pub(crate) fn unwritten(failure: Failure) -> Refusal {
    match failure {
        Failure::Busy(Busy::NotGiven | Busy::NumberTaken) | Failure::Lost => Refusal::new(
            Code::Busy,
            "The store was busy, or its connection went, before the write was kept, and nothing of it was. Send the same write again.",
        ),
        Failure::Raced | Failure::Misused(_) | Failure::Unread(_) | Failure::Corrupt(_) => {
            before_finish(failure)
        }
    }
}

/// Returns the refusal that a failure of [`finish`](board_ports::Store::finish) answers a write of an object: `busy` for a connection gone during it, or one that did not answer in time, which leaves it unknown whether the write was kept; and as [`unwritten`] says for any other.
pub(crate) fn unwritten_at_finish(failure: Failure) -> Refusal {
    match failure {
        Failure::Lost | Failure::Busy(_) => Refusal::new(
            Code::Busy,
            "The connection to the store went while the write was being kept, so it is not known whether it was. Read the object again: it holds the write, or stands at the etag that the write was sent at, and then the same write may be sent again.",
        ),
        Failure::Raced | Failure::Misused(_) | Failure::Unread(_) | Failure::Corrupt(_) => {
            unwritten(failure)
        }
    }
}
