// SPDX-License-Identifier: Apache-2.0
//! The forge's rest that a try's call begins, which leaves the performing of the effect whatever became of the try after the call: so that the engine asks nothing more of a forge that has just failed it.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Duration;

use board_ports::Store as _;
use board_ports::suite::{Stores as _, Twist, Twisted};
use flow_application::{
    EngineParts, Failed, Failure, KeptEffect, Landing, Performed, Rest, perform,
};
use landing_application::testing::found;
use pg::Timeouts;
use wire::landing::{ForgeFailure, PullState};

use super::super::advance::{accepted, elsewhere, unheld};
use super::super::{Both, at};
use super::{FAR, Held, again, card_of, linked, scripted, unlinked};
use crate::policy::policy;

/// Returns the rest that the forge's failure `failed` begins, which ends at `until` seconds.
pub(super) fn rest(failed: Failed, until: u32) -> Rest {
    Rest {
        failed,
        until: at(until),
    }
}

impl Both {
    /// Claims a lease at 0 s, makes at 5 s as many cards as `N`, each linked at 6 s to the pull of its number and to the one 100 past it, and advances each at 8 s, so that each owes the reading of its two pulls; and returns the effects in the order of the cards.
    async fn each_owing<const N: usize>(&mut self) -> [KeptEffect; N] {
        let lease = self.hold(0, None).await.unwrap().number;
        let cards = self.created(5, u32::try_from(N).unwrap()).await;
        for (card, n) in cards.iter().zip(1..) {
            self.written(6, &[linked(*card, n), linked(*card, n + 100)])
                .await;
            self.advanced(8, lease, *card).await;
        }
        let mut effects = self.owed(FAR).await;
        effects.sort_by_key(|effect| {
            let owes = card_of(effect.key);
            cards.iter().position(|card| *card == owes)
        });
        effects.try_into().unwrap()
    }
}

/// The rest that a try's call began leaves the performing beside what became of the try, whatever that is: the forge is away, whether or not the try is settled.
///
/// Scenario: a lock is waited for 200 ms. Six cards owe the reading of two pulls each from 8 s; the forge holds the first pull of each open, and does not answer for the second. Each effect is performed at 10 s, and meets something else once the forge is asked, or as its try is settled:
/// - the first's try ends by then, moved by hand;
/// - the second's is performed again at 200 s, over the same forge;
/// - a person removes both of the third's links;
/// - another unit holds the head of the organisation's log as the fourth's line is written;
/// - a policy is kept after each of the two reads that the fifth's settling makes of it;
/// - a policy is kept that states another board alone, and not the sixth's.
///
/// Expected behavior:
/// - the first is late, the second overtaken, the third and the sixth are owed no more, the fourth finds the head busy, and the fifth is left to its try's end, and due 10 s after it;
/// - each comes with the rest that the forge's silence began: until 70 s, a minute after the unit that was to settle the try; and the fifth's, whose unit read no time, until 250 s, a minute after the try's end;
/// - the newer try of the second comes with its own, until 260 s.
#[tokio::test]
async fn the_rest_leaves_the_performing_whatever_became_of_the_try() {
    let mut both = Both::create_with(Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(10),
    })
    .await;
    let [first, second, third, fourth, fifth, sixth] = both.each_owing().await;
    let other = both.created(9, 1).await[0];
    let silent = scripted(
        (1..=6)
            .flat_map(|n| {
                let open = Ok(found(n, PullState::Open));
                [(n, open), (n + 100, Err(ForgeFailure::Unreachable))]
            })
            .collect(),
    );
    let forge = Held::answering(silent.clone());

    let (late, moved) = tokio::join!(
        both.tries(10, first, &forge),
        forge.while_asked(
            both.empty
                .kept("UPDATE effects SET try_ends_at = '2027-01-01T00:00:10Z' WHERE tries = 1")
        )
    );
    moved.unwrap();
    let (overtaken, newer) = tokio::join!(
        both.tries(10, second, &forge),
        forge.while_asked(both.tries(200, second, &silent))
    );
    let removed = [3, 103].map(|n| unlinked(card_of(third.key), n));
    let (unlinked, ()) = tokio::join!(
        both.tries(10, third, &forge),
        forge.while_asked(both.written(10, &removed))
    );
    let held = both.writing(9, &[accepted(other)]).await;
    let busy = both.tries(10, fourth, &silent).await;
    both.board(9).finish(held).await.unwrap();
    // The unit that begins the try reads the policy in force twice, and nothing is kept after either.
    let after_each_read = [None, None, Some(policy()), None, Some(unheld())];
    let kept = Mutex::new(VecDeque::from(after_each_read));
    let twisted = Twisted::new(both.board(10), Twist::KeptAfterThePolicy(kept));
    let judged_twice = both.tries_on(twisted, fifth, &silent).await;
    let elsewhere = elsewhere();
    let (unjudged, _) = tokio::join!(
        both.tries(10, sixth, &forge),
        forge.while_asked(both.keep(&elsewhere))
    );
    both.remove().await;

    let away = |until| Some(rest(Failed::Unreachable, until));
    assert_eq!(late, (Ok(Performed::Late), away(70)));
    assert_eq!(overtaken, (Ok(Performed::Overtaken), away(70)));
    assert_eq!(newer, (Ok(again(260)), away(260)));
    assert_eq!(unlinked, (Ok(Performed::Settled), away(70)));
    assert_eq!(busy, (Err(Failure::HeadBusy), away(70)));
    assert_eq!(judged_twice, (Ok(again(200)), away(250)));
    assert_eq!(unjudged, (Ok(Performed::Settled), away(70)));
}

/// The rest that a try's call began is the caller's from before the try is settled: so that it has it where the performing is dropped there, as where it panics or is cut.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that says that it is limited until 2 000 s; as it answers, another unit holds the card's lock, and the performing is dropped while it waits for that lock. And so of another card, whose pull the forge does not answer for.
///
/// Expected behavior:
/// - the first's rest is until 2 000 s, as the forge named;
/// - the second's is until 250 s, a minute after its try's end, since its settling unit read no time.
#[tokio::test]
async fn the_rest_is_the_callers_before_the_try_is_settled() {
    let mut both = Both::create().await;
    let [limited, away] = both.each_owing().await;
    let forge = Held::answering(scripted(vec![
        (1, Err(ForgeFailure::Limited { until: at(2_000) })),
        (2, Err(ForgeFailure::Unreachable)),
    ]));

    let mut rests = Vec::new();
    for effect in [limited, away] {
        let parts = EngineParts {
            landing: Landing::new(forge.clone()).into(),
            ..both.parts(both.board(10))
        };
        let mut rest = None;
        let held = tokio::select! {
            performed = perform(&parts, effect.id, &mut rest) => {
                panic!("it was performed while the card was held: {performed:?}")
            }
            held = async {
                let card = card_of(effect.key);
                let held = forge.while_asked(both.locked(9, &[card])).await;
                both.empty.waiting().await;
                held
            } => held,
        };
        both.board(9).finish(held).await.unwrap();
        rests.push(rest);
    }
    both.remove().await;

    let named = Failed::Limited { until: at(2_000) };
    assert_eq!(
        rests,
        [
            Some(rest(named, 2_000)),
            Some(rest(Failed::Unreachable, 250)),
        ]
    );
}
