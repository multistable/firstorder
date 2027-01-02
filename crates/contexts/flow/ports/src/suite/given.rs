// SPDX-License-Identifier: Apache-2.0
//! What the clauses are given: organisations, ids, numbers and instants, the cell's side that claims, renews and gives back, the units that fence and read, the pools and the pause that a unit keeps and reads, and the work orders and the attempts of a card's turns.

use std::fmt::Debug;
use std::num::{NonZeroU32, NonZeroU64};

use flow_domain::{
    KeptAttempt, KeptPool, Lease, LeaseNumber, Pause, Pool, Proof, Queued, Runner, Slots,
};
use jiff::Timestamp;
use wire::access::OrganisationId;
use wire::board::{ActorId, CardId, Priority, Seq};
use wire::flow::{AttemptNumber, AttemptRef, SignedOrder, TurnNumber, WorkOrder};
use wire::object::Id;
use wire::{Sample, Time};

use crate::suite::Stores;
use crate::{Attempts, Cell, Failure, Pools, Store, Taken};

/// The instant from which the clauses count their times: 20 December 2026, 10:00:00 UTC, in seconds since the Unix epoch.
const START: i64 = 1_797_760_800;

/// The id of the suite's organisation, whose store and units a clause takes unless it names another. A store's own tests take it too.
pub const ORGANISATION: &str = "acme";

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
        Failure::Superseded => "Superseded",
        Failure::Misused(_) => "Misused",
        Failure::Corrupt(_) => "Corrupt",
    })
}

/// Returns the instant `seconds` and `micros` after 20 December 2026, 10:00:00 UTC. A store's own tests take it too.
#[must_use]
pub fn at(seconds: i64, micros: i64) -> Time {
    let micros = (START + seconds) * 1_000_000 + micros;
    Time::from(sure(Timestamp::from_microsecond(micros), "an instant"))
}

/// Returns the instant that `text` writes in RFC 3339.
pub(super) fn instant(text: &str) -> Time {
    Time::from(sure(text.parse::<Timestamp>(), "an instant"))
}

/// Returns the instant `nanoseconds` after `time`.
pub(super) fn nanoseconds_after(time: Time, nanoseconds: i128) -> Time {
    let nanoseconds = Timestamp::from(time).as_nanosecond() + nanoseconds;
    Time::from(sure(Timestamp::from_nanosecond(nanoseconds), "an instant"))
}

/// Returns the card's id numbered `n`: ids rise as their numbers do. A store's own tests take it too.
#[must_use]
pub fn card(n: u8) -> CardId {
    CardId::numbered(n.into())
}

/// Returns the line's number `n`, which is not 0.
pub(super) fn seq(n: u64) -> Seq {
    sure(Seq::new(n).ok_or("zero"), "a line's number")
}

/// Returns the arrival numbered `n`, which is not 0, as the last taken.
pub(super) fn taken(n: u64) -> Taken {
    Taken::new(sure(
        NonZeroU64::new(n).ok_or("zero"),
        "an arrival's number",
    ))
}

/// Returns the lease numbered `n`, which is not 0. A store's own tests take it too.
#[must_use]
pub fn lease(n: u64) -> LeaseNumber {
    LeaseNumber::new(sure(NonZeroU64::new(n).ok_or("zero"), "a lease's number"))
}

/// Returns the number one past `number`, which no claim has given where `number` is the last given.
pub(super) fn past(number: LeaseNumber) -> LeaseNumber {
    lease(number.get().get().saturating_add(1))
}

/// Claims the lease by the cell's side, at `at`, and returns what `claim` answered.
pub(super) async fn claimed<S: Stores>(stores: &S, at: Time) -> Option<Lease> {
    sure(stores.cell(at).claim().await, "claim")
}

/// Claims the lease by the cell's side, at `at`, and returns the lease's number; it fails the clause where `claim` gives none.
pub(super) async fn engine<S: Stores>(stores: &S, at: Time) -> LeaseNumber {
    sure(claimed(stores, at).await.ok_or("no lease"), "claim").number
}

/// Renews the lease numbered `number`, none of whose beats failed, by the cell's side, at `at`, and returns what `renew` answered.
pub(super) async fn renewed<S: Stores>(stores: &S, at: Time, number: LeaseNumber) -> Option<Time> {
    sure(stores.cell(at).renew(number, 0).await, "renew")
}

/// Gives back the lease numbered `number` by the cell's side, at `at`.
pub(super) async fn given_back<S: Stores>(stores: &S, at: Time, number: LeaseNumber) {
    sure(stores.cell(at).give_back(number).await, "give_back");
}

