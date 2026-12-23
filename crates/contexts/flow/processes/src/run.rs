// SPDX-License-Identifier: Apache-2.0
//! The engine's loop: a beat each tick that it is handed, until it is stopped, and what a person reads of it.

use std::future::Future;
use std::pin::pin;

use flow_application::{Engine, Failed, Failure};
use wire::board::CardId;

use crate::beat::{Beat, beat};
use crate::ticks::Ticks;

/// What the loop tells its caller, for a person to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// Another engine's lease stands, and this one stands by: told once each time it begins to.
    StandsBy,
    /// The advance of the card failed, as given: told each time, and the card is tried again at the next beat.
    NotAdvanced {
        /// The card.
        card: CardId,
        /// The failure.
        failure: Failure,
    },
    /// The beat failed, as given, before it advanced any card: told each time, and the next beat tries again.
    Failed(Failure),
    /// The forge itself failed the reading of the card's pulls, as given, and the engine asks it nothing until its rest ends: told once a rest.
    NotRead {
        /// The card.
        card: CardId,
        /// Why the reading failed.
        failed: Failed,
    },
}

/// Beats for `engine` once each tick of `ticks`, until `stop` ends, and tells `tell` what a person reads of each beat. It beats at the first tick whenever the stop comes, so that an engine beats once, however soon its program is stopped; before each later beat it waits for the next tick, which a stop cuts short. A stop ends the loop after the beat in flight, and before the next. The engine gives no lease back: another engine claims one once it runs out.
pub async fn run<E: Engine>(
    engine: &E,
    ticks: &mut impl Ticks,
    stop: impl Future<Output = ()>,
    mut tell: impl FnMut(Told),
) {
    let mut stop = pin!(stop);
    let mut mine = None;
    let mut rest = None;
    let mut standing_by = false;
    ticks.tick().await;
    loop {
        match beat(engine, &mut mine, &mut rest).await {
            Ok(Beat::StandsBy) => {
                if !standing_by {
                    standing_by = true;
                    tell(Told::StandsBy);
                }
            }
            Ok(Beat::Held {
                lease: _,
                followed: _,
                advanced,
                rested,
            }) => {
                standing_by = false;
                if let Some((card, failed)) = rested {
                    tell(Told::NotRead { card, failed });
                }
                for (card, answer) in advanced {
                    if let Err(failure) = answer {
                        tell(Told::NotAdvanced { card, failure });
                    }
                }
            }
            Err(failure) => tell(Told::Failed(failure)),
        }
        tokio::select! {
            biased;
            () = &mut stop => return,
            () = ticks.tick() => {}
        }
    }
}
