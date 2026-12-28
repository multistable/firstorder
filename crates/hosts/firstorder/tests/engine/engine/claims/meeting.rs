// SPDX-License-Identifier: Apache-2.0
//! A pool's `claim` where another unit is at work: another `claim` of the pool, a pause, or a stop of an attempt that it finds; and what asks an attempt to go before its pool's next `claim`.

use board_ports::Store as _;
use flow_application::{
    AfterStop, Attempts as _, Claiming, Judged, Pausing, Resuming, Store as _, claim, pause,
    resume, stop,
};
use pg::TestDatabase;
use wire::board::ActorId;
use wire::flow::Loss;

use super::{
    Both, LAPSE, POOL, begun, claims, gone, handed, offered, order, returns, runner, stopped,
};
use crate::engine::card;

/// Returns once a session of `both`'s database waits for a lock.
async fn waiting(both: &Both) {
    let waiter = both.empty.waiter().await.unwrap();
    assert!(waiter.is_some(), "no unit came to wait");
}

/// Calls `claim` as the runner `one` in a unit at `seconds`, which says that the pool holds nothing, and returns the unit open, with the call's answer.
async fn open(both: &Both, seconds: u32) -> (pg::Transaction, Judged) {
    let board = both.board(seconds);
    let unit = board.begin().await.unwrap();
    let (main, one) = (POOL.parse().unwrap(), runner("one"));
    match claim(&board, &both.pools(), unit, &main, &one, Some(&[]))
        .await
        .unwrap()
    {
        Claiming::Judged(unit, judged) => (unit, judged),
        Claiming::NotActive | Claiming::NoSuchPool => panic!("the call was not judged"),
    }
}

/// Two calls of one pool at once never pass its slots: the second waits for the first, and then finds what it claimed.
///
/// Scenario: two attempts are offered to a pool of 1 slot. A unit claims, and stays open; another claims, and once it waits, the first is kept.
///
/// Expected behavior:
/// - the first is handed the attempt that was offered first;
/// - the second waits for it, and claims none: it is handed the first's again, since it says that the pool holds nothing.
#[tokio::test]
async fn of_two_claims_of_a_pool_at_once_the_second_waits_and_passes_no_slot() {
    let (both, lease) = begun(1).await;
    let [first, second] = [1, 2].map(|n| order(&both, n, 1));
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    assert!(offered(&both, &both.attempts(), 3, lease, &second).await);

    let (unit, one) = open(&both, 4).await;
    let (two, ()) = TestDatabase::both(claims(&both, 5, "one", Some(&[])), async {
        waiting(&both).await;
        both.board(4).finish(unit).await.unwrap();
    })
    .await;
    both.remove().await;

    assert_eq!(handed(&one), [vec![first.attempt_ref()], vec![]]);
    assert_eq!(handed(&two.unwrap()), [vec![], vec![first.attempt_ref()]]);
}

/// A pause waits for a claim that is at work, and while it stands no call is handed anything, a claim whose answer was lost among it, and is told all the same what is to go and what is gone; once the organisation is resumed, both are handed.
///
/// Scenario: three attempts are offered to a pool of 4 slots, and a claim takes them; a call names the second and the third. The second's turn is stopped, and a fourth attempt is offered. A call that says that the pool holds none stays open while the organisation is paused, and once the pause waits, is dropped. A call that names the second and not the third is made while the pause stands, and again after it is resumed.
///
/// Expected behavior:
/// - the pause waits for the open call, and stands once it is dropped;
/// - while it stands, the call is handed nothing, the second is to be removed, as stopped, and the third is gone, vanished;
/// - once resumed, the call is told the same, claims the fourth, and is handed the first again.
#[tokio::test]
async fn a_pause_waits_for_a_claim_and_then_hands_out_nothing_until_it_is_resumed() {
    let (both, lease) = begun(4).await;
    let [first, second, third, fourth] = [1, 2, 3, 4].map(|n| order(&both, n, 1));
    for order in [&first, &second, &third] {
        assert!(offered(&both, &both.attempts(), 2, lease, order).await);
    }
    claims(&both, 3, "one", Some(&[])).await.unwrap();
    let names = [second.attempt_ref(), third.attempt_ref()];
    claims(&both, 4, "one", Some(&names)).await.unwrap();
    stopped(&both, 5, lease, 2).await;
    assert!(offered(&both, &both.attempts(), 6, lease, &fourth).await);

    let (unit, _) = open(&both, 7).await;
    let (board, pools) = (both.board(8), both.pools());
    let begun = board.begin().await.unwrap();
    let pausing = pause(&board, &pools, begun, ActorId::numbered(1), "A bill.");
    let (paused, ()) = TestDatabase::both(pausing, async {
        waiting(&both).await;
        drop(unit);
    })
    .await;
    let unit = match paused.unwrap() {
        Pausing::Paused(unit, _) => unit,
        Pausing::Already(_) => panic!("the organisation was paused already"),
    };
    board.finish(unit).await.unwrap();
    let under_it = claims(&both, 9, "one", Some(&names[..1])).await.unwrap();
    let begun = board.begin().await.unwrap();
    let unit = match resume(&pools, begun).await.unwrap() {
        Resuming::Resumed(unit, _) => unit,
        Resuming::NotPaused => panic!("the organisation was not paused"),
    };
    board.finish(unit).await.unwrap();
    let after = claims(&both, 11, "one", Some(&names[..1])).await.unwrap();
    both.remove().await;

    assert_eq!(handed(&under_it), [vec![], vec![]]);
    assert_eq!(
        handed(&after),
        [vec![fourth.attempt_ref()], vec![first.attempt_ref()]]
    );
    for judged in [under_it, after] {
        assert_eq!(judged.stopped, [second.attempt_ref()]);
        assert_eq!(judged.lapsed, []);
        assert_eq!(judged.gone, [gone(third.attempt_ref(), Loss::Vanished)]);
    }
}

