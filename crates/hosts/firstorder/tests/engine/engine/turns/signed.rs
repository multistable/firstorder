// SPDX-License-Identifier: Apache-2.0
//! The signature of each attempt's work order: the engine signs what it kept, once it kept it, no pool claims an offer (of an attempt) that is not signed, and an order whose last time nears is written anew and signed again.

use board_ports::Store as _;
use flow_application::{
    Advanced, Attempt, Attempts as _, EngineParts, Failure, advance, hold_lease,
};
use flow_infrastructure::PostgresCell;
use wire::access::{KeyId, Signature, Signatures, Unsigned};
use wire::board::CardId;
use wire::flow::{HandedClaim, ReturnedLoss, WorkOrder};

use super::whole::{Program, handed, kinds};
use crate::engine::advance::UNREAD;
use crate::engine::arrivals::reference;
use crate::engine::at;
use crate::engine::claims::begun;
use crate::engine::offers::{EngineKey, signed_order};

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
            access: parts.access,
            landing: parts.landing,
            signatures,
            organisation: parts.organisation,
            actor: parts.actor,
        };
        advance(&parts, self.lease, card, &UNREAD).await
    }

    /// Returns the claims that a call of the runner `one`, which says that its pool holds nothing, is handed.
    async fn handed_out(&mut self) -> Vec<HandedClaim> {
        self.claims(&[]).await.claims
    }
}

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
/// - the first of the two advances changes nothing, and the second answers as any that waits;
/// - the claim is handed the first card's attempt, whose order is signed, and is the first in all but its last time, a day after it was written anew.
#[tokio::test]
async fn an_offer_whose_last_time_nears_is_written_anew_and_signed_again_in_its_place() {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let (card, other) = (program.waiting().await, program.waiting().await);
    program.advances(card).await;
    let offered = program.seconds;
    program.advances(other).await;
    let read = async |program: &Program| {
        let unit = program.both.locked(0, &[card]).await;
        let read = program.both.attempts().offer_of(unit, card).await;
        let (unit, offer) = read.unwrap();
        program.both.board(0).finish(unit).await.unwrap();
        offer.unwrap()
    };

    let first = read(&program).await;
    program.seconds = offered + ANEW - 2;
    let early = program.both.due(program.seconds + 1).await;
    let mut waits = vec![program.advances(card).await];
    let same = read(&program).await;
    let due = program.both.due(program.seconds + 1).await;
    waits.push(program.advances(card).await);
    let written = program.seconds;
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
