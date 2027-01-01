// SPDX-License-Identifier: Apache-2.0
//! The four calls of a pool answered whole: what each answers, and what the organisation's inbox holds after. How long a `claim` waits is in `waiting`, what the token of one says and costs in `signed`, what the program says of a `return` that says why in `why`, whether a call that shows no token of ours is its pool's own in `proven`, that a call and what it tells the inbox are kept together in `together`, and the calls made over HTTP in `served`.

mod proven;
mod served;
mod signed;
mod together;
mod waiting;
mod why;

use std::future::{Future, ready};
use std::num::NonZeroU32;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

use access_infrastructure::{ClusterIssuers, PostgresStore as AccessStore};
use board_infrastructure::PostgresStore as BoardStore;
use board_ports::{ArrivalKind, Store as _};
use flow_application::{
    Failure, LeaseNumber, Means, PoolCalls as _, PoolParts, Pools as _, Waited,
};
use flow_infrastructure::PostgresPools;
use serde_json::{Value, json};
use wire::access::{KeyId, KnownKeys, Signature, Signatures, Unsigned};
use wire::board::Seconds;
use wire::flow::{
    Acknowledged, AttemptRef, ClaimAnswer, ClaimCall, ClaimedArrival, Claims, GoneArrival,
    HandedClaim, Loss, NotActive, RegisterCall, RetireCall, ReturnAnswer, ReturnArrival,
    ReturnCall, ReturnedLoss, RunnerId, WorkOrder,
};
use wire::{AttemptText, Open};

use super::super::offers::signed_order;
use super::{Both, LAPSE, POOL, begun, begun_with, offered, order, registered, runner, stopped};
use crate::asking::KEY;
use crate::by_hand::told;
use crate::captured::Captured;

/// What comes as a second of a `claim`'s wait passes.
enum Meanwhile {
    /// The first attempt of the card of this number is offered.
    Offered(u32),
    /// The attempt of the card 1 is stopped.
    Stopped,
    /// Every claim lapses.
    Lapsed,
    /// The runner `two` registers with the pool `main`.
    Registered,
    /// The program means to stop.
    Stopping,
}

/// What a `claim`, and the making of a pool, take of their program, as a test gives it: seconds that pass at once, as one of which something may come, bytes that are the count of the draws, and signatures each of whose bytes is the count of those asked for.
pub(in crate::engine) struct Given<'a> {
    /// The program's database, with the engine's lease.
    of: (&'a Both, LeaseNumber),
    /// The second, from 1, as which something comes, and what.
    meanwhile: Option<(u32, Meanwhile)>,
    /// How many seconds passed.
    passed: AtomicU32,
    /// How many times bytes were drawn.
    draws: AtomicU8,
    /// The key that signs, by its id, [`KEY`].
    key: KeyId,
    /// Each message that a signature was asked of, the first first.
    messages: Mutex<Vec<Vec<u8>>>,
    /// Which of the signatures asked for, from 1, is not made.
    unsigned: Option<u8>,
}

impl<'a> Given<'a> {
    /// Returns what a call takes that nothing comes to as it waits.
    pub(in crate::engine) fn new(both: &'a Both, lease: LeaseNumber) -> Self {
        Self {
            of: (both, lease),
            meanwhile: None,
            passed: AtomicU32::new(0),
            draws: AtomicU8::new(0),
            key: KeyId::read(KEY).unwrap(),
            messages: Mutex::new(Vec::new()),
            unsigned: None,
        }
    }

    /// Returns the program's database.
    pub(in crate::engine) const fn both(&self) -> &'a Both {
        self.of.0
    }

    /// Returns how many seconds passed.
    fn waited(&self) -> u32 {
        self.passed.load(Ordering::Relaxed)
    }
}

