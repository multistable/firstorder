// SPDX-License-Identifier: Apache-2.0
//! The one order in which a unit takes the locks and the other steps of the board's store, access's and the flow's, which the board's port states: held here by the stores' own calls and by no number, since each store ranks its own steps and names no other's rank. A lock that a store adds is added to [`ORDER`], in its place.

use std::str::FromStr;

use access_domain::{Bearer, Token, TokenType};
use access_infrastructure::PostgresStore as AccessStore;
use access_ports::{Installations as _, Store as _};
use board_infrastructure::PostgresStore as BoardStore;
use board_ports::{Arrival, ArrivalNumber, Inbox as _, Store as _};
use flow_domain::EffectKey;
use flow_infrastructure::{
    PostgresAttempts, PostgresEffects, PostgresPools, PostgresStore as FlowStore,
};
use flow_ports::{Attempts as _, Effects as _, Pools as _, Store as _, TurnHosts as _};
use pg::Transaction;
use wire::Sample;
use wire::access::ConsentId;
use wire::board::{ActorId, Command, CommandKey, Receipt};
use wire::flow::{AttemptArrival, AttemptNumber, AttemptRef, StartedArrival, TurnNumber};

use super::{Both, LeaseNumber, card, creation, fo};

/// A call of a store that takes a step of a unit, named as its port names it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Call {
    /// The board's: locks the organisation's policy.
    LockPolicy,
    /// The board's: locks a command's key.
    Receipt,
    /// The board's: locks a board.
    LockBoard,
    /// The board's: locks a card.
    Lock,
    /// Access's: locks the grants.
    LockGrants,
    /// Access's: locks a consent.
    LockConsent,
    /// Access's: locks the tokens.
    LockTokens,
    /// Access's: locks the tokens, and asks whether an owner holds a live one.
    Live,
    /// The flow's: locks the effect that a card owes outside.
    LockEffect,
    /// The flow's: locks a pool's row.
    LockPool,
    /// The flow's: locks the attempts that a pool claimed, before its second call, `lock_offers`, locks the offers that wait for the pool in the same step.
    LockClaims,
    /// The flow's: locks a card's attempts.
    LockAttempts,
    /// The flow's: locks one of a card's attempts, shared.
    ShareAttempt,
    /// The flow's: locks one of a card's attempts, alone, which no unit does once it shared it.
    LockAttempt,
    /// The flow's: locks the organisation's row.
    LockOrganisation,
    /// The flow's: locks the organisation's row, shared.
    ShareOrganisation,
    /// The flow's: locks the fleet, and fences the unit.
    Fence,
    /// The board's: reads the unit's time.
    Now,
    /// The board's: locks the organisation's newest arrival, and keeps one.
    KeepArrivals,
    /// The board's: locks an arrival, and marks it taken.
    TakeArrival,
    /// The board's: locks the head, and writes the card's first line.
    Append,
    /// The board's: keeps the key's receipt.
    KeepReceipt,
}

/// One place in the order.
struct Step {
    /// The call that takes it.
    call: Call,
    /// The call's name in its port.
    name: &'static str,
    /// The calls that a unit makes before this one, without which it is `Misused` whatever the order: one left out here would let that refusal pass for the order's.
    needs: &'static [Call],
}

/// Returns the step that `call`, named `name`, takes once a unit has made the calls `needs`.
const fn step(call: Call, name: &'static str, needs: &'static [Call]) -> Step {
    Step { call, name, needs }
}

