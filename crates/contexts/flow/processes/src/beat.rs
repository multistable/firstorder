// SPDX-License-Identifier: Apache-2.0
//! One beat of the engine's loop: hold the lease, follow the log, and advance each card that is due.

use std::num::NonZeroU16;

use flow_application::{Advanced, Engine, Failure, Following, Lease, LeaseNumber};
use wire::board::CardId;

/// The most lines (of the log) that a beat follows. The rest wait for the next beat, as the follow says that it left more.
pub const LINES_A_BEAT: NonZeroU16 = NonZeroU16::new(500).unwrap();

/// The most cards that a beat advances, one step each, the earliest due first; the rest wait for the next beat. Each advance is one unit of a few statements on one card, so that this many end well within the renewal's period; and a beat that runs late writes nothing once its lease is another's, since each of its units is fenced for the lease.
pub const CARDS_A_BEAT: NonZeroU16 = NonZeroU16::new(50).unwrap();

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
        /// Each card that the beat advanced, with what its advance answered: a failed advance keeps nothing, and the card is tried again at the next beat.
        advanced: Vec<(CardId, Result<Advanced, Failure>)>,
    },
}

/// Beats once for the engine whose lease is numbered `mine`, or that has none: holds the lease, and keeps in `mine` the lease that the hold answers, or none, however the beat ends; where it holds one, follows the log, at most [`LINES_A_BEAT`] lines, then advances each card due, at most [`CARDS_A_BEAT`], one step each. A failed advance does not stop the others.
///
/// # Errors
///
/// The failure of the hold, of the follow or of the read of the cards due, as it is: the beat ends there, and the next beat tries again, for the lease that `mine` keeps.
pub async fn beat<E: Engine>(engine: &E, mine: &mut Option<LeaseNumber>) -> Result<Beat, Failure> {
    let held = engine.hold(*mine).await?;
    *mine = held.map(|lease| lease.number);
    let Some(lease) = held else {
        return Ok(Beat::StandsBy);
    };
    let followed = engine.follow(lease.number, LINES_A_BEAT).await?;
    let mut advanced = Vec::new();
    match followed {
        Following::Superseded => {}
        Following::Followed { lines: _, more: _ } => {
            for card in engine.due(CARDS_A_BEAT).await? {
                let answer = engine.advance(lease.number, card).await;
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
    })
}
