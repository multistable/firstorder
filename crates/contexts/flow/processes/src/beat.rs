// SPDX-License-Identifier: Apache-2.0
//! One beat of the engine's loop: hold the lease, follow the log, and advance each card that is due, read first where its pulls are due a read and the forge is not resting.

use std::num::NonZeroU16;

use flow_application::{
    Advanced, Engine, Failed, Failure, Following, Lease, LeaseNumber, Look, Reading,
};
use wire::Time;
use wire::board::CardId;

/// The most lines (of the log) that a beat follows. The rest wait for the next beat, as the follow says that it left more.
pub const LINES_A_BEAT: NonZeroU16 = NonZeroU16::new(500).unwrap();

/// The most cards that a beat advances, one step each, the earliest due first, which bounds the work of one beat; the rest wait for the next beat. A beat that runs late writes nothing once its lease is another's, since each of its units is fenced for the lease.
pub const CARDS_A_BEAT: NonZeroU16 = NonZeroU16::new(50).unwrap();

/// The most cards whose pulls a beat reads, each in one asking of the forge, which bounds how long the forge holds up one beat; a card due a read past them is advanced as it stands, and is due again at once, for the next beat. A beat of slow readings may outlast the lease, since each asking waits for the forge up to its own bound; what it writes then is kept by no unit, since each is fenced for the lease.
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
    /// The engine holds `lease`: it followed the log, as `followed` says, and advanced each card that was due, in order, as `advanced` says. A follow that found the lease superseded advances nothing, and an advance that finds it so ends the beat.
    Held {
        /// The lease that the engine holds, renewed or claimed by the beat.
        lease: Lease,
        /// What the follow did.
        followed: Following,
        /// Each card that the beat advanced, with what its advance answered, or its look where that failed: a failed advance keeps nothing, and the card is tried again at the next beat.
        advanced: Vec<(CardId, Result<Advanced, Failure>)>,
        /// The card whose reading the forge itself failed, and why, which began the forge's rest: at most one a beat, since the beat asks nothing more until the rest ends.
        rested: Option<(CardId, Failed)>,
    },
}

/// Beats once for the engine whose lease is numbered `mine`, or that has none, with the forge resting until `rest`, where it rests: holds the lease, and keeps in `mine` the lease that the hold answers, or none, however the beat ends, and what `mine` held where the hold itself fails; where it holds one, follows the log, at most [`LINES_A_BEAT`] lines, then advances each card due, at most [`CARDS_A_BEAT`], one step each. Before each advance it looks at the card, and reads the pulls that are due a read, at most [`READS_A_BEAT`] cards' a beat, unless the forge rests by the look's time; a reading that the forge itself failed keeps in `rest` when the rest ends, as [`rest_until`] says. A failed look or advance does not stop the others.
///
/// # Errors
///
/// The failure of the hold, of the follow or of the read of the cards due, as it is: the beat ends there, and the next beat tries again, for the lease that `mine` keeps.
pub async fn beat<E: Engine>(
    engine: &E,
    mine: &mut Option<LeaseNumber>,
    rest: &mut Option<Time>,
) -> Result<Beat, Failure> {
    let held = engine.hold(*mine).await?;
    *mine = held.map(|lease| lease.number);
    let Some(lease) = held else {
        return Ok(Beat::StandsBy);
    };
    let followed = engine.follow(lease.number, LINES_A_BEAT).await?;
    let mut advanced = Vec::new();
    let mut reads = READS_A_BEAT.get();
    let mut rested = None;
    match followed {
        Following::Superseded => {}
        Following::Followed { lines: _, more: _ } => {
            for card in engine.due(CARDS_A_BEAT).await? {
                let look = match engine.look(card).await {
                    Ok(look) => look,
                    Err(failure) => {
                        advanced.push((card, Err(failure)));
                        continue;
                    }
                };
                let reading = if let Some(unread) = unread(&look, *rest, reads) {
                    unread
                } else {
                    reads -= 1;
                    let read = engine.read(&look.links).await;
                    if let Some(failed) = read.failed() {
                        *rest = Some(rest_until(failed, look.at));
                        rested = Some((card, failed));
                    }
                    Reading::Read(read)
                };
                let answer = engine.advance(lease.number, card, &reading).await;
                let superseded = answer == Ok(Advanced::Superseded);
                advanced.push((card, answer));
                if superseded {
                    break;
                }
            }
        }
    }
    Ok(Beat::Held {
        lease,
        followed,
        advanced,
        rested,
    })
}

/// Returns the reading of a card that `look` found, where this beat does not read it: unread, to be read at once, where no link of it is due a read, or `reads`, the beat's reads left, are spent; unread until the end of the forge's rest, `rest`, where that is after the look's time. None where the beat reads it now.
fn unread(look: &Look, rest: Option<Time>, reads: u16) -> Option<Reading> {
    if look.links.is_empty() {
        return Some(Reading::Unread { until: None });
    }
    if let Some(end) = rest.filter(|end| look.at < *end) {
        return Some(Reading::Unread { until: Some(end) });
    }
    (reads == 0).then_some(Reading::Unread { until: None })
}
