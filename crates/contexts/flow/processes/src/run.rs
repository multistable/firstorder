// SPDX-License-Identifier: Apache-2.0
//! The engine's loop: a beat each renewal's period, until it is stopped, and what a person reads of it.

use std::future::Future;
use std::pin::pin;
use std::time::Duration;

use flow_application::{Engine, Failure, LeaseNumber};
use wire::board::CardId;

use crate::beat::{Beat, beat};

/// What the loop tells its caller, for a person to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// The engine holds the lease numbered as given, where it held none at the beat before: told once each time it takes the lease.
    Holds(LeaseNumber),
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
}

/// Beats for `engine` each `every`, until `stop` ends, and tells `tell` what a person reads of each beat. The first beat comes at once; a stop ends the loop after the beat in flight, and before the next. The engine gives no lease back: another engine claims one once it runs out.
pub async fn run<E: Engine>(
    engine: &E,
    every: Duration,
    stop: impl Future<Output = ()>,
    mut tell: impl FnMut(Told),
) {
    let mut stop = pin!(stop);
    let mut mine = None;
    let mut standing_by = false;
    loop {
        match beat(engine, mine).await {
            Ok(Beat::StandsBy) => {
                mine = None;
                if !standing_by {
                    standing_by = true;
                    tell(Told::StandsBy);
                }
            }
            Ok(Beat::Held {
                lease,
                followed: _,
                advanced,
            }) => {
                standing_by = false;
                if mine != Some(lease.number) {
                    tell(Told::Holds(lease.number));
                }
                mine = Some(lease.number);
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
            () = tokio::time::sleep(every) => {}
        }
    }
}
