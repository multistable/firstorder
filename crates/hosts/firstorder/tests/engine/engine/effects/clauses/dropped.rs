// SPDX-License-Identifier: Apache-2.0
//! The clause of an act that its card owes no more before any try of it began, for an effect of every kind: the unit that would begin a try judges whether the card owes the act before the outside is asked, as the unit that settles one does, so the act is never performed.

use flow_application::{EffectKind, KeptEffect};
use wire::board::CardId;

use super::super::super::Both;
use super::super::super::advance::elsewhere;
use super::super::super::stalled::Stop;
use super::super::{FAR, card_of};
use super::{Says, outside};
use crate::policy::policy;

/// An engine that read which effects are due, and took up none yet.
const DUE_READ: Stop = Stop::Since("due_effects", 0);

/// What has a card owe an act no more.
#[derive(Clone, Copy, Debug)]
enum Drops {
    /// What a person does to the card, whose line makes the card due: so the next engine's advance finds it first.
    Person,
    /// A policy kept that states the card's board no longer. It writes no line of the card's, so no advance of the card comes, and the unit that would begin the act's try is the first to find it.
    Policy,
}

impl Both {
    /// Has `card` owe the act of `kind` no more, by `drops`, at `seconds`.
    async fn dropped(&self, kind: EffectKind, seconds: u32, card: CardId, drops: Drops) {
        match drops {
            Drops::Person => self.owes_no_more(kind, seconds, card).await,
            Drops::Policy => {
                self.keep(&elsewhere()).await;
            }
        }
    }

    /// Has two cards come to owe the act of `kind`, one after the other from `start` on, in seconds, and owe it no more by `drops`: the first between two engines, and the second as an engine is about to begin a try. Checks that neither act is performed, and that nothing is owed after either.
    async fn check_drops(&mut self, kind: EffectKind, drops: Drops, start: u32) {
        let outside = outside(kind, Says::One);

        let first = self.comes_to_owe(kind, start + 5).await;
        self.killed_over(start + 10, first, DUE_READ, &outside)
            .await;
        let killed: KeptEffect = self.owing().await;
        self.dropped(kind, start + 20, first, drops).await;
        self.works_over(None, &[start + 60], &outside).await;
        let after_the_kill = self.owed(FAR).await;
        self.keep(&policy()).await;
        let second = self.comes_to_owe(kind, start + 100).await;
        let meanwhile = async {
            let owed = self.owing().await;
            self.dropped(kind, start + 111, second, drops).await;
            owed
        };
        let frozen = self
            .frozen_over(start + 110, None, DUE_READ, &outside, meanwhile)
            .await;
        let after_the_freeze = self.owed(FAR).await;
        let outcomes = [
            self.outcomes(kind, first).await,
            self.outcomes(kind, second).await,
        ];

        let case = format!("{kind:?}, {drops:?}");
        let owed = [killed, frozen].map(|kept| (card_of(kept.key), kept.tries));
        assert_eq!(owed, [(first, 0), (second, 0)], "{case}");
        assert_eq!(outside.asked().len(), 0, "{case}");
        assert_eq!(outcomes, [[], []], "{case}");
        assert_eq!([after_the_kill, after_the_freeze], [[], []], "{case}");
    }
}

/// An act that its card owes no more before any try of it began is never performed, whether a person changed the card or a policy states its board no longer, and whether the next engine finds it so or the one that was about to begin the try.
///
/// Scenario: for each kind, by what a person does to the card from 0 s on, and by a policy kept that states another board alone from 200 s on. A card comes to owe the act 6 s in; an engine beats 10 s in, and dies once it has read that the act is due; the card owes the act no more from 20 s in, and another engine beats 60 s in. Then the tests' policy is kept again, and a second card comes to owe the act 101 s in; an engine beats 110 s in, and freezes once it has read that the act is due; the card owes the act no more from 111 s in, and the engine wakes and ends its beat.
///
/// Expected behavior:
/// - each card owed the act when it was dropped, with no try;
/// - the outside is never asked, no card's log holds a record of the act, and nothing is owed after.
#[tokio::test]
async fn an_act_dropped_before_any_try_began_is_never_performed() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        for (drops, start) in [(Drops::Person, 0), (Drops::Policy, 200)] {
            both.check_drops(kind, drops, start).await;
        }
        both.remove().await;
    }
}