impl Means for &Given<'_> {
    async fn second(&self) -> Waited {
        let now = self.passed.fetch_add(1, Ordering::Relaxed) + 1;
        let (both, lease) = self.of;
        match &self.meanwhile {
            Some((at, comes)) if *at == now => match comes {
                Meanwhile::Offered(n) => {
                    assert!(offered(both, &both.attempts(), 5, lease, &order(both, *n, 1)).await);
                }
                Meanwhile::Stopped => {
                    stopped(both, 5, lease, 1).await;
                }
                Meanwhile::Lapsed => both.empty.kept(LAPSE).await.unwrap(),
                Meanwhile::Registered => {
                    assert!(registered(both, &both.pools(), 5, POOL, "two").await);
                }
                Meanwhile::Stopping => return Waited::Stopping,
            },
            Some(_) | None => {}
        }
        Waited::Second
    }

    fn drawn(&self) -> Option<[u8; 32]> {
        Some([self.draws.fetch_add(1, Ordering::Relaxed) + 1; 32])
    }
}

impl Signatures for &Given<'_> {
    fn signing_key(&self) -> &KeyId {
        &self.key
    }

    fn sign(&self, message: &[u8]) -> impl Future<Output = Result<Signature, Unsigned>> + Send {
        let mut messages = self.messages.lock().unwrap();
        messages.push(message.to_vec());
        let n = u8::try_from(messages.len()).unwrap();
        let made = self.unsigned != Some(n);
        ready(made.then_some(Signature::new([n; 64])).ok_or(Unsigned))
    }
}

impl KnownKeys for &Given<'_> {
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool {
        let messages = self.messages.lock().unwrap();
        let mut signed = (1..).zip(messages.iter());
        *key == self.key && signed.any(|(n, one)| *signature.bytes() == [n; 64] && one == message)
    }
}

/// Returns the `claim` of the runner `id`, which names `names` and waits `wait` seconds.
pub(in crate::engine) fn claiming(id: &str, names: Option<&[AttemptRef]>, wait: u32) -> ClaimCall {
    let by = runner(id);
    ClaimCall {
        runner: by.id,
        version: by.version,
        build: by.build,
        attempts: names.map(<[_]>::to_vec),
        wait_s: Seconds::new(NonZeroU32::new(wait).unwrap()),
    }
}

/// Returns the calls of the organisation's pools, in units at `seconds`, with what `given` gives, in a cell that names no issuer of pools.
pub(in crate::engine) fn calls<'a>(
    both: &Both,
    seconds: u32,
    given: &'a Given<'a>,
) -> PoolParts<AccessStore, BoardStore, PostgresPools, &'a Given<'a>, &'a Given<'a>, ClusterIssuers>
{
    PoolParts {
        organisation: both.organisation.clone(),
        access: both.access(),
        board: both.board(seconds),
        pools: both.pools(),
        means: given,
        signatures: given,
        issuers: ClusterIssuers::new([]).unwrap(),
    }
}

/// Answers `call` of the pool `main`, in units at 6 s.
async fn answered(
    both: &Both,
    given: &Given<'_>,
    call: &ClaimCall,
) -> Result<Option<ClaimAnswer>, Failure> {
    let main = POOL.parse().unwrap();
    calls(both, 6, given).claim(&main, call).await
}

/// Answers the `return` of `attempt` as [`tried`] does, where no store fails.
async fn returning(given: &Given<'_>, id: &str, attempt: AttemptRef) -> Option<ReturnAnswer> {
    tried(given, id, attempt).await.unwrap()
}

/// Answers the `return` of `attempt` by the runner `id` of the pool `main`, crashed, in a unit at 7 s.
async fn tried(
    given: &Given<'_>,
    id: &str,
    attempt: AttemptRef,
) -> Result<Option<ReturnAnswer>, Failure> {
    let (main, by) = (POOL.parse().unwrap(), runner(id));
    let call = ReturnCall {
        runner: by.id,
        version: by.version,
        build: by.build,
        card: attempt.card,
        turn: attempt.turn,
        attempt: attempt.attempt,
        how: ReturnedLoss::Crashed,
        why: None,
    };
    let (both, _) = given.of;
    calls(both, 7, given).take_return(&main, &call).await
}