/// One call for each step, in the order that the board's port states. Four steps have another call: a card's, the board's `lock_if_free`, which the board's suite holds; the tokens', access's [`LIVE`], and one attempt's, the flow's [`ALONE`], each of which the test below holds to the same place; and that of what a pool claimed, the flow's `lock_offers`, which the flow's suite holds.
const ORDER: [Step; 20] = [
    step(Call::LockPolicy, "lock_policy", &[]),
    step(Call::Receipt, "receipt", &[]),
    step(Call::LockBoard, "lock_board", &[]),
    step(Call::Lock, "lock", &[]),
    step(Call::LockGrants, "lock_grants", &[]),
    step(Call::LockConsent, "lock_consent", &[]),
    step(Call::LockTokens, "lock_tokens", &[]),
    step(Call::LockEffect, "lock_effect", &[]),
    step(Call::LockPool, "lock_pool", &[]),
    step(Call::LockClaims, "lock_claims", &[Call::LockPool]),
    step(Call::LockAttempts, "lock_attempts", &[]),
    step(Call::ShareAttempt, "share_attempt", &[]),
    step(Call::LockOrganisation, "lock_organisation", &[]),
    step(Call::ShareOrganisation, "share_organisation", &[]),
    step(Call::Fence, "fence", &[]),
    step(Call::Now, "now", &[]),
    step(Call::KeepArrivals, "keep_arrivals", &[]),
    step(Call::TakeArrival, "take_arrival", &[Call::Now]),
    step(
        Call::Append,
        "append",
        &[Call::LockBoard, Call::Lock, Call::Now],
    ),
    step(
        Call::KeepReceipt,
        "keep_receipt",
        &[Call::Receipt, Call::Now],
    ),
];

/// The tokens' other call, which locks them as `lock_tokens` does and then asks. It has no place of its own in [`ORDER`], since a unit may make the two in either order.
const LIVE: Step = step(Call::Live, "live", &[]);

/// One attempt's other call, which locks it alone where `share_attempt` shares it. It has no place of its own in [`ORDER`], since no unit makes the two.
const ALONE: Step = step(Call::LockAttempt, "lock_attempt", &[]);

/// Why a store did not do what a call asked.
enum Unmet {
    /// It was `Misused`, by this sentence.
    Misused(&'static str),
    /// It failed otherwise, as this says.
    Failed(String),
}

impl Unmet {
    /// Returns what a fault says of it.
    fn said(self) -> String {
        match self {
            Self::Misused(said) => format!("is misused: {said}"),
            Self::Failed(said) => format!("fails: {said}"),
        }
    }
}

impl From<board_ports::Failure> for Unmet {
    fn from(failure: board_ports::Failure) -> Self {
        if let board_ports::Failure::Misused(said) = failure {
            return Self::Misused(said);
        }
        Self::Failed(format!("{failure:?}"))
    }
}

impl From<access_ports::Failure> for Unmet {
    fn from(failure: access_ports::Failure) -> Self {
        if let access_ports::Failure::Misused(said) = failure {
            return Self::Misused(said);
        }
        Self::Failed(format!("{failure:?}"))
    }
}

impl From<flow_ports::Failure> for Unmet {
    fn from(failure: flow_ports::Failure) -> Self {
        if let flow_ports::Failure::Misused(said) = failure {
            return Self::Misused(said);
        }
        Self::Failed(format!("{failure:?}"))
    }
}

/// The three stores of one organisation, which write in one unit.
struct Stores {
    /// The board's, which begins and finishes the unit.
    board: BoardStore,
    /// Access's.
    access: AccessStore,
    /// The flow's.
    flow: FlowStore,
    /// The flow's, of the pools.
    pools: PostgresPools,
    /// The flow's, of the attempts, and of one that a turn host runs.
    attempts: PostgresAttempts,
    /// The flow's, of the effects.
    effects: PostgresEffects,
    /// The lease that a unit is fenced for.
    lease: LeaseNumber,
    /// The consent that the units here lock.
    consent: ConsentId,
}

impl Stores {
    /// Returns the stores on `both`'s database, whose units are each at 1 s, once a lease is claimed at 0 s, a member brought a consent back, whose arrival is the first, which the units here take, and an arrival of an attempt's is kept. No unit before a test's own takes two locks, so that locks out of order are met by a call that the test names.
    async fn of(both: &Both) -> Self {
        let lease = both.hold(0, None).await.unwrap().number;
        both.admits(1).await;
        let consent = both.brings(1, 1, 42).await;
        let board = both.board(1);
        let unit = board.begin().await.unwrap();
        let unit = board.keep_arrivals(unit, &[arrival()]).await.unwrap();
        board.finish(unit).await.unwrap();
        Self {
            board,
            access: both.access(),
            flow: both.flow(),
            pools: both.pools(),
            attempts: both.attempts(),
            effects: PostgresEffects::new(both.bound()),
            lease,
            consent,
        }
    }

