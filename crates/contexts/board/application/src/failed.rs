// SPDX-License-Identifier: Apache-2.0
//! What a command is answered where the store failed: `busy` where the same command, sent again under its key, may pass, and `bug` where the program broke a bound of its own.

use board_ports::{Busy, Failure};
use wire::{Code, Refusal};

/// Returns the refusal that a failure of the store answers before [`finish`](board_ports::Store::finish), where nothing of the unit was kept: `busy` for a lock or a connection not given in time, for a policy's number that another writer kept first and for a connection gone, `bug` for a call out of the port's order, for what the store holds that breaks its shape, and for a race that the command met again after running once more.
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
        Failure::Corrupt(sentence) => Refusal::new(Code::Bug, &sentence),
    }
}

/// Returns the refusal that a failure of [`finish`](board_ports::Store::finish) answers: `busy` for a connection gone during it, or one that did not answer in time, which leaves it unknown whether the unit was kept, since the same command sent again under its key is answered as it was kept, or kept then, once; `bug` for a unit that the database refused to keep, which kept nothing, and for any failure that the port does not give there.
pub(crate) fn at_finish(failure: Failure) -> Refusal {
    match failure {
        Failure::Lost | Failure::Busy(_) => Refusal::new(
            Code::Busy,
            "The connection to the store went while the command was being kept, so it is not known whether it was. Send the same command again under its key: it is answered as it was kept, or kept now, once.",
        ),
        Failure::Raced | Failure::Misused(_) | Failure::Corrupt(_) => before_finish(failure),
    }
}