/// Answers the `retire` of the runner `id` of the pool `main`, in a unit at 8 s.
async fn retiring(given: &Given<'_>, id: &str) -> Option<Acknowledged> {
    let (main, by) = (POOL.parse().unwrap(), runner(id));
    let call = RetireCall {
        runner: by.id,
        version: by.version,
        build: by.build,
    };
    let (both, _) = given.of;
    calls(both, 8, given).retire(&main, &call).await.unwrap()
}

/// Answers the `register` of the runner `id` with the pool `main`, in a unit at 9 s.
async fn registering(given: &Given<'_>, id: &str) -> Option<Acknowledged> {
    let (main, by) = (POOL.parse().unwrap(), runner(id));
    let call = RegisterCall {
        runner: by.id,
        version: by.version,
        build: by.build,
    };
    let (both, _) = given.of;
    calls(both, 9, given).register(&main, call).await.unwrap()
}

/// Returns the active runner (of a pool) of the pool `main`.
async fn active(both: &Both) -> Option<RunnerId> {
    let unit = both.board(9).begin().await.unwrap();
    let locked = both.pools().lock_pool(unit, &POOL.parse().unwrap()).await;
    locked.unwrap().1.unwrap().active
}

/// Returns each arrival that the organisation's inbox holds, in order, by its kind and its body.
pub(in crate::engine) async fn inbox(both: &Both) -> Vec<(Open<ArrivalKind>, Value)> {
    told(&both.bound()).await
}

/// Returns `order`'s attempt as a claim of `local`'s pool in a unit at 6 s hands it, by the `n`th signature.
fn handing(order: &WorkOrder, n: u8) -> HandedClaim {
    handing_at(order, n, 6)
}

/// Returns `order`'s attempt as a claim of `local`'s pool in a unit at `seconds` hands it, handed out then, its attempt token whole, by the `n`th signature, and its order as the engine signed it.
fn handing_at(order: &WorkOrder, n: u8, seconds: u32) -> HandedClaim {
    let says = json!({
        "card": order.card,
        "turn": order.turn,
        "attempt": order.attempt,
        "kind": "build",
        "ends": format!("2027-01-01T00:30:{seconds:02}Z"),
    });
    let claimed = json!(format!("2027-01-01T00:00:{seconds:02}Z"));
    let text = AttemptText {
        organisation: "local".parse().unwrap(),
        key: KeyId::read(KEY).unwrap(),
        says: says.to_string().into_bytes(),
    };
    let token = text.signed(&Signature::new([n; 64]));
    HandedClaim {
        card: order.card,
        turn: order.turn,
        attempt: order.attempt,
        attempt_token: token.try_into().unwrap(),
        work_order: serde_json::from_value(json!(order)).unwrap(),
        signed_order: Some(signed_order(order)),
        claimed: Some(serde_json::from_value(claimed).unwrap()),
    }
}

/// Returns the answer that hands `claims` and removes nothing.
fn hands(claims: Vec<HandedClaim>) -> ClaimAnswer {
    ClaimAnswer::Claims(Claims {
        claims,
        stopped: Vec::new(),
        lapsed: Vec::new(),
    })
}

/// Returns what an arrival tells where `main`'s runner `one` claimed `order`'s attempt.
fn claim_told(order: &WorkOrder) -> ClaimedArrival {
    ClaimedArrival {
        card: order.card,
        turn: order.turn,
        attempt: order.attempt,
        pool: POOL.parse().unwrap(),
        runner: runner("one").id,
    }
}

/// Returns the arrival that says that `main`'s runner `one` claimed `order`'s attempt.
fn claimed(order: &WorkOrder) -> (Open<ArrivalKind>, Value) {
    (Open::Known(ArrivalKind::Claimed), json!(claim_told(order)))
}

