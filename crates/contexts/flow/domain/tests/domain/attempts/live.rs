// SPDX-License-Identifier: Apache-2.0
//! Law 81: an attempt is live while a pool has claimed it and nothing has asked it to go.

use firstorder_flow_domain::{Attempt, KeptAttempt, NotLive, live};
use wire::Time;
use wire::board::CardId;
use wire::flow::{AttemptNumber, AttemptRef, TurnNumber};

use crate::fixtures::at;

/// Returns an attempt of a card as the store keeps it, which is as `is` says, and stopped since `stopped`.
fn kept(is: Attempt, stopped: Option<Time>) -> KeptAttempt {
    KeptAttempt {
        attempt: AttemptRef {
            card: CardId::numbered(1),
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST,
        },
        is,
        heard: None,
        stopped,
        spent: None,
    }
}

/// An attempt is live once a pool claimed it, heard to run or not, and until a stop or the lapse of its claim asks it to go; and one that is not says why, a stop before a lapse.
///
/// Scenario: the store keeps nothing under an attempt's number; then an attempt that is offered, claimed, started, leaving with no stop, and leaving since a stop, which says the same whether its claim had lapsed before or not.
///
/// Expected behavior:
/// - nothing, and one that is only offered, is not live, as gone;
/// - a claimed one and a started one are live;
/// - a leaving one is not live: as lapsed with no stop, and as stopped with one.
#[test]
fn an_attempt_is_live_from_its_claim_until_it_is_asked_to_go() {
    let met = [
        live(None),
        live(Some(&kept(Attempt::Offered, None))),
        live(Some(&kept(Attempt::Claimed, None))),
        live(Some(&kept(Attempt::Started, None))),
        live(Some(&kept(Attempt::Leaving, None))),
        live(Some(&kept(Attempt::Leaving, Some(at(3))))),
    ];

    assert_eq!(
        met,
        [
            Err(NotLive::Gone),
            Err(NotLive::Gone),
            Ok(()),
            Ok(()),
            Err(NotLive::Lapsed),
            Err(NotLive::Stopped),
        ]
    );
}
