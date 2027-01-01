// SPDX-License-Identifier: Apache-2.0
//! The lines about an organisation that a context above gives, over a unit that it opened: a closed set, so that no line of the board's own can be given so.

use board_ports::{Failure, Line, Store};
use wire::access::Caller;
use wire::board::Seq;
use wire::flow::{OrgPaused, OrgResumed};
use wire::log::Event;

use crate::judging::Judging;

/// A line about the organisation, which names no card, by what it says. When one is owed is flow's to say: the board writes each as it is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OrganisationLine {
    /// The organisation was paused: `org.paused`.
    Paused(OrgPaused),
    /// It was resumed: `org.resumed`.
    Resumed(OrgResumed),
}

impl OrganisationLine {
    /// Returns what the line writes.
    fn event(self) -> Event {
        match self {
            Self::Paused(paused) => Event::OrgPaused(paused),
            Self::Resumed(resumed) => Event::OrgResumed(resumed),
        }
    }
}

/// Appends `line` in `unit`, a unit that its caller opened, as the act of `caller`, through their door and under the policy of `judging`, and hands the unit back with the line's number in the log. Nothing decides it here: that `caller` may do what the line says is for whoever gives it to have asked. It names no card and no line that led to it.
///
/// Whoever calls it takes their own locks first, since it reads the unit's time and then locks the head of the log.
///
/// # Errors
///
/// The store's failure, as each call of the port says it; [`Failure::Corrupt`] where the store does not answer the one line that it was given.
pub async fn tell_of_organisation<S: Store>(
    store: &S,
    unit: S::Unit,
    judging: &Judging,
    caller: &Caller,
    line: OrganisationLine,
) -> Result<(S::Unit, Seq), Failure> {
    let (unit, _) = store.now(unit).await?;
    let line = Line {
        card: None,
        event: line.event(),
        actor: *caller.actor(),
        via: caller.via(),
        policy: judging.policy,
        cause: None,
    };
    let (unit, kept) = store.append(unit, &[line]).await?;
    let [entry] = kept.as_slice() else {
        return Err(Failure::Corrupt(
            "The store was given one line and answered another number of them.".to_owned(),
        ));
    };
    Ok((unit, entry.seq))
}
