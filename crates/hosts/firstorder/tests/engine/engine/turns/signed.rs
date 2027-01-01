// SPDX-License-Identifier: Apache-2.0
//! The signature of each attempt's work order: the engine signs what it kept, once it kept it, no pool claims an offer (of an attempt) that is not signed, an engine that claims the lease finds one that no engine signed, and an order whose last time nears is written anew and signed again.

use board_ports::Store as _;
use flow_application::{
    Advanced, Attempt, Attempts as _, EngineParts, Failure, LeaseNumber, Looking, Store as _,
    advance, hold_lease, make_unsigned_due,
};
use flow_infrastructure::PostgresCell;
use flow_ports::KeptOffer;
use flow_processes::{Calls, NotAdvanced, Rotation, beat};
use landing_application::testing::Scripted;
use wire::access::{KeyId, KnownKeys, Signature, Signatures, Unsigned};
use wire::board::CardId;
use wire::flow::{HandedClaim, ReturnedLoss, WorkOrder};

use super::whole::{Program, handed, kinds};
use crate::engine::arrivals::reference;
use crate::engine::claims::begun;
use crate::engine::offers::{EngineKey, signed_order};
use crate::engine::{MANY, at, each};

/// How long after its offer an attempt may be started, in seconds: a day.
const DAY: u32 = 86_400;

/// How long after its offer the work order of an attempt that nobody claims is written anew, in seconds: an hour before the day ends.
const ANEW: u32 = 82_800;

/// A key that claims the engine's lease for another engine as it is asked for a signature, and then signs as the tests' engine's own does.
struct Overtaken {
    /// The cell's side of the flow's store, at a time by which the lease has run out.
    cell: PostgresCell,
    /// The tests' engine's key.
    key: EngineKey,
}

impl Signatures for Overtaken {
    fn signing_key(&self) -> &KeyId {
        self.key.signing_key()
    }

    async fn sign(&self, message: &[u8]) -> Result<Signature, Unsigned> {
        assert!(hold_lease(&self.cell, None).await.unwrap().is_some());
        self.key.sign(message).await
    }
}

impl KnownKeys for Overtaken {
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool {
        self.key.holds(key, message, signature)
    }
}

impl Program {
    /// Has the engine advance `card` with the key `signatures` in the place of its own, and returns what it answered.
    async fn advances_by(
        &mut self,
        card: CardId,
        signatures: impl Signatures,
    ) -> Result<Advanced, Failure> {
        let seconds = self.next();
        let parts = self.both.parts(self.both.board(seconds));
        let parts = EngineParts {
            board: parts.board,
            flow: parts.flow,
            attempts: parts.attempts,
            effects: parts.effects,
            access: parts.access,
            landing: parts.landing,
            exchange: parts.exchange,
            signatures,
            organisation: parts.organisation,
            actor: parts.actor,
        };
        advance(&parts, self.lease, card).await
    }

    /// Returns the offer (of an attempt) of `card`, as the store keeps it.
    pub(in crate::engine) async fn offer(&self, card: CardId) -> KeptOffer {
        let unit = self.both.locked(0, &[card]).await;
        let read = self.both.attempts().offer_of(unit, card).await;
        let (unit, offer) = read.unwrap();
        // Finished, and not dropped, as `Program::kept` says.
        self.both.board(0).finish(unit).await.unwrap();
        offer.unwrap()
    }

    /// Returns the claims that a call of the runner `one`, which says that its pool holds nothing, is handed.
    async fn handed_out(&mut self) -> Vec<HandedClaim> {
        self.claims(&[]).await.claims
    }

    /// Has an engine of a release that signs nothing, which has the program's lease, begin the turn of `card`, follow the log to its end, and keep the card due at no time, as that release keeps one whose offer (of an attempt) stands.
    async fn leaves_unsigned(&mut self, card: CardId) {
        let unsigned = self.advances_by(card, EngineKey::away()).await;
        assert_eq!(unsigned, Err(Failure::NoSignature));
        let seconds = self.next();
        self.both.follow(seconds, self.lease, MANY).await;
        let (seconds, flow) = (self.next(), self.both.flow());
        let unit = self.both.locked(seconds, &[card]).await;
        let unit = flow.fence(unit, self.lease).await.unwrap();
        let unit = flow.keep_due(unit, card, None).await.unwrap();
        self.both.board(seconds).finish(unit).await.unwrap();
    }