    /// Makes `call` in `unit`, on the card 1, the board `fo` and one key of one actor.
    async fn call(&self, unit: Transaction, call: Call) -> Result<Transaction, Unmet> {
        let actor = ActorId::numbered(1);
        let key = CommandKey::from_str("ordered").unwrap();
        let unit = match call {
            Call::LockPolicy => self.board.lock_policy(unit).await?,
            Call::Receipt => self.board.receipt(unit, actor, &key).await?.0,
            Call::LockBoard => self.board.lock_board(unit, &fo()).await?.0,
            Call::Lock => self.board.lock(unit, card(1)).await?.0,
            Call::LockGrants => self.access.lock_grants(unit).await?,
            Call::LockConsent => self.access.lock_consent(unit, self.consent).await?.0,
            Call::LockTokens => self.access.lock_tokens(unit).await?,
            Call::Live => self.access.live(unit, &[]).await?.0,
            Call::LockEffect => {
                let read = EffectKey::ReadPulls(card(1));
                self.effects.lock_effect(unit, read).await?.0
            }
            Call::LockPool => {
                self.pools
                    .lock_pool(unit, &"main".parse().unwrap())
                    .await?
                    .0
            }
            Call::LockClaims => {
                self.pools
                    .lock_claims(unit, &"main".parse().unwrap())
                    .await?
                    .0
            }
            Call::LockAttempts => self.attempts.lock_attempts(unit, card(1)).await?.0,
            Call::ShareAttempt => self.attempts.share_attempt(unit, first()).await?.0,
            Call::LockAttempt => self.attempts.lock_attempt(unit, first()).await?.0,
            Call::LockOrganisation => self.pools.lock_organisation(unit).await?.0,
            Call::ShareOrganisation => self.pools.share_organisation(unit).await?.0,
            Call::Fence => self.flow.fence(unit, self.lease).await?,
            Call::Now => self.board.now(unit).await?.0,
            Call::KeepArrivals => self.board.keep_arrivals(unit, &[arrival()]).await?,
            Call::TakeArrival => {
                let first = ArrivalNumber::new(1).unwrap();
                self.board.take_arrival(unit, first).await?
            }
            Call::Append => self.board.append(unit, &[creation(1)]).await?.0,
            Call::KeepReceipt => {
                let command = Command::samples().swap_remove(0);
                let receipt = Receipt::samples().swap_remove(0);
                self.board
                    .keep_receipt(unit, actor, &key, card(1), &command, &receipt)
                    .await?
            }
        };
        Ok(unit)
    }

    /// Begins a unit and makes the calls of `steps` in it, in turn. Where one is not done, answers the fault instead, which names it and the call before it.
    async fn unit<'a>(&self, steps: impl Iterator<Item = &'a Step>) -> Result<Transaction, String> {
        let mut unit = self.board.begin().await.unwrap();
        let mut before = "begin";
        for step in steps {
            let made = self.call(unit, step.call).await;
            unit = made.map_err(|unmet| {
                let (name, said) = (step.name, unmet.said());
                format!("`{name}` right after `{before}`, which comes before it, {said}")
            })?;
            before = step.name;
        }
        Ok(unit)
    }

    /// Makes in one unit what `earlier` and `later` need, then `later`, then `earlier`, and answers the fault where `earlier` is not `Misused` then.
    async fn turned_round(&self, earlier: &Step, later: &Step) -> Result<(), String> {
        let needed = ORDER
            .iter()
            .filter(|step| earlier.needs.contains(&step.call) || later.needs.contains(&step.call));
        let unit = self.unit(needed.chain([later])).await?;
        let said = match self.call(unit, earlier.call).await {
            Err(Unmet::Misused(_)) => return Ok(()),
            Err(unmet) => unmet.said(),
            Ok(_) => "is let through".to_owned(),
        };
        let (earlier, later) = (earlier.name, later.name);
        Err(format!(
            "`{earlier}` right after `{later}`, which comes after it, {said}"
        ))
    }
}

/// Returns the first attempt of the card 1.
fn first() -> AttemptRef {
    AttemptRef {
        card: card(1),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    }
}

