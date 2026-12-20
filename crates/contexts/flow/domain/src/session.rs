// SPDX-License-Identifier: Apache-2.0
//! A card's sessions, as its run keeps them, each by its number: opened by the first turn that names it, and read through as far as the ends of its turns that name a line (of the log) say.

use std::collections::BTreeMap;

use wire::Open;
use wire::access::Kind;
use wire::board::Seq;
use wire::flow::{SessionNumber, TurnStarted};

/// One session of a card, as its run keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// Its kind, as the turn that opened it named it.
    pub kind: Open<Kind>,
    /// The `seq` of the last line (of the log) that it is known to have read, or none where it is known to have read none.
    pub read_through: Option<Seq>,
}

/// Returns `sessions` once a turn began as `started` says: with the session that it names opened, of the kind that it names, where none of that number is open yet.
pub(crate) fn opened(
    mut sessions: BTreeMap<SessionNumber, Session>,
    started: &TurnStarted,
) -> BTreeMap<SessionNumber, Session> {
    sessions.entry(started.session).or_insert_with(|| Session {
        kind: started.kind.clone(),
        read_through: None,
    });
    sessions
}

/// Returns `sessions` once a turn of `number` ended, naming `seq` as the line (of the log) that the session read through: none leaves the session where it stood.
pub(crate) fn read(
    mut sessions: BTreeMap<SessionNumber, Session>,
    number: SessionNumber,
    seq: Option<Seq>,
) -> BTreeMap<SessionNumber, Session> {
    if let Some(seq) = seq
        && let Some(session) = sessions.get_mut(&number)
    {
        session.read_through = Some(seq);
    }
    sessions
}