    /// Has the engine that signs, whose lease is numbered `mine` or that has none, beat at `seconds`, from which the program goes on, and returns each card that it advanced, with what the advance answered.
    async fn beats(&mut self, seconds: u32, mine: &mut Option<LeaseNumber>) -> Answers {
        self.seconds = seconds;
        let engine = self.both.engine(seconds, &Scripted::default());
        let (mut calls, rotation) = (Calls::default(), &mut Rotation::default());
        let beaten = beat(&engine, mine, &mut calls, rotation).await;
        let worked = each(beaten).into_iter();
        worked.flat_map(|(_, did)| did.advanced).collect()
    }
}

/// What the advance of each card of a beat answered, in order.
type Answers = Vec<(CardId, Result<Advanced, NotAdvanced>)>;

/// Returns the work order of the one claim of `claims`, as it reads, once it was handed as the tests' engine signs it.
fn signed_one(claims: &[HandedClaim]) -> WorkOrder {
    let [claim] = claims else {
        panic!("one claim: {claims:?}")
    };
    let order = claim.work_order.read().unwrap();
    assert_eq!(claim.signed_order, Some(signed_order(&order)));
    order
}

/// The engine signs the work order of each attempt that it offers, the first of a turn and the next, and a claim is handed the text that was signed, with the signature and the id of the key.
///
/// Scenario: a card waits to start. The engine begins its turn, the pool claims the attempt and returns it, crashed, the engine takes both and offers the next attempt, and the pool claims that.
///
/// Expected behavior:
/// - each claim is handed its order twice, as an object and as the text that the engine kept, whose signature by the engine's key is beside it;
/// - the two orders are of the attempts 1 and 2.
#[tokio::test]
async fn each_offers_work_order_is_signed_and_its_claim_is_handed_what_was_signed() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;

    program.advances(card).await;
    let first = program.handed_out().await;
    program
        .returns(reference(1, 1), ReturnedLoss::Crashed)
        .await;
    program.takes(card).await;
    program.advances(card).await;
    let next = program.handed_out().await;
    program.both.remove().await;

    let orders = [first, next].map(|claims| signed_one(&claims));
    assert_eq!(
        orders.map(|order| order.attempt_ref()),
        [reference(1, 1), reference(1, 2)]
    );
}

/// An offer (of an attempt) whose signature failed stands, and is claimed by no pool until a later advance of its card has it signed: no unsigned order is ever handed out, and nothing of the turn is lost.
///
/// Scenario: a card waits to start, and the engine's key is away. The engine advances the card, the pool claims, naming nothing, and then both again. The key is back, the engine advances the card, and the pool claims.
///
/// Expected behavior:
/// - each of the two advances fails for want of a signature; the turn began once, its attempt stands as offered, each call is handed nothing, and the card is due since the first, and its due time is not moved by the second;
/// - the third advance waits for no time, as of any attempt that stands offered; the claim is then handed the order, signed, as it was first written, and the card is next due an hour before the order's last time.
#[tokio::test]
async fn an_offer_that_is_not_signed_is_claimed_by_no_pool_until_a_later_advance_signs_it() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    let before = program.both.entries(card).await.len();

    let mut failed = Vec::new();
    for _ in 0..2 {
        let advanced = program.advances_by(card, EngineKey::away()).await;
        failed.push((advanced, handed(&program.claims(&[]).await)));
    }
    let offered = program.seconds - 3;
    let due = [
        program.both.due(offered - 1).await,
        program.both.due(offered).await,
    ];
    let wrote = program.both.entries(card).await.split_off(before);
    let stands = program.kept(card).await;
    let signs = program.advances(card).await;
    let anew = [
        program.both.due(offered + ANEW - 1).await,
        program.both.due(offered + ANEW).await,
    ];
    let order = signed_one(&program.handed_out().await);
    program.both.remove().await;

    let nothing = (Err(Failure::NoSignature), vec![]);
    assert_eq!(failed, [nothing.clone(), nothing]);
    assert_eq!(due, [vec![], vec![card]]);
    let wrote: Vec<_> = wrote.into_iter().map(|entry| entry.event).collect();
    assert_eq!(kinds(&wrote), ["turn.started"]);
    let stands: Vec<_> = stands.iter().map(|kept| (kept.attempt, kept.is)).collect();
    assert_eq!(stands, [(reference(1, 1), Attempt::Offered)]);
    assert_eq!(signs, Advanced::Waits { until: None });
    assert_eq!(order.not_after, at(offered + DAY));
    assert_eq!(anew, [vec![], vec![card]]);
}

