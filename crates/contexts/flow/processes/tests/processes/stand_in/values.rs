// SPDX-License-Identifier: Apache-2.0
//! The values that the loop's tests script the stand-in with and read of a beat: the ids of organisations and cards, the lease, the tests' instants, a pull found open, and what the engine did in each organisation.

use std::num::NonZeroU64;

use firstorder_flow_processes::{Beat, NotAdvanced, Worked};
use flow_application::testing::found;
use flow_application::{Failing, Failure, Lease, LeaseNumber};
use serde_json::json;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::CardId;
use wire::landing::{PullFound, PullState};

/// Returns the organisation's id `text`.
pub(crate) fn organisation(text: &str) -> OrganisationId {
    text.parse().unwrap()
}

/// Returns the id of the organisation that has work where a test names none.
pub(crate) fn acme() -> OrganisationId {
    organisation("acme")
}

/// Returns what the engine did in each organisation, in order, in the beat that answered `beaten`.
pub(crate) fn each(
    beaten: Result<Beat, Failure>,
) -> Vec<(OrganisationId, Result<Worked, Failure>)> {
    match beaten {
        Ok(Beat::Held {
            lease: _,
            worked,
            unrenewed: _,
        }) => worked,
        Ok(Beat::StandsBy) => panic!("the engine stood by"),
        Err(failure) => panic!("the beat failed: {failure:?}"),
    }
}

/// Returns what the engine did in the one organisation that had a portion of the beat that answered `beaten`.
pub(crate) fn worked(beaten: Result<Beat, Failure>) -> Worked {
    let [(_, did)] = <[_; 1]>::try_from(each(beaten)).unwrap();
    did.unwrap()
}

/// Returns why a card was not advanced, `failure`, kept as failing since the tests' first instant, as the stand-in keeps it where a test scripts nothing else.
pub(crate) fn not_advanced(failure: Failure) -> NotAdvanced {
    NotAdvanced {
        failure,
        kept: Ok(Failing::Since(at(0))),
    }
}

/// Returns the lease numbered `n`.
pub(crate) fn lease(n: u64) -> Lease {
    let until: Time = serde_json::from_value(json!("2027-01-01T00:00:45Z")).unwrap();
    Lease {
        number: LeaseNumber::new(NonZeroU64::new(n).unwrap()),
        until,
    }
}

/// Returns the instant `seconds` after the tests' first: the start of 2027.
pub(crate) fn at(seconds: u32) -> Time {
    let first: Time = serde_json::from_value(json!("2027-01-01T00:00:00Z")).unwrap();
    first.plus_seconds(seconds)
}

/// Returns the pull numbered `n` as found open.
pub(crate) fn open(n: u32) -> PullFound {
    found(n, PullState::Open)
}

/// Returns the card whose id is numbered `n`.
pub(crate) fn card(n: u32) -> CardId {
    CardId::numbered(n.into())
}