/// Begins a unit of the suite's organisation whose time is `at`, and fences it for the lease numbered `number`.
pub(super) async fn fenced<S: Stores>(
    stores: &S,
    at: Time,
    number: LeaseNumber,
) -> <S::Store as Store>::Unit {
    fenced_in(stores, &organisation(ORGANISATION), at, number).await
}

/// Begins a unit of the organisation `id` whose time is `at`, and fences it for the lease numbered `number`, by that organisation's store.
pub(super) async fn fenced_in<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    at: Time,
    number: LeaseNumber,
) -> <S::Store as Store>::Unit {
    let unit = stores.begin_in(id.clone(), at).await;
    sure(stores.store_of(id).fence(unit, number).await, "fence")
}

/// Returns the engine's place in the suite's organisation and when each of `cards` is due there, as [`kept_in`] reads them.
pub(super) async fn kept<S: Stores>(
    stores: &S,
    at: Time,
    number: LeaseNumber,
    cards: &[CardId],
) -> (Option<Seq>, Vec<Option<Time>>) {
    kept_in(stores, &organisation(ORGANISATION), at, number, cards).await
}

/// Returns the engine's place in the organisation `id` and when each of `cards` is due there, as a unit of that organisation fenced for the lease numbered `number`, at `at`, reads them; the unit writes nothing.
pub(super) async fn kept_in<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    at: Time,
    number: LeaseNumber,
    cards: &[CardId],
) -> (Option<Seq>, Vec<Option<Time>>) {
    let store = stores.store_of(id);
    let unit = fenced_in(stores, id, at, number).await;
    let (mut unit, place) = sure(store.place(unit).await, "place");
    let mut due = Vec::new();
    for each in cards {
        let (next, when) = sure(store.due_at(unit, *each).await, "due_at");
        unit = next;
        due.push(when);
    }
    (place, due)
}

/// Returns the pool's id `text`.
pub(super) fn pool_id(text: &str) -> Id {
    sure(text.parse(), "a pool's id")
}

/// Returns the pool `id`, with `build` slots of a build and none of an investigation, which a pool token proves. A store's own tests take it too.
#[must_use]
pub fn by_token(id: &str, build: u16) -> Pool {
    Pool {
        id: pool_id(id),
        slots: Slots {
            build,
            investigate: 0,
        },
        proof: Proof::PoolToken,
    }
}

/// Returns the runner (of a pool) `id`, of the release `1.2.3` and the build `build`. A store's own tests take it too.
#[must_use]
pub fn runner(id: &str, build: &str) -> Runner {
    Runner {
        id: sure(id.parse(), "a runner's id"),
        version: sure("1.2.3".parse(), "a runner's version"),
        build: sure(build.parse(), "a runner's build"),
    }
}

/// Returns a pause, since 1 s and 7 µs, by the actor 5, with its reason, whose line (of the log) is numbered 41.
pub(super) fn a_pause() -> Pause {
    Pause {
        since: at(1, 7),
        by: ActorId::numbered(5),
        why: Some("The bill is being read.".to_owned()),
        line: seq(41),
    }
}

/// Keeps `pool` in the organisation `id`, in a unit at 0 s; it fails the clause where one of its id is kept already.
pub(super) async fn keep<S: Stores>(stores: &S, id: &OrganisationId, pool: &Pool) {
    let unit = stores.begin_in(id.clone(), at(0, 0)).await;
    let kept = sure(stores.pools_of(id).keep_pool(unit, pool).await, "keep_pool");
    stores
        .finish(sure(kept.ok_or("kept already"), "keep_pool"))
        .await;
}

/// Keeps `runner` as the active one of the pool `pool` in the organisation `id`, in a unit at `at`.
pub(super) async fn active<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    pool: &str,
    runner: &Runner,
    at: Time,
) {
    let (pools, pool) = (stores.pools_of(id), pool_id(pool));
    let unit = stores.begin_in(id.clone(), at).await;
    let (unit, _) = sure(pools.lock_pool(unit, &pool).await, "lock_pool");
    let unit = sure(
        pools.keep_active(unit, &pool, runner, at).await,
        "keep_active",
    );
    stores.finish(unit).await;
}

/// Returns the pool `pool` of the organisation `id`, as a unit that writes nothing locks and reads it.
pub(super) async fn in_pool<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    pool: &str,
) -> Option<KeptPool> {
    let unit = stores.begin_in(id.clone(), at(9, 0)).await;
    let read = stores.pools_of(id).lock_pool(unit, &pool_id(pool)).await;
    sure(read, "lock_pool").1
}