/// Returns the arrival that every unit here keeps, that the first attempt of the card 1 was heard to run: only the first unit's is kept, and any other is told again.
fn arrival() -> Arrival {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = first();
    let told = AttemptArrival::Started(StartedArrival {
        card,
        turn,
        attempt,
    });
    Arrival::of_attempt(told, None)
}

/// The three stores take a unit's locks and its other steps in one order: of two calls that stand side by side in it, the earlier is `Misused` after the later, and a unit that makes every call in it is kept. A fault names two calls.
///
/// Scenario: a policy names the board `fo`, a lease is claimed, a member brought a consent back, and an arrival is kept. For each two calls side by side in the order, a unit makes the calls that either needs, then the later of the two, then the earlier. Another unit locks the card 1's effect, which comes after the tokens, and then asks whether an owner holds a live token; one locks the organisation's row, and then the card's first attempt alone; and one locks that attempt alone, and then all of the card's. Last, one unit locks the policy, a command's key, the board, the card 1, the grants, a consent, the tokens, the card's effect, a pool, what the pool claimed, the card's attempts, the first of them again, shared, and the organisation's row, alone and then shared, is fenced for the lease under the fleet's lock, reads the time, keeps the arrival again, takes it, creates the card under the head's, and keeps the key's receipt.
///
/// Expected behavior:
/// - each earlier call made after the later is `Misused`, and no call before the two is;
/// - the question is `Misused` after the effect, as the tokens' lock is;
/// - the lock of the attempt alone is `Misused` after the organisation's row, as its share is, and that of all the card's attempts after it;
/// - each call of the last unit is done, and the unit is kept.
#[tokio::test]
async fn the_three_stores_take_a_units_locks_in_one_order() {
    let both = Both::create().await;
    let stores = Stores::of(&both).await;

    let mut faults = Vec::new();
    for pair in ORDER.windows(2) {
        let (earlier, later) = (&pair[0], &pair[1]);
        faults.extend(stores.turned_round(earlier, later).await.err());
        if earlier.call == Call::LockTokens {
            faults.extend(stores.turned_round(&LIVE, later).await.err());
        }
        if earlier.call == Call::ShareAttempt {
            faults.extend(stores.turned_round(&ALONE, later).await.err());
        }
        if later.call == Call::ShareAttempt {
            faults.extend(stores.turned_round(earlier, &ALONE).await.err());
        }
    }
    match stores.unit(ORDER.iter()).await {
        Ok(unit) => stores.board.finish(unit).await.unwrap(),
        Err(fault) => faults.push(fault),
    }
    both.remove().await;

    assert_eq!(faults, Vec::<String>::new());
}

/// No store's step passes for another's: a fenced unit has not locked the tokens, and a unit that read its time is not fenced. These two are held apart from the order, since two steps of one rank keep it: with the tokens' rank equal to the fleet's, or the fence's to the time's, no call would come out of order, but a call that asks whether the one step was taken would be let through by the other.
///
/// Scenario: a lease is claimed. A unit is fenced for it, and keeps a token, having locked no tokens; another unit reads its time, and asks for the engine's place, having no fence.
///
/// Expected behavior:
/// - the token is `Misused`;
/// - the place is `Misused`.
#[tokio::test]
async fn a_fence_locks_no_tokens_and_the_time_is_no_fence() {
    let both = Both::create().await;
    let stores = Stores::of(&both).await;
    let laptop = TokenType::Laptop;
    let hash = Token::made(laptop, &both.organisation, &[7; 32]).hash();

    let unit = stores.board.begin().await.unwrap();
    let unit = stores.flow.fence(unit, stores.lease).await.unwrap();
    let kept = stores
        .access
        .keep_token(unit, &hash, &Bearer::Laptop(ActorId::numbered(1)))
        .await
        .err();
    let unit = stores.board.begin().await.unwrap();
    let (unit, _) = stores.board.now(unit).await.unwrap();
    let place = stores.flow.place(unit).await.err();
    both.remove().await;

    assert!(
        matches!(kept, Some(access_ports::Failure::Misused(_))),
        "a token kept after the fence alone: {kept:?}"
    );
    assert!(
        matches!(place, Some(flow_ports::Failure::Misused(_))),
        "the place read after the time alone: {place:?}"
    );
}
