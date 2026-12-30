// SPDX-License-Identifier: Apache-2.0
//! The clause of an ask that comes later than its try allows, for an effect of every kind: an engine that froze once it kept that a try began, and before it asked the outside, asks when it wakes. A newer try was settled by then, as here, or still runs, so that two asks are outside at once. Nothing looks at the row between the two, so what makes such an ask safe is its kind's to say; and what holds of every kind is that nothing of its answer is kept.

use flow_application::EffectKind;
use wire::board::CardId;

use super::super::super::Both;
use super::super::super::stalled::Stop;
use super::super::FAR;
use super::{Says, outcome, outside};

/// An engine whose try began, and which has not asked the outside yet: it finished the unit that began the try.
const BEGAN: Stop = Stop::Since("keep_effect", 1);

impl Both {
    /// Has an engine begin at 10 s a try of the act of `kind` that `card` owes, freeze before it asks an outside that answers one way, and wake once `meanwhile` has ended. Checks that it asks once it wakes, and not before, and that its beat leaves what is owed, and what is recorded of the act on the card's log, as they were.
    async fn check_asks_late(
        &self,
        kind: EffectKind,
        card: CardId,
        meanwhile: impl Future<Output = ()>,
    ) {
        let late = outside(kind, Says::One);
        let kept = async || (self.owed(FAR).await, self.outcomes(kind, card).await);

        let (unasked, asleep) = self
            .frozen_over(10, None, BEGAN, &late, async {
                meanwhile.await;
                (late.asked().len(), kept().await)
            })
            .await;
        let woken = kept().await;

        assert_eq!((unasked, late.asked().len()), (0, 1), "{kind:?}");
        assert_eq!(woken, asleep, "{kind:?}");
    }
}

/// An engine that froze once it kept that a try began, and before it asked, asks when it wakes, though a newer try was settled meanwhile, and nothing of the answer is kept.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. An engine begins a try of it at 10 s, and freezes before it asks an outside that answers one way; meanwhile another engine beats as the act may be tried again, over an outside that answers it another way; then the first wakes, and its beat ends.
///
/// Expected behavior:
/// - the first engine's outside is asked once it wakes, and not before;
/// - the card's log holds what the second engine's try brought back, once, and nothing of the first's;
/// - what is owed is as the second engine left it.
#[tokio::test]
async fn an_engine_that_froze_before_it_asked_asks_late_and_keeps_nothing_after_a_newer_try() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;

        let newer = outside(kind, Says::Another);
        let meanwhile = async {
            let next = both.next_try().await;
            both.works_over(None, &[next], &newer).await;
        };
        Box::pin(both.check_asks_late(kind, card, meanwhile)).await;
        both.check_settled().await;
        let outcomes = both.outcomes(kind, card).await;
        both.remove().await;

        assert_eq!(outcomes, outcome(kind, Says::Another), "{kind:?}");
    }
}

/// An engine that froze once it kept that a try began, and before it asked, asks when it wakes, though the card owes the act no more, and nothing of the answer is kept.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. An engine begins a try of it at 10 s, and freezes before it asks an outside that answers; meanwhile the card owes the act no more from 20 s, and another engine beats at 60 s, and removes the effect's row; then the first wakes, and its beat ends.
///
/// Expected behavior:
/// - the outside is asked once the first engine wakes, and not before;
/// - the card's log holds no record of the act, and nothing is owed.
#[tokio::test]
async fn an_engine_that_froze_before_it_asked_asks_late_and_keeps_nothing_of_an_act_owed_no_more() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;

        let newer = outside(kind, Says::Another);
        let meanwhile = async {
            both.owes_no_more(kind, 20, card).await;
            both.works_over(None, &[60], &newer).await;
        };
        Box::pin(both.check_asks_late(kind, card, meanwhile)).await;
        let (owed, outcomes) = (both.owed(FAR).await, both.outcomes(kind, card).await);
        both.remove().await;

        assert_eq!(owed, [], "{kind:?}");
        assert_eq!(outcomes, [], "{kind:?}");
    }
}