/// The work order of an offer (of an attempt) that no pool claimed is written anew an hour before its last time, the same but for that time, and is signed again; and the offer keeps its place among those that wait.
///
/// Scenario: the turns of two cards are begun, one after the other, for a pool with one slot of a build. An hour before the first order's last time, the engine advances that card a second too early, by the due time that it keeps, and then at that time; and the pool claims.
///
/// Expected behavior:
/// - the card is due an hour before the order's last time, and not a second before; and, once the order is written anew, an hour before the new one's;
/// - the first of the two advances changes nothing, and the second answers as any that waits, and leaves when the turn asked as it was;
/// - the claim is handed the first card's attempt, whose order is signed, and is the first in all but its last time, a day after it was written anew.
#[tokio::test]
async fn an_offer_whose_last_time_nears_is_written_anew_and_signed_again_in_its_place() {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let (card, other) = (program.waiting().await, program.waiting().await);
    program.advances(card).await;
    let offered = program.seconds;
    program.advances(other).await;

    let first = program.offer(card).await;
    program.seconds = offered + ANEW - 2;
    let early = program.both.due(program.seconds + 1).await;
    let mut waits = vec![program.advances(card).await];
    let same = program.offer(card).await;
    let due = program.both.due(program.seconds + 1).await;
    waits.push(program.advances(card).await);
    let written = program.seconds;
    let queued = program.offer(card).await.queued;
    let again = [
        program.both.due(written + ANEW - 1).await,
        program.both.due(written + ANEW).await,
    ];
    let order = signed_one(&program.handed_out().await);
    program.both.remove().await;

    assert_eq!(written, offered + ANEW);
    assert_eq!((early, due), (vec![], vec![card]));
    assert_eq!(waits, [(); 2].map(|()| Advanced::Waits { until: None }));
    assert_eq!((same.is_signed, &same), (true, &first));
    assert_eq!((queued, queued.asked), (first.queued, at(offered)));
    assert_eq!(first.order.not_after, at(offered + DAY));
    let anew = WorkOrder {
        not_after: at(written + DAY),
        ..first.order
    };
    assert_eq!(order, anew);
    assert_eq!(again, [vec![other], vec![other, card]]);
}

/// An engine whose lease another claimed while its order was being signed keeps no signature: the offer (of an attempt) stays unsigned, for the engine that has the lease to sign.
///
/// Scenario: a card waits to start. As the engine that begins its turn asks for the signature, another engine claims the lease, which has run out by then. The pool claims, naming nothing; a third engine claims the lease once that has run out too, and advances the card; and the pool claims again.
///
/// Expected behavior:
/// - the first engine answers that it is superseded, and the first call is handed nothing;
/// - the second waits for no time, and the second call is handed the attempt, signed.
#[tokio::test]
async fn an_engine_whose_lease_another_claimed_meanwhile_keeps_no_signature() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    let overtaken = Overtaken {
        cell: program.both.cell(1_000),
        key: EngineKey::held(),
    };

    let superseded = program.advances_by(card, overtaken).await;
    // The superseded unit was dropped, and may hold the attempt that the next claim is for.
    program.both.until_free().await;
    let nothing = handed(&program.claims(&[]).await);
    program.lease = program.both.hold(2_000, None).await.unwrap().number;
    let signs = program.advances(card).await;
    let order = signed_one(&program.handed_out().await);
    program.both.remove().await;

    assert_eq!(superseded, Ok(Advanced::Superseded));
    assert_eq!(nothing, []);
    assert_eq!(signs, Advanced::Waits { until: None });
    assert_eq!(order.attempt_ref(), reference(1, 1));
}

