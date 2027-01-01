// SPDX-License-Identifier: Apache-2.0
//! What a command, a read, and a write of an object, is answered where the store failed: `busy` where the same, sent again, may pass, and `bug` where the program broke a bound of its own, by the failure's code alone, which is the refusal's `reason`: the sentence that the store gives a failure goes no further than here. A command is sent again under its key; a write has none, and its etag keeps it from being kept twice; and a read, which keeps nothing, is asked again as it is.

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

/// Returns the refusal that a failure of the store answers a read alone, as [`met`] returns it: of an object, of the whole policy, or of a page of a list.
pub(crate) fn read_failed(failure: Failure) -> Box<Refusal> {
    met(failure, Doing::Reading)
}

/// Returns the refusal that a failure of the store answers a read: `busy` for a connection not given in time and for one gone; `bug` as [`before_finish`] says.
fn while_reading(failure: Failure) -> Refusal {
    match failure {
        Failure::Busy(Busy::NotGiven | Busy::NumberTaken | Busy::Overtaken) | Failure::Lost => {
            Refusal::new(
                Code::Busy,
                "The store was busy, or its connection went, before what was asked for was read. Ask for it again.",
            )
        }
        Failure::Raced
        | Failure::Misused(_)
        | Failure::Unread(_)
        | Failure::Corrupt(_)
        | Failure::AnotherStore {
            code: _,
            sentence: _,
        } => before_finish(failure),
    }
}

/// Returns the refusal that a failure of the store answers before [`finish`](board_ports::Store::finish), where nothing of the unit was kept: `busy` for a lock or a connection not given in time, for a policy's number that another writer kept first, for a policy kept since the one that judged was read, and for a connection gone, `bug` for a call out of the port's order, for a line of the log that does not read, for what the store holds that breaks its shape, for a race that the command met again after running once more, and for what access's store failed with, which is told as access's, by its own code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the failure ends here, with the sentence that it holds, and its code alone goes on"
)]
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
        Failure::Busy(Busy::Overtaken) => Refusal::new(
            Code::Busy,
            "A policy was kept before what was asked was decided, so nothing of it was done. Send the same again: the policy kept last judges it.",
        ),
        Failure::Lost => Refusal::new(
            Code::Busy,
            "The connection to the store went before the command was kept, and nothing of it was. Send the same command again under its key.",
        ),
        Failure::Raced | Failure::Misused(_) | Failure::Unread(_) | Failure::Corrupt(_) => {
            Refusal::new(
                Code::Bug,
                "The board's store failed in a way that sending the same again does not mend, which the refusal's `reason` names.",
            )
            .with_reason(failure.code())
        }
        Failure::AnotherStore { code, sentence: _ } => Refusal::new(
            Code::Bug,
            "Access's store failed in a way that sending the same again does not mend, which the refusal's `reason` names.",
        )
        .with_reason(code),
    }
}

/// Returns the refusal that a failure of [`finish`](board_ports::Store::finish) answers: `busy` for a connection gone during it, or one that did not answer in time, which leaves it unknown whether the unit was kept, since the same command sent again under its key is answered as it was kept, or kept then, once; `bug` for a unit that the database refused to keep, which kept nothing, and for any failure that the port does not give there.
pub(crate) fn at_finish(failure: Failure) -> Refusal {
    match failure {
        Failure::Lost | Failure::Busy(_) => Refusal::new(
            Code::Busy,
            "The connection to the store went while the command was being kept, so it is not known whether it was. Send the same command again under its key: it is answered as it was kept, or kept now, once.",
        ),
        Failure::Raced
        | Failure::Misused(_)
        | Failure::Unread(_)
        | Failure::Corrupt(_)
        | Failure::AnotherStore {
            code: _,
            sentence: _,
        } => before_finish(failure),
    }
}

/// Returns the refusal that a failure of the store answers a write of an object before [`finish`](board_ports::Store::finish), where nothing of it was kept: `busy` for a store that was busy in any way, and for a connection gone; `bug` as [`before_finish`] says.
pub(crate) fn unwritten(failure: Failure) -> Refusal {
    match failure {
        Failure::Busy(Busy::NotGiven | Busy::NumberTaken | Busy::Overtaken) | Failure::Lost => {
            Refusal::new(
                Code::Busy,
                "The store was busy, or its connection went, before the write was kept, and nothing of it was. Send the same write again.",
            )
        }
        Failure::Raced
        | Failure::Misused(_)
        | Failure::Unread(_)
        | Failure::Corrupt(_)
        | Failure::AnotherStore {
            code: _,
            sentence: _,
        } => before_finish(failure),
    }
}

/// Returns the refusal that a failure of [`finish`](board_ports::Store::finish) answers a write of an object: `busy` for a connection gone during it, or one that did not answer in time, which leaves it unknown whether the write was kept; and as [`unwritten`] says for any other.
pub(crate) fn unwritten_at_finish(failure: Failure) -> Refusal {
    match failure {
        Failure::Lost | Failure::Busy(_) => Refusal::new(
            Code::Busy,
            "The connection to the store went while the write was being kept, so it is not known whether it was. Read the object again: it holds the write, or stands at the etag that the write was sent at, and then the same write may be sent again.",
        ),
        Failure::Raced
        | Failure::Misused(_)
        | Failure::Unread(_)
        | Failure::Corrupt(_)
        | Failure::AnotherStore {
            code: _,
            sentence: _,
        } => unwritten(failure),
    }
}
