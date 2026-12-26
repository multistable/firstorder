// SPDX-License-Identifier: Apache-2.0
//! One beat of the engine's loop: hold the lease, read which organisations have work, and in each of them in turn, within its portion of the beat, follow the log and advance each card that is due, read first where its pulls are due a read and the forge is not resting.

use std::num::NonZeroU16;

use flow_application::{
    Advanced, Engine, Failed, Failure, Following, InOrganisation, Lease, LeaseNumber, Look, Reading,
};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::CardId;

use crate::portion::{Portion, Rotation};

/// The most lines (of the log) that a beat follows, in every organisation together. The rest wait for the next beat, as the follow says that it left more.
pub const LINES_A_BEAT: NonZeroU16 = NonZeroU16::new(500).unwrap();

/// The most cards that a beat advances, in every organisation together, one step each, the earliest due first in each organisation, which bounds the work of one beat; the rest wait for the next beat. A beat that runs late keeps nothing once its lease is another's, but the platform's actor of an organisation where access kept none, which is then the same for every engine: each other unit in which it writes for an organisation is fenced for the lease.
pub const CARDS_A_BEAT: NonZeroU16 = NonZeroU16::new(50).unwrap();

/// The most cards whose pulls a beat reads, in every organisation together, each in one asking of the forge, which bounds how long the forge holds up one beat; a card due a read past its organisation's portion of them is advanced as it stands, and is due again at once, for the next beat. A beat of slow readings may outlast the lease, since each asking waits for the forge up to its own bound; once the lease is another's, it keeps no more than [`CARDS_A_BEAT`] says of a beat that runs late.
pub const READS_A_BEAT: NonZeroU16 = NonZeroU16::new(10).unwrap();

/// How long, in seconds, the engine asks the forge nothing after an asking that the forge itself failed, where the forge named no time when it takes questions again: the rest, which bounds how often a forge that is away is asked, once a minute at most.
pub const REST_SECONDS: u32 = 60;

/// Returns when the forge's rest ends, after an asking at `at` that it failed, `failed`: at the time that the forge named, where it named one after `at`, and else [`REST_SECONDS`] after `at`, so that a limit whose named time has already passed rests the forge as one that named none.
#[must_use]
pub fn rest_until(failed: Failed, at: Time) -> Time {
    match failed {
        Failed::Limited { until } if until > at => until,
        Failed::Limited { until: _ }
        | Failed::Refused
        | Failed::Unreachable
        | Failed::Unreadable => at.plus_seconds(REST_SECONDS),
    }
}

/// What one beat did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beat {
    /// Another engine's lease stands: this engine stands by, and did nothing more.
    StandsBy,
    /// The engine holds `lease`, and worked in each organisation that had a portion of the beat, in turn, as `worked` says.
    Held {
        /// The lease that the engine holds, renewed or claimed by the beat.
        lease: Lease,
        /// Each organisation whose portion began, in order, with what the engine did there, or the failure that ended its portion: the engine's parts there were not given, or the follow or the read of its cards due failed. A follow or an advance that finds the lease superseded ends the beat, so that no organisation follows it.
        worked: Vec<(OrganisationId, Result<Worked, Failure>)>,
    },
}

/// What the engine did in one organisation within its portion of a beat: it followed the log, as `followed` says, and advanced each card that was due, in order, as `advanced` says. A follow that found the lease superseded advances nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worked {
    /// What the follow did.
    pub followed: Following,
    /// Each card that the engine advanced, with what its advance answered, or its look where that failed: a failed advance keeps nothing, and the card is tried again at the next beat.
    pub advanced: Vec<(CardId, Result<Advanced, Failure>)>,
    /// The card whose reading the forge itself failed, and why, which began the forge's rest: at most one a beat, whatever its organisation, since the beat asks nothing more until the rest ends.
    pub rested: Option<(CardId, Failed)>,
}