/// An offer (of an attempt) that an engine of a release before left with no signature, its card due at no time, is signed in the first beat of an engine that signs: that engine looks for such an offer as it claims the lease, and waits for no line (of the log) and no due time to bring it to the card.
///
/// Scenario: on a database that ran every migration, an engine that signs nothing begins a card's turn, follows the log and keeps the card due at no time, and the pool claims. An engine that signs beats at 100 s, once the first's lease ran out, and the pool claims again.
///
/// Expected behavior:
/// - before that beat, no card is due, however late, and the call is handed nothing;
/// - the beat advances the card, which waits for no time, and the call after it is handed the attempt, signed.
#[tokio::test]
async fn an_offer_that_no_engine_signed_is_signed_in_the_first_beat_of_one_that_signs() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.leaves_unsigned(card).await;
    let before = (program.both.due(10 * DAY).await, program.handed_out().await);

    let advanced = program.beats(100, &mut None).await;
    let claims = program.handed_out().await;
    program.both.remove().await;

    assert_eq!(before, (vec![], vec![]));
    assert_eq!(advanced, [(card, Ok(Advanced::Waits { until: None }))]);
    assert_eq!(signed_one(&claims).attempt_ref(), reference(1, 1));
}

/// A look for the offers (of an attempt) that no engine signed is fenced for its engine's lease: once another engine claimed a later one, it makes no card due, and answers so.
///
/// Scenario: an engine that signs nothing leaves the offer of a card with its card due at no time. Another claims the lease at 100 s, once the first's ran out; at 101 s, the first looks for its own lease, and then the other for the later one.
///
/// Expected behavior:
/// - the first look answers that the lease is another's, and no card is due after it, however late;
/// - the second answers that it looked, and the card is due since that look, and not a second before.
#[tokio::test]
async fn a_look_for_a_lease_that_another_engine_claimed_since_makes_no_card_due() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.leaves_unsigned(card).await;
    let both = &program.both;
    let later = both.hold(100, None).await.unwrap().number;
    let look = async |lease| {
        let (board, flow) = (both.board(101), both.flow());
        make_unsigned_due(&board, &flow, &both.attempts(), lease).await
    };

    let superseded = look(program.lease).await;
    let after = both.due(10 * DAY).await;
    let looked = look(later).await;
    let due = [both.due(100).await, both.due(101).await];
    program.both.remove().await;

    assert_eq!((superseded, after), (Ok(Looking::Superseded), vec![]));
    assert_eq!((looked, due), (Ok(Looking::Looked), [vec![], vec![card]]));
}

/// An engine looks for the offers (of an attempt) that no engine signed under each lease that it claims: one that an engine of a release before left while it had the lease between two of this one's is signed under the second.
///
/// Scenario: an engine that signs nothing leaves the offer of a card, as the test before does. An engine that signs beats at 100 s. The first claims the lease at 200 s, once that ran out, and leaves the offer of another card so. The second beats at 300 s, with the lease that it had, which ran out, and the pool claims.
///
/// Expected behavior:
/// - the first beat advances the first card alone, and the second the second alone;
/// - the call is handed the attempts of both, each signed.
#[tokio::test]
async fn each_lease_that_an_engine_claims_has_it_sign_what_no_engine_signed() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.leaves_unsigned(card).await;

    let mut mine = None;
    let first = program.beats(100, &mut mine).await;
    program.seconds = 200;
    program.lease = program.both.hold(200, None).await.unwrap().number;
    let other = program.waiting().await;
    program.leaves_unsigned(other).await;
    let second = program.beats(300, &mut mine).await;
    let claims = program.handed_out().await;
    program.both.remove().await;

    let waits = |card| [(card, Ok(Advanced::Waits { until: None }))];
    assert_eq!((first, second), (waits(card).into(), waits(other).into()));
    let orders = claims.chunks(1).map(signed_one);
    let cards: Vec<_> = orders.map(|order| order.card).collect();
    assert_eq!(cards, [card, other]);
}
