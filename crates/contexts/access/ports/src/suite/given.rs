// SPDX-License-Identifier: Apache-2.0
//! What the clauses are given: organisations and their members, instants, actors, addresses, tokens and grants, and the units that keep a token or grants.

use std::fmt::Debug;
use std::str::FromStr;

use access_domain::{Bearer, Email, Token, TokenType};
use jiff::Timestamp;
use wire::Time;
use wire::access::{At, GrantGiven, GrantId, OrganisationId, To};
use wire::board::ActorId;
use wire::object::Id;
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
            .keep_token(unit, &token(n).hash(), &Bearer::Laptop(holder))
            .await,
        "keep_token",
    );
    stores.finish(unit).await;
    true
}

/// Returns the pool's id `text`.
pub(super) fn pool(text: &str) -> Id {
    sure(text.parse(), "a pool's id")
}

/// Keeps a token of the hash of the token `n` for the pool `id`, in a unit whose time is `at`, and keeps the unit.
pub(super) async fn kept_for_pool<S: Stores>(stores: &S, at: Time, id: &str, n: u8) {
    let store = stores.store();
    let unit = stores.begin(at).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let bearer = Bearer::Pool(pool(id));
    let unit = sure(
        store.keep_token(unit, &token(n).hash(), &bearer).await,
        "keep_token",
    );
    stores.finish(unit).await;
}

/// Keeps each of `actors` in the organisation `id`, by an address that its id makes, and makes them members of it. A store's own tests take it too.
pub async fn members<S: Stores>(stores: &S, id: &OrganisationId, actors: &[ActorId]) {
    let store = stores.store_of(id);
    let mut unit = stores.begin_in(id.clone(), at(0, 0)).await;
    for &member in actors {
        let address = email(&format!("{member}@example.com"));
        (unit, _) = sure(store.actor(unit, &address, member).await, "actor");
    }
    stores.finish(unit).await;
    stores.members_in(id, actors).await;
}

/// Returns the grant numbered `n` of the role `role` to `member` at the board `factory`. A store's own tests take it too.
#[must_use]
pub fn at_board(n: u128, member: ActorId, role: &str) -> GrantGiven {
    at_the_board("factory", n, member, role)
}

/// Returns the grant numbered `n` of the role `role` to `member` at the board `board`.
pub(super) fn at_the_board(board: &str, n: u128, member: ActorId, role: &str) -> GrantGiven {
    GrantGiven {
        at: At::Board(sure(board.parse(), "a board's id")).into(),
        ..organisation_wide(n, member, role)
    }
}

/// Returns the grant numbered `n` of the role `role` to `member` at the organisation.
pub(super) fn organisation_wide(n: u128, member: ActorId, role: &str) -> GrantGiven {
    GrantGiven {
        grant: GrantId::numbered(n),
        to: To::Member(member).into(),
        role: sure(role.parse(), "a role's id"),
        at: At::Organisation.into(),
    }
}

/// Returns `unit`, which has locked the grants, once `store` has kept each of `grants` in it, given by the actor `by`.
pub(super) async fn granted<S: Store>(
    store: &S,
    mut unit: S::Unit,
    grants: &[GrantGiven],
    by: ActorId,
) -> S::Unit {
    for grant in grants {
        unit = sure(store.keep_grant(unit, grant, by).await, "keep_grant");
    }
    unit
}

/// Keeps each of `grants`, given by the actor `by`, in one unit of the suite's organisation at `seconds`, and keeps the unit.
pub(super) async fn given<S: Stores>(stores: &S, seconds: i64, grants: &[GrantGiven], by: ActorId) {
    let store = stores.store();
    let unit = stores.begin(at(seconds, 0)).await;
    let unit = sure(store.lock_grants(unit).await, "lock_grants");
    stores.finish(granted(&store, unit, grants, by).await).await;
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
