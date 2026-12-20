// SPDX-License-Identifier: Apache-2.0
//! A card's sessions, as its run keeps them: each opened by the first turn that names it, and read through as far as the last turn of it that ended says.

use wire::Open;
use wire::access::Kind;
use wire::board::Seq;
use wire::flow::{SessionNumber, TurnStarted};

/// One session of a card, as its run keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// The session.
    pub number: SessionNumber,
    /// Its kind, as the turn that opened it named it.
    pub kind: Open<Kind>,
    /// The `seq` of the last line that it is known to have read: none until a turn of it ends.
    pub read_through: Option<Seq>,
}

/// Returns `sessions` once a turn began as `started` says: with the session that it names opened last, of the kind that it names, where none of that number is open yet.
pub(crate) fn opened(mut sessions: Vec<Session>, started: &TurnStarted) -> Vec<Session> {
    if sessions
        .iter()
        .all(|session| session.number != started.session)
    {
        sessions.push(Session {
            number: started.session,
            kind: started.kind.clone(),
            read_through: None,
        });
    }
    sessions
}

/// Returns `sessions` once a turn of `number` ended, naming `seq` as the line that the session read through: none leaves the session where it stood.
pub(crate) fn read(
    mut sessions: Vec<Session>,
    number: SessionNumber,
    seq: Option<Seq>,
) -> Vec<Session> {
    if let Some(seq) = seq
        && let Some(session) = sessions.iter_mut().find(|session| session.number == number)
    {
        session.read_through = Some(seq);
    }
    sessions
}
