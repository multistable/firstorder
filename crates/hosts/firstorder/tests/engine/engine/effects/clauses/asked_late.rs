// SPDX-License-Identifier: Apache-2.0
//! The clause of an ask that comes later than its try allows, for an effect of every kind: an engine that froze once it kept that a try began, and before it asked the outside, asks when it wakes. A newer try was settled by then, as here, or still runs, so that two asks are outside at once. Nothing looks at the row between the two, so what makes such an ask safe is its kind's to say; and what holds of every kind is that nothing of its answer is kept.

use flow_application::EffectKey;

use super::super::super::Both;
use super::super::super::stalled::Stop;
use super::super::FAR;
use super::{Lost, Recorded, Says, after_a_loss, lost, of_every_kind, outside};

/// An engine whose try began, and which has not asked the outside yet: it finished the unit that began the try.
const BEGAN: Stop = Stop::Since("keep_effect", 1);

impl Both {
    /// Has an engine begin at 10 s a try of the act known by `key`, freeze before it asks an outside that answers one way, and wake once `meanwhile` has ended. Checks that it asks once it wakes, and not before, and that its beat leaves what is owed, and what stands recorded of the act, as they were.
    async fn check_asks_late(&self, key: EffectKey, meanwhile: impl Future<Output = ()>) {
        let late = outside(key.kind(), Says::One);
        let kept = async || (self.owed(FAR).await, self.outcomes(key).await);

        let (unasked, asleep) = self
            .frozen_over(10, None, BEGAN, &late, async {
                meanwhile.await;
                (late.asked(), kept().await)
            })
            .await;
        let woken = kept().await;

        assert_eq!((unasked, late.asked()), (0, 1), "{key:?}");
        assert_eq!(woken, asleep, "{key:?}");
    }
}

/// An engine that froze once it kept that a try began, and before it asked, asks when it wakes, though a newer try was settled meanwhile, or the act was given up, and nothing of the answer is kept.
///
/// Scenario: for each kind, something comes to owe the act at 6 s. An engine begins a try of it at 10 s, and freezes before it asks an outside that answers one way; meanwhile another engine beats as the act may be tried again, over an outside that answers it another way; then the first wakes, and its beat ends.
///
/// Expected behavior:
/// - the first engine's outside is asked once it wakes, and not before;
/// - what the second engine's try brought back stands recorded, once, or that the second engine gave the act up, and nothing of the first's;
/// - what is owed is as the second engine left it.
#[tokio::test]
async fn an_engine_that_froze_before_it_asked_asks_late_and_keeps_nothing_after_a_newer_try() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;

        let newer = outside(kind, Says::Another);
        let meanwhile = async {
            let next = both.next_try().await;
            both.works_over(None, &[next], &newer).await;
        };
        Box::pin(both.check_asks_late(key, meanwhile)).await;
        both.check_settled().await;
        let outcomes = both.outcomes(key).await;
        both.remove().await;

        assert_eq!(outcomes, after_a_loss(key, Says::Another), "{kind:?}");
    })
    .await;
}

/// An engine that froze once it kept that a try began, and before it asked, asks when it wakes, though the act is owed no more, and nothing of the answer is kept.
///
/// Scenario: for each kind, something comes to owe the act at 6 s. An engine begins a try of it at 10 s, and freezes before it asks an outside that answers; meanwhile the act is owed no more from 20 s, and another engine beats at 60 s, by when a card's advance removes the effect's row, and as the act may be tried again, when a consent's act is given up; then the first wakes, and its beat ends.
///
/// Expected behavior:
/// - the outside is asked once the first engine wakes, and not before;
/// - of a card's act no record stands, and of a consent's that it was given up; and nothing is owed.
#[tokio::test]
async fn an_engine_that_froze_before_it_asked_asks_late_and_keeps_nothing_of_an_act_owed_no_more() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;

        let newer = outside(kind, Says::Another);
        let meanwhile = async {
            both.owes_no_more(20, key).await;
            let next = both.next_try().await;
            both.works_over(None, &[60, next], &newer).await;
        };
        Box::pin(both.check_asks_late(key, meanwhile)).await;
        let (owed, outcomes) = (both.owed(FAR).await, both.outcomes(key).await);
        both.remove().await;

        let left = match lost(kind) {
            Lost::Repeats => Recorded::default(),
            Lost::GivesUp => after_a_loss(key, Says::Another),
        };
        assert_eq!(owed, [], "{kind:?}");
        assert_eq!((outcomes, newer.asked()), (left, 0), "{kind:?}");
    })
    .await;
}