/// Each claim that a call takes, and each attempt that a call or a return shows to be gone, is told the inbox once, however often the call is made; and a claim that is handed out again is told by no second arrival, and bears another attempt token and the later time.
///
/// Scenario: three attempts are offered to a pool of 3 slots, and a `claim` takes them all. Its answer is lost: a second later the runner says again that the pool holds nothing. It then names the three; then the last two alone, twice; and returns the second, twice, and the third, once it is stopped.
///
/// Expected behavior:
/// - the first two calls hand the three, each as handed out at the time of the call, with six tokens between them, and each call after nothing;
/// - each return is taken;
/// - the inbox holds one arrival that each was claimed, by the pool `main` and the runner `one`, then one that the first is gone, vanished, and one that each of the two others was returned, crashed, the one that was stopping too.
#[tokio::test]
async fn each_claim_and_each_attempt_that_is_gone_is_told_the_inbox_once() {
    let (both, lease) = begun(3).await;
    let orders = [1, 2, 3].map(|n| order(&both, n, 1));
    for (seconds, order) in (2..).zip(&orders) {
        assert!(offered(&both, &both.attempts(), seconds, lease, order).await);
    }
    let [one, two, three] = orders.each_ref().map(WorkOrder::attempt_ref);
    let given = Given::new(&both, lease);

    let (main, mut answers, last) = (POOL.parse().unwrap(), Vec::new(), vec![two, three]);
    let named = [vec![], vec![], vec![one, two, three], last.clone(), last];
    for (seconds, names) in [6, 7, 7, 7, 7].into_iter().zip(named) {
        let call = claiming("one", Some(&names), 1);
        let answer = calls(&both, seconds, &given).claim(&main, &call).await;
        answers.push(answer.unwrap());
    }
    let mut taken = vec![returning(&given, "one", two).await];
    taken.push(returning(&given, "one", two).await);
    stopped(&both, 7, lease, 3).await;
    taken.push(returning(&given, "one", three).await);
    let held = inbox(&both).await;
    both.remove().await;

    let all = |from, seconds| {
        let each = (from..).zip(&orders);
        let each = each.map(|(n, order)| handing_at(order, n, seconds));
        Some(hands(each.collect()))
    };
    let none = || Some(hands(vec![]));
    assert_eq!(answers, [all(1, 6), all(4, 7), none(), none(), none()]);
    let acknowledged = Some(ReturnAnswer::Acknowledged(Acknowledged::default()));
    assert_eq!(taken, [acknowledged; 3]);
    let gone = GoneArrival {
        card: one.card,
        turn: one.turn,
        attempt: one.attempt,
        how: Some(Open::Known(Loss::Vanished)),
    };
    let returned = |back: AttemptRef| {
        let body = ReturnArrival {
            card: back.card,
            turn: back.turn,
            attempt: back.attempt,
            how: Open::Known(Loss::Crashed),
        };
        (Open::Known(ArrivalKind::Return), json!(body))
    };
    let mut told = orders.each_ref().map(claimed).to_vec();
    told.push((Open::Known(ArrivalKind::Gone), json!(gone)));
    told.extend([returned(two), returned(three)]);
    assert_eq!(held, told);
}

/// A runner (of a pool) that is not its pool's active one is told to retire by its `claim`, at once, and by its `return`, and is handed nothing; its `retire` is taken, and leaves the active one active.
///
/// Scenario: an attempt is offered to the pool `main`. The runner `two` registers after `one`. `one` claims, with a wait of 30 seconds, returns the attempt, and retires. Then `two` retires, and `one` registers.
///
/// Expected behavior:
/// - `one`'s claim and return are each answered to retire, before any second passed, and the inbox holds nothing;
/// - `one`'s retire is taken, and `two` is active still; `two`'s leaves none active; and `one`'s register makes it active.
#[tokio::test]
async fn a_runner_that_is_not_active_is_told_to_retire_and_its_own_retire_changes_nothing() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    assert!(registered(&both, &both.pools(), 3, POOL, "two").await);
    let given = Given::new(&both, lease);

    let claim = answered(&both, &given, &claiming("one", Some(&[]), 30)).await;
    let back = returning(&given, "one", first.attempt_ref()).await;
    let (waited, held) = (given.waited(), inbox(&both).await);
    let mut taken = vec![(retiring(&given, "one").await, active(&both).await)];
    taken.push((retiring(&given, "two").await, active(&both).await));
    taken.push((registering(&given, "one").await, active(&both).await));
    both.remove().await;

    assert_eq!(
        claim,
        Ok(Some(ClaimAnswer::NotActive(NotActive::default())))
    );
    assert_eq!(back, Some(ReturnAnswer::NotActive(NotActive::default())));
    assert_eq!((waited, held), (0, vec![]));
    let acknowledged = Some(Acknowledged::default());
    assert_eq!(
        taken,
        [
            (acknowledged, Some(runner("two").id)),
            (acknowledged, None),
            (acknowledged, Some(runner("one").id)),
        ]
    );
}

