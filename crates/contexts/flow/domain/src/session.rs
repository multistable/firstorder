// SPDX-License-Identifier: Apache-2.0
//! A card's sessions, as its run keeps them, each by its number: opened by the first turn that names it, marked by the start of its last turn, and read through as far as the ends of its turns that name a line (of the log) say. An answering turn works on a question of the card's and not on the card, so it opens a session and leaves it otherwise where it stood.

use std::collections::BTreeMap;

use wire::Open;
use wire::access::Kind;
use wire::board::Seq;
use wire::flow::{SessionNumber, TurnStarted};

use crate::turn::is_answering;

/// One session of a card, as its run keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// Its kind, as the turn that opened it named it.
    pub kind: Open<Kind>,
    /// The `seq` of the last line (of the log) that it is known to have read, or none where it is known to have read none.
    pub read_through: Option<Seq>,
    /// The `seq` of the start of its last turn that was no answering turn, which was begun on the lines (of the log) before it, or none where only answering turns ran in it, so that no turn has looked at the card in it.
    pub last_start: Option<Seq>,
}

impl Session {
    /// Returns the line (of the log) through which no news wakes the session: the later of its read through and its last start. None where no turn has looked at the card in it, which then owes its first.
    #[must_use]
    pub fn woken_through(&self) -> Option<Seq> {
        self.read_through.max(self.last_start)
    }
}

/// Returns `sessions` once a turn began as `started` says, by the line (of the log) `seq`: with the session that it names opened, of the kind that it names, where none of that number is open yet, and its last start at `seq`, but for an answering turn's, which is no session's last start.
pub(crate) fn opened(
    mut sessions: BTreeMap<SessionNumber, Session>,
    started: &TurnStarted,
    seq: Seq,
) -> BTreeMap<SessionNumber, Session> {
    let session = sessions.entry(started.session).or_insert_with(|| Session {
        kind: started.kind.clone(),
        read_through: None,
        last_start: None,
    });
    if !is_answering(&started.occasion) {
        session.last_start = Some(seq);
    }
    sessions
}

/// Returns `sessions` once a turn of `number` that was no answering turn ended, naming `seq` as the line (of the log) that the session read through: none leaves the session where it stood.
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
