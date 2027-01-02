// SPDX-License-Identifier: Apache-2.0
//! What is told (of an attempt) beside why its card waits: which attempt runs and where it is, what its turn host reported, and when it is silent (of an attempt). It is told from what is known of the card at that same moment. The sentence goes by when the claim was last heard of, which a call of the pool moves too, and the silence by the turn host's reports alone, so a turn that is told to be at work may be silent.

use wire::Time;
use wire::access::Kind;
use wire::flow::AttemptRef;

use super::Known;
use crate::attempt::Attempt;
use crate::pool::silent_at;
use crate::situation::Reported;

/// What is told (of an attempt) of the one that a card's turn runs as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    /// Which it is.
    pub attempt: AttemptRef,
    /// Where it is.
    pub is: Attempt,
    /// The kind of its turn's session, by which it is judged who is shown what the turn does. None where the program does not know it.
    pub kind: Option<Kind>,
    /// What its turn host reported. None where nothing that counts as heard was.
    pub reported: Option<Reported>,
    /// When it is silent (of an attempt), unless a report comes before then. None where none has come.
    pub silent_at: Option<Time>,
}

/// Returns what is told (of an attempt) of the turn that runs on the card that is `known`: none where no turn runs, and where the store keeps no attempt of the number that the card's log says.
#[must_use]
pub fn told(known: &Known<'_>) -> Option<Told> {
    let kept = known.kept()?;
    let reported = known.unlogged.reported.clone();
    Some(Told {
        attempt: kept.attempt,
        is: kept.is,
        kind: known.kind_at_work(),
        silent_at: reported.as_ref().map(|reported| silent_at(reported.at)),
        reported,
    })
}