/// A call that names a pool that its organisation does not have is answered none, whichever of the four it is, though another organisation has a pool of that id, with an offer (of an attempt) that waits for it; and changes nothing.
///
/// Scenario: an attempt is offered to `local`'s pool `main`, whose active runner is `one`. In the organisation `beta`, which has no pool, the runner `two` makes each of the four calls of the pool `main`.
///
/// Expected behavior:
/// - each is answered none, the claim before any second passed, and `beta`'s inbox holds nothing;
/// - `local`'s active runner is `one` still, whose claim is handed the attempt.
#[tokio::test]
async fn a_call_of_another_organisations_pool_is_answered_as_of_no_pool() {
    let (mut both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    both.within("beta");
    let given = Given::new(&both, lease);

    let claim = answered(&both, &given, &claiming("two", Some(&[]), 30)).await;
    let waited = given.waited();
    let back = returning(&given, "two", first.attempt_ref()).await;
    let others = [
        registering(&given, "two").await,
        retiring(&given, "two").await,
    ];
    let held = inbox(&both).await;
    both.within("local");
    let still = active(&both).await;
    let given = Given::new(&both, lease);
    let own = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    both.remove().await;

    assert_eq!((claim, waited), (Ok(None), 0));
    assert_eq!((back, others), (None, [None; 2]));
    assert_eq!(held, []);
    assert_eq!(still, Some(runner("one").id));
    assert_eq!(own, Ok(Some(hands(vec![handing(&first, 1)]))));
}

/// A `return` of an attempt that its pool has not claimed is taken, so that its runner (of a pool) removes it, and nothing is kept of it: one log line says that it named no claim of the pool's.
///
/// Scenario: an attempt is offered to the pool `main` and returned before any call claimed it, while the flow's log lines are kept; then a call claims it, and it is returned.
///
/// Expected behavior:
/// - both returns are taken;
/// - the first alone writes a log line, at `info`, with the organisation, the pool and the attempt;
/// - the claim is handed the attempt, and the inbox holds that it was claimed, and that it was returned after.
#[tokio::test]
async fn a_return_of_an_attempt_that_is_not_claimed_is_taken_and_is_one_log_line() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let given = Given::new(&both, lease);
    let logged = Captured::by(|kept| {
        let logger = tracing_subscriber::fmt().json().flatten_event(true);
        logger.with_writer(kept).finish()
    });

    let early = returning(&given, "one", first.attempt_ref()).await;
    let claim = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    let late = returning(&given, "one", first.attempt_ref()).await;
    let lines = logged.lines();
    drop(logged);
    let held = inbox(&both).await;
    both.remove().await;

    let acknowledged = Some(ReturnAnswer::Acknowledged(Acknowledged::default()));
    assert_eq!([early, late], [acknowledged; 2]);
    assert_eq!(claim, Ok(Some(hands(vec![handing(&first, 1)]))));
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["event"] == "flow.return")
        .map(|mut line| {
            line.as_object_mut().unwrap().remove("timestamp").unwrap();
            line
        })
        .collect();
    assert_eq!(
        lines,
        [json!({
            "level": "INFO",
            "event": "flow.return",
            "outcome": "not_claimed",
            "org": "local",
            "pool": "main",
            "card": first.card.to_string(),
            "turn": "1",
            "attempt": "1",
            "target": "firstorder_flow_application::pool::calls",
        })]
    );
    let kinds: Vec<_> = held.into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(
        kinds,
        [ArrivalKind::Claimed, ArrivalKind::Return].map(Open::Known)
    );
}