/// Returns the pause that stands in the organisation `id`, as a unit that keeps nothing locks and reads it.
pub(super) async fn paused<S: Stores>(stores: &S, id: &OrganisationId) -> Option<Pause> {
    let unit = stores.begin_in(id.clone(), at(9, 0)).await;
    let read = stores.pools_of(id).lock_organisation(unit).await;
    sure(read, "lock_organisation").1
}

/// Returns the number of the turn `n`, which is not 0.
pub(super) fn turn(n: u32) -> TurnNumber {
    TurnNumber::new(above_zero(n))
}

/// Returns the number `n`, which is not 0.
fn above_zero(n: u32) -> NonZeroU32 {
    sure(NonZeroU32::new(n).ok_or("zero"), "a number")
}

/// Returns the work order of the attempt `attempt` of the turn `turn_number` of the card `card_number` of the organisation `org`, for the pool `default`: the published language's sample of a build but for those four.
pub(super) fn order(org: &str, card_number: u8, turn_number: u32, attempt: u32) -> WorkOrder {
    let sample = WorkOrder::samples().into_iter().next();
    WorkOrder {
        org: organisation(org),
        card: card(card_number),
        turn: turn(turn_number),
        attempt: AttemptNumber::new(above_zero(attempt)),
        ..sure(sample.ok_or("no sample"), "a work order")
    }
}

/// Returns what an offer (of an attempt) is ordered by whose card has `priority`, 0 where nobody said one, and whose turn asked at `asked`. A store's own tests take it too.
#[must_use]
pub fn queued(priority: u8, asked: Time) -> Queued {
    Queued {
        priority: sure(Priority::try_from(priority), "a priority"),
        asked,
    }
}

/// Locks in `unit` the offers (of an attempt) that wait for the pool `id` of `pools`, no more of each kind of session than `free` has slots, in the order in which the store reads them, and returns them. A store's own tests take it too.
pub async fn found<P: Pools>(
    pools: &P,
    unit: P::Unit,
    id: &Id,
    free: Slots,
) -> (P::Unit, Vec<AttemptRef>) {
    let (unit, queue) = sure(pools.queue(unit, id).await, "queue");
    let read: Vec<_> = queue.offers.iter().map(|(attempt, _)| *attempt).collect();
    sure(
        pools.lock_offers(unit, id, free, &read).await,
        "lock_offers",
    )
}

/// Returns `order` as its engine signed it, in the text that a store keeps it in, by a key and with a signature that are none: a store asks neither what it says. A store's own tests take it too.
#[must_use]
pub fn signed(order: &WorkOrder) -> SignedOrder {
    SignedOrder {
        text: sure(serde_json::to_string(order), "a work order's text"),
        key: "the-key-of-the-suites-engine".to_owned(),
        signature: "a-signature-of-the-suites-engine".to_owned(),
    }
}

/// Begins a unit of the organisation `id` whose time is `at`, which locks the attempts of `card` and is then fenced for the lease numbered `number`: one in which each call that writes an attempt of that card comes in its order.
pub(super) async fn ready<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    at: Time,
    number: LeaseNumber,
    card: CardId,
) -> <S::Store as Store>::Unit {
    let unit = stores.begin_in(id.clone(), at).await;
    let locked = stores.attempts_of(id).lock_attempts(unit, card).await;
    let (unit, _) = sure(locked, "lock_attempts");
    sure(stores.store_of(id).fence(unit, number).await, "fence")
}

/// Offers `order`'s attempt in the organisation `id`, of a card of which nobody said a priority and of a turn that asked at `at`, in a unit at that time fenced for the lease numbered `number`, keeps the unit where the attempt is kept, and returns whether it is.
pub(super) async fn offer<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    number: LeaseNumber,
    at: Time,
    order: &WorkOrder,
) -> bool {
    let unit = ready(stores, id, at, number, order.card).await;
    let attempts = stores.attempts_of(id);
    let offered = attempts.keep_offer(unit, order, at, queued(0, at)).await;
    let Some(unit) = sure(offered, "keep_offer") else {
        return false;
    };
    stores.finish(unit).await;
    true
}

/// Returns the attempts of `card` that the organisation `id` keeps, as a unit that writes nothing locks and reads them.
pub(super) async fn attempts_in<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    card: CardId,
) -> Vec<KeptAttempt> {
    let unit = stores.begin_in(id.clone(), at(9, 0)).await;
    let read = stores.attempts_of(id).lock_attempts(unit, card).await;
    sure(read, "lock_attempts").1
}
