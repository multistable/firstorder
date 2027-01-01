// SPDX-License-Identifier: Apache-2.0
//! The clause of an act that is owed no more before any try of it began, for an effect of every kind: the unit that would begin a try judges whether the act is owed before the outside is asked, as the unit that settles one does, so the act is never performed.

use access_application::ConsentOutcome;
use flow_application::{EffectKey, EffectKind, KeptEffect};

use super::super::super::Both;
use super::super::super::advance::elsewhere;
use super::super::super::stalled::Stop;
use super::super::FAR;
use super::{Recorded, Says, of_every_kind, outside};
use crate::policy::policy;

/// An engine that read which effects are due, and took up none yet.
const DUE_READ: Stop = Stop::Since("due_effects", 0);

/// What has an act be owed no more.
#[derive(Clone, Copy, Debug)]
enum Drops {
    /// What a person does. Of a card, it writes a line, which makes the card due: so the next engine's advance finds it first. Of a consent's member, it writes none that the engine reads, and the unit that would begin the act's try is the first to find it.
    Person,
    /// A policy kept that states the card's board no longer. It writes no line of the card's, so no advance of the card comes, and the unit that would begin the act's try is the first to find it.
    Policy,
}

/// Returns what has an act of `kind` be owed no more, each with the second from which a test has it so: no policy takes from a consent's member the right that a grant gives.
const fn ways(kind: EffectKind) -> &'static [(Drops, u32)] {
    match kind {
        EffectKind::ReadPulls => &[(Drops::Person, 0), (Drops::Policy, 200)],
        EffectKind::BindInstallation => &[(Drops::Person, 0)],
    }
}

/// Returns what stands recorded of an act of `kind` that was owed no more before any try of it began: nothing of a card's, and of a consent's that its member may not bind.
fn unperformed(kind: EffectKind) -> Recorded {
    let ended = match kind {
        EffectKind::ReadPulls => None,
        EffectKind::BindInstallation => Some(ConsentOutcome::NoRight),
    };
    Recorded {
        lines: vec![],
        ended,
    }
}

impl Both {
    /// Has the act known by `key` be owed no more, by `drops`, at `seconds`.
    async fn dropped(&self, seconds: u32, key: EffectKey, drops: Drops) {
        match drops {
            Drops::Person => self.owes_no_more(seconds, key).await,
            Drops::Policy => {
                self.keep(&elsewhere()).await;
            }
        }
    }

    /// Has two cards, or two consents, come to owe the act of `kind`, one after the other from `start` on, in seconds, and owe it no more by `drops`: the first between two engines, and the second as an engine is about to begin a try. Checks that neither act is performed, and that nothing is owed after either.
    async fn check_drops(&mut self, kind: EffectKind, drops: Drops, start: u32) {
        let outside = outside(kind, Says::One);

        let first = self.comes_to_owe(kind, start + 5).await;
        self.killed_over(start + 10, first, DUE_READ, &outside)
            .await;
        let killed: KeptEffect = self.owing().await;
        self.dropped(start + 20, first, drops).await;
        self.works_over(None, &[start + 60], &outside).await;
        let after_the_kill = self.owed(FAR).await;
        self.keep(&policy()).await;
        let second = self.comes_to_owe(kind, start + 100).await;
        let meanwhile = async {
            let owed = self.owing().await;
            self.dropped(start + 111, second, drops).await;
            owed
        };
        let frozen = self
            .frozen_over(start + 110, None, DUE_READ, &outside, meanwhile)
            .await;
        let after_the_freeze = self.owed(FAR).await;
        let outcomes = [self.outcomes(first).await, self.outcomes(second).await];

        let case = format!("{kind:?}, {drops:?}");
        let owed = [killed, frozen].map(|kept| (kept.key, kept.tries));
        assert_eq!(owed, [(first, 0), (second, 0)], "{case}");
        assert_eq!(outside.asked(), 0, "{case}");
        let none_done = [unperformed(kind), unperformed(kind)];
        assert_eq!(outcomes, none_done, "{case}");
        assert_eq!([after_the_kill, after_the_freeze], [[], []], "{case}");
    }
}

/// An act that is owed no more before any try of it began is never performed, whether a person changed its card, or took the right of its consent's member, or a policy states the card's board no longer, and whether the next engine finds it so or the one that was about to begin the try.
///
/// Scenario: for each kind, by what a person does from 0 s on, and of a card's act by a policy kept that states another board alone from 200 s on. Something comes to owe the act 6 s in; an engine beats 10 s in, and dies once it has read that the act is due; the act is owed no more from 20 s in, and another engine beats 60 s in. Then the tests' policy is kept again, and something else comes to owe the act 101 s in; an engine beats 110 s in, and freezes once it has read that the act is due; that is owed no more from 111 s in, and the engine wakes and ends its beat.
///
/// Expected behavior:
/// - each act was owed when it was dropped, with no try;
/// - the outside is never asked, no record of the act stands but that a consent ended for want of the right, and nothing is owed after.
#[tokio::test]
async fn an_act_dropped_before_any_try_began_is_never_performed() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        for (drops, start) in ways(kind) {
            both.check_drops(kind, *drops, *start).await;
        }
        both.remove().await;
    })
    .await;
}
