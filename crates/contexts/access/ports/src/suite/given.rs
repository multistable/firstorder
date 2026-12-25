// SPDX-License-Identifier: Apache-2.0
//! What the clauses are given: organisations, instants, actors, addresses and tokens, and the units that keep a token.

use std::fmt::Debug;
use std::str::FromStr;

use access_domain::{Email, Token, TokenType};
use jiff::Timestamp;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;
use wire::policy;

use crate::suite::Stores;
use crate::{Failure, Store};

/// The instant from which the clauses count their times: 20 December 2026, 10:00:00 UTC, in seconds since the Unix epoch.
const START: i64 = 1_797_760_800;

/// The id of the suite's organisation, whose store and units a clause takes unless it names another.
pub(super) const ORGANISATION: &str = "acme";

/// The id of an organisation beside the suite's, which a clause names to show that the two are kept apart.
pub(super) const OTHER: &str = "beta";

/// Returns the organisation's id `text`.
pub(super) fn organisation(text: &str) -> OrganisationId {
    sure(text.parse(), "an organisation's id")
}

/// Returns the value of `result`, and fails the clause, saying that `what` failed, where it is a failure.
#[expect(
    clippy::panic,
    reason = "a clause asserts for the test that calls it, and fails it as an assertion does"
)]
pub(super) fn sure<T, E: Debug>(result: Result<T, E>, what: &str) -> T {
    match result {
        Ok(value) => value,
        Err(failure) => panic!("{what} failed: {failure:?}"),
    }
}

/// Returns the case of `failure`, where there is one, by its name, so that a clause compares a failure whatever sentence it holds.
pub(super) fn case(failure: Option<&Failure>) -> Option<&'static str> {
    failure.map(|failure| match failure {
        Failure::Busy => "Busy",
        Failure::Lost => "Lost",
        Failure::Misused(_) => "Misused",
        Failure::Corrupt(_) => "Corrupt",
    })
}

/// Returns the instant `seconds` and `micros` after 20 December 2026, 10:00:00 UTC, or before it where they are negative. A store's own tests take it too.
#[must_use]
pub fn at(seconds: i64, micros: i64) -> Time {
    let micros = (START + seconds) * 1_000_000 + micros;
    Time::from(sure(Timestamp::from_microsecond(micros), "an instant"))
}

/// Returns 1 January 2001, 00:00:00 UTC: a token made then has ended by any clock that a test runs under.
pub(super) fn long_ago() -> Time {
    Time::from(sure(Timestamp::from_second(978_307_200), "an instant"))
}

/// Returns 1 January 2999, 00:00:00 UTC: a token made then has not ended by any clock that a test runs under.
pub(super) fn far_ahead() -> Time {
    Time::from(sure(Timestamp::from_second(32_472_144_000), "an instant"))
}

/// Returns the actor's id numbered `n`. A store's own tests take it too.
#[must_use]
pub fn actor(n: u8) -> ActorId {
    sure(
        ActorId::from_str(&format!("00000000-0000-0000-0000-{n:012}")),
        "an actor's id",
    )
}

/// Returns the address `text`, as access keeps it. A store's own tests take it too.
#[must_use]
pub fn email(text: &str) -> Email {
    Email::read(&sure(policy::Email::from_str(text), "an address"))
}

/// Returns the laptop's token of the suite's organisation, `acme`, whose 32 bytes are each `n`. A store's own tests take it too.
#[must_use]
pub fn token(n: u8) -> Token {
    Token::made(TokenType::Laptop, &organisation(ORGANISATION), &[n; 32])
}

/// Keeps the laptop's token `n` of the actor `id` at `address`, in a unit whose time is `at`, where no actor of `address` holds a live token, and keeps the unit; returns whether the token was kept.
pub(super) async fn kept<S: Stores>(stores: &S, at: Time, address: &str, id: u8, n: u8) -> bool {
    let store = stores.store();
    let owner = email(address);
    let unit = stores.begin(at).await;
    let (unit, live) = sure(store.live(unit, std::slice::from_ref(&owner)).await, "live");
    if live {
        stores.finish(unit).await;
        return false;
    }
    let (unit, holder) = sure(store.actor(unit, &owner, actor(id)).await, "actor");
    let unit = sure(
        store
            .keep_token(unit, &token(n).hash(), holder, TokenType::Laptop)
            .await,
        "keep_token",
    );
    stores.finish(unit).await;
    true
}

/// Returns whether any actor of `address` holds a live token, as a unit whose time is `at` asks it; the unit writes nothing.
pub(super) async fn asked<S: Stores>(stores: &S, at: Time, address: &Email) -> bool {
    let unit = stores.begin(at).await;
    let (_, live) = sure(
        stores
            .store()
            .live(unit, std::slice::from_ref(address))
            .await,
        "live",
    );
    live
}