/// A stop and a claim of one offer (of an attempt) at once end one way or the other: where the stop came first, the call passes the offer over, and it is withdrawn (of an offer); where the claim did, the stop waits for it, and asks the claimed attempt to go.
///
/// Scenario: an attempt is offered to a pool of 1 slot. A unit locks it as the engine does before it stops it; a call claims; and the unit stops it and is kept. The attempt is offered again. A unit claims it and stays open; the engine's locks it, and once it waits, the claim is kept, and the engine's stops it. A call names the attempt.
///
/// Expected behavior:
/// - the first call is handed nothing, and waits for none, and no attempt of the card is left after the stop;
/// - the second is handed the attempt, the stop leaves it, and the last call is told to remove it, as stopped.
#[tokio::test]
async fn a_stop_and_a_claim_of_one_offer_at_once_end_one_way_or_the_other() {
    let (both, lease) = begun(1).await;
    let (first, attempts) = (order(&both, 1, 1), both.attempts());
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let board = both.board(3);

    let unit = both.locked(3, &[card(1)]).await;
    let (unit, kept) = attempts.lock_attempts(unit, card(1)).await.unwrap();
    let passed = claims(&both, 4, "one", Some(&[])).await.unwrap();
    let unit = both.flow().fence(unit, lease).await.unwrap();
    let unit = match stop(&board, &attempts, unit, &kept[0]).await.unwrap() {
        AfterStop::Withdrawn(unit) => unit,
        AfterStop::Leaving(_, _) => panic!("a pool claimed the offer"),
    };
    board.finish(unit).await.unwrap();
    assert!(offered(&both, &both.attempts(), 5, lease, &first).await);
    let (unit, claimed) = open(&both, 6).await;
    let ((), ()) = TestDatabase::both(stopped(&both, 7, lease, 1), async {
        waiting(&both).await;
        both.board(6).finish(unit).await.unwrap();
    })
    .await;
    let names = [first.attempt_ref()];
    let told = claims(&both, 8, "one", Some(&names)).await.unwrap();
    both.remove().await;

    assert_eq!(passed, Judged::default());
    assert_eq!(handed(&claimed), [names.to_vec(), vec![]]);
    assert_eq!(
        told,
        Judged {
            stopped: names.to_vec(),
            ..Judged::default()
        }
    );
}

/// A claim that lapses while the return of its attempt goes unanswered is never handed out again, whether or not the program took the return: its pool is told to remove the attempt while it names it, and once it names it no more, the attempt is gone, lapsed.
///
/// Scenario: twice, an attempt is offered to a pool of 1 slot, claimed, and returned before any call listed it, and the runner is never answered: the first time the program never took the return, and the second it did. The claim lapses, by hand. A call names the attempt, whose Job its runner removes only once its return is answered, and a call then says that the pool holds none.
///
/// Expected behavior:
/// - each time, the first call is told to remove the attempt, as lapsed, and the second finds it gone, lapsed;
/// - neither is handed anything.
#[tokio::test]
async fn a_claim_that_lapses_while_its_return_goes_unanswered_is_never_handed_again() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    let names = [first.attempt_ref()];
    let mut told = Vec::new();
    for taken in [false, true] {
        assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
        claims(&both, 3, "one", Some(&[])).await.unwrap();
        if taken {
            returns(&both, 4, "one", names[0]).await.unwrap();
        }
        both.empty.kept(LAPSE).await.unwrap();
        told.push(claims(&both, 5, "one", Some(&names)).await.unwrap());
        told.push(claims(&both, 6, "one", Some(&[])).await.unwrap());
        both.empty.kept(super::DROP).await.unwrap();
    }
    both.remove().await;

    let lapsed = Judged {
        lapsed: names.to_vec(),
        ..Judged::default()
    };
    let gone = Judged {
        gone: vec![gone(names[0], Loss::Lapsed)],
        ..Judged::default()
    };
    assert_eq!(told, [lapsed.clone(), gone.clone(), lapsed, gone]);
}