/// Beats once for the engine whose lease is numbered `mine`, or that has none, with the forge resting until `rest`, where it rests, and the organisations taking their portions in the order of `rotation`: holds the lease, and keeps in `mine` the lease that the hold answers, or none, however the beat ends, and what `mine` held where the hold itself fails; where it holds one, reads which organisations have work, and divides the beat among them. In each in turn, within its portion, it follows the log, then advances each card due, one step each. Before each advance it looks at the card, and reads the pulls that are due a read, unless the forge rests by the look's time; a reading that the forge itself failed keeps in `rest` when the rest ends, as [`rest_until`] says, for every organisation, since they share one forge. A failed look or advance does not stop the others, and a failure that ends one organisation's portion does not stop the other organisations'. All the portions together hold at most [`LINES_A_BEAT`] lines, [`CARDS_A_BEAT`] cards and [`READS_A_BEAT`] cards' readings.
///
/// # Errors
///
/// The failure of the hold, or of the read of which organisations have work, as it is: the beat ends there, and the next beat tries again, for the lease that `mine` keeps.
pub async fn beat<E: Engine>(
    engine: &E,
    mine: &mut Option<LeaseNumber>,
    rest: &mut Option<Time>,
    rotation: &mut Rotation,
) -> Result<Beat, Failure> {
    let held = engine.hold(*mine).await?;
    *mine = held.map(|lease| lease.number);
    let Some(lease) = held else {
        return Ok(Beat::StandsBy);
    };
    let working = engine.organisations_with_work().await?;
    let mut worked = Vec::new();
    for (organisation, portion) in rotation.divide(&working) {
        rotation.takes(&organisation, portion);
        let did = work(engine, &organisation, lease.number, portion, rest).await;
        let superseded = did.as_ref().is_ok_and(Worked::superseded);
        worked.push((organisation, did));
        if superseded {
            break;
        }
    }
    Ok(Beat::Held { lease, worked })
}

impl Worked {
    /// Returns whether the engine found its lease another's: at the follow, or at the last advance.
    fn superseded(&self) -> bool {
        let last = self.advanced.last();
        self.followed == Following::Superseded
            || last.is_some_and(|(_, answer)| *answer == Ok(Advanced::Superseded))
    }
}

/// Works in `organisation` for the lease numbered `lease`, within `portion`: follows its log, then looks at each of its cards due, reads its pulls where they are due a read and the forge does not rest until `rest`, and advances it.
///
/// # Errors
///
/// The failure to give the engine's parts in the organisation, to follow or to read the cards due, as it is.
async fn work<E: Engine>(
    engine: &E,
    organisation: &OrganisationId,
    lease: LeaseNumber,
    portion: Portion,
    rest: &mut Option<Time>,
) -> Result<Worked, Failure> {
    let within = engine.in_organisation(organisation).await?;
    let followed = within.follow(lease, portion.lines).await?;
    let mut worked = Worked {
        followed,
        advanced: Vec::new(),
        rested: None,
    };
    let due = match followed {
        Following::Superseded => return Ok(worked),
        Following::Followed { lines: _, more: _ } => within.due(portion.cards).await?,
    };
    let mut reads = portion.reads;
    for card in due {
        let look = match within.look(card).await {
            Ok(look) => look,
            Err(failure) => {
                worked.advanced.push((card, Err(failure)));
                continue;
            }
        };
        let reading = if let Some(unread) = unread(&look, *rest, reads) {
            unread
        } else {
            reads -= 1;
            let read = within.read(&look.links).await;
            if let Some(failed) = read.failed() {
                *rest = Some(rest_until(failed, look.at));
                worked.rested = Some((card, failed));
            }
            Reading::Read(read)
        };
        let answer = within.advance(lease, card, &reading).await;
        worked.advanced.push((card, answer));
        if worked.superseded() {
            break;
        }
    }
    Ok(worked)
}

/// Returns the reading of a card that `look` found, where this beat does not read it: unread, to be read at once, where no link of it is due a read, or `reads`, what is left of its organisation's readings, are spent; unread until the end of the forge's rest, `rest`, where that is after the look's time. None where the beat reads it now.
fn unread(look: &Look, rest: Option<Time>, reads: u16) -> Option<Reading> {
    if look.links.is_empty() {
        return Some(Reading::Unread { until: None });
    }
    if let Some(end) = rest.filter(|end| look.at < *end) {
        return Some(Reading::Unread { until: Some(end) });
    }
    (reads == 0).then_some(Reading::Unread { until: None })
}
