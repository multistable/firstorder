// SPDX-License-Identifier: Apache-2.0
//! The clause of an act that its card owes no more before any try of it began, for an effect of every kind: the unit that would begin a try judges whether the card owes the act before the outside is asked, as the unit that settles one does, so the act is never performed.

use flow_application::{EffectKind, KeptEffect};
use wire::board::CardId;

use super::super::super::Both;
use super::super::super::advance::elsewhere;
use super::super::super::stalled::Stop;
use super::super::FAR;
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

    /// Has a card come to owe the act of `kind`, and owe it no more by `drops`, once between two engines and once as an engine is about to begin a try of it; and checks that the act is never performed, over the stores of this test alone.
    async fn check_drops(mut self, kind: EffectKind, drops: Drops) {
        let outside = outside(kind, Says::One);

        let first = self.comes_to_owe(kind, 5).await;
        self.killed_over(10, first, DUE_READ, &outside).await;
        let killed: KeptEffect = self.owing().await;
        self.dropped(kind, 20, first, drops).await;
        self.works_over(None, &[60], &outside).await;
        let after_the_kill = self.owed(FAR).await;
        self.keep(&policy()).await;
        let second = self.comes_to_owe(kind, 100).await;
        let meanwhile = async {
            let owed = self.owing().await;
            self.dropped(kind, 111, second, drops).await;
            owed
        };
        let frozen = self
            .frozen_over(110, None, DUE_READ, &outside, meanwhile)
            .await;
        let after_the_freeze = self.owed(FAR).await;
        let outcomes = [
            self.outcomes(kind, first).await,
            self.outcomes(kind, second).await,
        ];
        self.remove().await;

        let case = format!("{kind:?}, {drops:?}");
        let owed = [(killed.card, killed.tries), (frozen.card, frozen.tries)];
        assert_eq!(owed, [(first, 0), (second, 0)], "{case}");
        assert_eq!(outside.asked().len(), 0, "{case}");
        assert_eq!(outcomes, [[], []], "{case}");
        assert_eq!([after_the_kill, after_the_freeze], [[], []], "{case}");
    }
}

/// An act that its card owes no more before any try of it began is never performed, whether a person changed the card or a policy states its board no longer, and whether the next engine finds it so or the one that was about to begin the try.
///
/// Scenario: for each kind, once by what a person does to the card and once by a policy kept that states another board alone, each over stores of its own: a card comes to owe the act at 6 s; an engine beats at 10 s, and dies once it has read that the act is due; the card owes the act no more from 20 s, and another engine beats at 60 s. Then the tests' policy is kept again, and a second card comes to owe the act at 101 s; an engine beats at 110 s, and freezes once it has read that the act is due; the card owes the act no more from 111 s, and the engine wakes and ends its beat.
///
/// Expected behavior:
/// - each card owed the act when it was dropped, with no try;
/// - the outside is never asked, neither card's log holds a record of the act, and nothing is owed after.
#[tokio::test]
async fn an_act_dropped_before_any_try_began_is_never_performed() {
    for kind in EffectKind::ALL {
        for drops in [Drops::Person, Drops::Policy] {
            let both = Both::create().await;
            Box::pin(both.check_drops(kind, drops)).await;
        }
    }
}
