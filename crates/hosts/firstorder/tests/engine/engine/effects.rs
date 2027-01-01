// SPDX-License-Identifier: Apache-2.0
//! Performing an effect (an act owed outside), by its row, on one database that holds the board's store and the flow's, over a forge that a test holds open, answers late or never lets answer, which is in `held`: the two units with the call in neither, the try that the row holds, and what a try that comes back too late keeps. What the reading of a card's pulls records, and when it is due again, is in `reading`; the rest that a try began, whatever became of the try, in `resting`; how a try meets another unit that holds what it locks, or a newer try, in `meeting`; an effect of which no try can begin, or whose tries fail for an hour, in `failing`; and the clauses that an effect of every kind keeps, in `clauses`.

mod clauses;
mod failing;
mod held;
mod meeting;
mod reading;
mod resting;

use std::num::NonZeroU16;

use board_ports::{Line, Store};
use flow_application::{
    EffectKey, Effects as _, EngineParts, Failure, KeptEffect, Landing, LeaseNumber, Performed,
    Rest, perform,
};
use flow_infrastructure::PostgresEffects;
use landing_application::testing::{Scripted, found, pull};
use landing_ports::Forge;
use pg::Transaction;
use wire::Open;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind, LinkRemoved, Target};
use wire::landing::{ForgeFailure, PullFound, PullRef, PullState};
use wire::log::Event;

use super::advance::left_investigation;
use super::{Both, MANY, at, line};
pub(super) use held::Held;

/// A time after every other of a test, in seconds, so that an effect or a card due at any time is due by it.
pub(super) const FAR: u32 = 100_000;

/// The number past which the links' ids are numbered, so that a link's id never meets a card's.
const LINKS: u128 = 0xa_0000;

/// What became of performing an effect, with the rest (of the forge) that its try began, or none.
pub(super) type Came = (Result<Performed, Failure>, Option<Rest>);

impl Both {
    /// Returns the flow's store of the effects that the organisation owes.
    pub(super) fn effects(&self) -> PostgresEffects {
        PostgresEffects::new(self.bound())
    }

    /// Returns the effects of the organisation whose next try may begin by `seconds`, the earliest first.
    pub(super) async fn owed(&self, seconds: u32) -> Vec<KeptEffect> {
        let limit = NonZeroU16::new(MANY).unwrap();
        self.effects()
            .due_effects(at(seconds), None, limit)
            .await
            .unwrap()
    }

    /// Returns the one effect that the organisation owes, whenever it is due.
    pub(super) async fn owing(&self) -> KeptEffect {
        let [effect] = self.owed(FAR).await[..] else {
            panic!("one effect owed")
        };
        effect
    }

    /// Performs `effect` as [`Both::tries`] does, over a forge that begins no rest, which it holds the try to, and returns what became of it.
    pub(super) async fn performs(
        &self,
        seconds: u32,
        effect: KeptEffect,
        forge: &(impl Forge + Clone + 'static),
    ) -> Result<Performed, Failure> {
        let (performed, rest) = self.tries(seconds, effect, forge).await;
        assert_eq!(rest, None, "of {performed:?}");
        performed
    }

    /// Performs `effect`, by its id alone, in units at `seconds`, reading the cards' pulls from `forge`, and returns what came of it.
    pub(super) async fn tries(
        &self,
        seconds: u32,
        effect: KeptEffect,
        forge: &(impl Forge + Clone + 'static),
    ) -> Came {
        self.tries_on(self.board(seconds), effect, forge).await
    }

    /// Performs `effect` as [`Both::tries`] does, on `board`, the board's store as the test gives it.
    async fn tries_on(
        &self,
        board: impl Store<Unit = Transaction>,
        effect: KeptEffect,
        forge: &(impl Forge + Clone + 'static),
    ) -> Came {
        let parts = EngineParts {
            landing: Landing::new(forge.clone()).into(),
            ..self.parts(board)
        };
        let mut rest = None;
        let performed = perform(&parts, effect.id, &mut rest).await;
        (performed, rest)
    }

    /// Claims a lease at 0 s, and makes a card that owes a reading, as [`Both::owing_for`] does; and returns the lease's number, the card and the effect.
    pub(super) async fn owing_a_reading(
        &mut self,
        pulls: &[u32],
    ) -> (LeaseNumber, CardId, KeptEffect) {
        let lease = self.hold(0, None).await.unwrap().number;
        let (made, effect) = self.owing_for(lease, pulls).await;
        (lease, made, effect)
    }

    /// Makes at 5 s a card that the program holds, links it at 6 s to the pulls numbered `pulls`, and advances it at 8 s for the lease numbered `lease`, so that it owes the reading of its pulls, due at 8 s; and returns the card and the effect.
    pub(super) async fn owing_for(
        &mut self,
        lease: LeaseNumber,
        pulls: &[u32],
    ) -> (CardId, KeptEffect) {
        let [made] = self.created(5, 1).await[..] else {
            panic!("one card")
        };
        let links: Vec<_> = pulls.iter().map(|n| linked(made, *n)).collect();
        self.written(6, &links).await;
        self.advanced(8, lease, made).await;
        (made, self.owing().await)
    }

    /// Returns the lines (of the log) of `card`, each as its event, in order.
    pub(super) async fn events(&self, card: CardId) -> Vec<Event> {
        let entries = self.entries(card).await;
        entries.into_iter().map(|entry| entry.event).collect()
    }

    /// Returns the pull lines (of the log) of `card`, each as its link and the state that it holds, in order.
    pub(super) async fn pull_lines(&self, card: CardId) -> Vec<(LinkId, PullState)> {
        self.events(card)
            .await
            .iter()
            .filter_map(pull_line)
            .collect()
    }
}

/// Returns the card that owes the effect known by `key`, which is one that a card owes.
pub(super) fn card_of(key: EffectKey) -> CardId {
    match key {
        EffectKey::ReadPulls(card) => card,
        EffectKey::BindInstallation(consent) => panic!("the consent {consent} owes the effect"),
    }
}

/// Returns landing's stand-in for the forge scripted with `answers`, each of the pull numbered as given.
pub(super) fn scripted(answers: Vec<(u32, Result<PullFound, ForgeFailure>)>) -> Scripted {
    Scripted::new(answers.into_iter().map(|(n, answer)| (pull(n), answer)))
}

/// Returns the answer of an effect whose next try may begin at `seconds`.
pub(super) fn again(seconds: u32) -> Performed {
    Performed::Again { at: at(seconds) }
}

/// Returns the link and the state of a pull line (of the log), `event`, or none where it is another line.
fn pull_line(event: &Event) -> Option<(LinkId, PullState)> {
    if let Event::PullOpened(opened) = event {
        return Some((opened.link, PullState::Open));
    }
    if let Event::PullMerged(merged) = event {
        let commit = merged.commit.clone();
        return Some((merged.link, PullState::Merged { commit }));
    }
    if let Event::PullClosed(closed) = event {
        return Some((closed.link, PullState::Closed));
    }
    None
}

/// Returns the link numbered `n`'s id, past [`LINKS`].
pub(super) fn link(n: u32) -> LinkId {
    LinkId::numbered(LINKS + u128::from(n))
}

/// Returns a person's link numbered `n` on `card`, of the kind `pull`, to pull `n`.
pub(super) fn linked(card: CardId, n: u32) -> Line {
    line(
        card,
        Event::LinkAdded(LinkAdded {
            link: link(n),
            kind: LinkKind::pull(),
            target: Open::Known(Target::Address(pull(n).to_string())),
        }),
    )
}

/// Returns a person's removal of the link numbered `n` from `card`.
pub(super) fn unlinked(card: CardId, n: u32) -> Line {
    line(
        card,
        Event::LinkRemoved(LinkRemoved {
            link: link(n),
            reason: "Another card's.".to_owned(),
        }),
    )
}

/// The outside is called with no unit open: while a call takes its time, the card's lock and the effect's are free, so that the engine advances the card.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that is held open; while it is, the engine advances the card at 11 s. The forge then answers that the pull is open.
///
/// Expected behavior:
/// - the advance goes through, and leaves the beginning of the card's investigation, since the organisation has no pool: it does not pass the card over, as it does where another unit holds its lock;
/// - the effect is due again at the floor, 900 s after the unit that settles its try;
/// - the card's log holds `pull.opened` of link 1.
#[tokio::test]
async fn the_outside_is_called_with_no_unit_open() {
    let mut both = Both::create().await;
    let (lease, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = Held::holding(PullState::Open);

    let (performed, advanced) = tokio::join!(
        both.performs(10, effect, &forge),
        forge.while_asked(both.advanced(11, lease, made))
    );
    let lines = both.pull_lines(made).await;
    both.remove().await;

    assert_eq!(advanced, left_investigation());
    assert_eq!(performed, Ok(again(910)));
    assert_eq!(lines, [(link(1), PullState::Open)]);
}

/// A try that comes back once its time has gone keeps nothing, and its effect is due as its row has said since the try began: as one that failed at its end.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that is held open; while it is, the end of the try is moved by hand to 10 s, the time of the unit that is to settle it, as where the try took all of its time, and when the effect is due to 20 s, 10 s after that end. The forge then answers that the pull is open.
///
/// Expected behavior:
/// - the answer is that the try came late;
/// - the card's log holds no pull line;
/// - the row still holds one try, which nothing settled, and the effect is due at 20 s.
#[tokio::test]
async fn a_try_that_comes_back_late_keeps_nothing_and_its_effect_is_due() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = Held::holding(PullState::Open);

    let (performed, moved) = tokio::join!(
        both.performs(10, effect, &forge),
        forge.while_asked(both.empty.kept(
            "UPDATE effects SET try_ends_at = '2027-01-01T00:00:10Z', due_at = '2027-01-01T00:00:20Z'"
        ))
    );
    moved.unwrap();
    let lines = both.pull_lines(made).await;
    let due = both.owed(20).await;
    both.remove().await;

    assert_eq!(performed, Ok(Performed::Late));
    assert_eq!(lines, []);
    let unsettled = KeptEffect {
        tries: 1,
        due: at(20),
        ends: Some(at(10)),
        ..effect
    };
    assert_eq!(due, [unsettled]);
}

/// A try that comes back after a newer one began keeps nothing: the newer one's answer stands.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that is held open; while it is, it is performed again at 200 s, once the first try's time has gone and the effect is due, over a forge that answers at once that the pull is open. The first forge then answers that the pull is closed.
///
/// Expected behavior:
/// - the second is settled, and the effect is due again at the floor, 900 s after it;
/// - the first answers that a newer try overtook it;
/// - the card's log holds `pull.opened` of link 1 alone, and the row holds two tries, the last of them settled.
#[tokio::test]
async fn a_try_that_a_newer_one_overtook_keeps_nothing() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = Held::holding(PullState::Closed);
    let at_once = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let (first, second) = tokio::join!(
        both.performs(10, effect, &forge),
        forge.while_asked(both.performs(200, effect, &at_once))
    );
    let lines = both.pull_lines(made).await;
    let kept = both.owing().await;
    both.remove().await;

    assert_eq!(second, Ok(again(1_100)));
    assert_eq!(first, Ok(Performed::Overtaken));
    assert_eq!(lines, [(link(1), PullState::Open)]);
    let settled = KeptEffect {
        tries: 2,
        due: at(1_100),
        ..effect
    };
    assert_eq!(kept, settled);
}

/// An effect whose program died in a try falls due by itself, as one whose try failed at its end, and never before.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that is held open, and the call is dropped while it is, as where its program dies. It is performed again at 199 s, and at 200 s, over a forge that answers that the pull is open.
///
/// Expected behavior:
/// - the effect is due by 200 s, 10 s after the try's 180 s have gone, and not a second before;
/// - at 199 s no try begins and the forge is not asked: the answer is that the next may at 200 s;
/// - at 200 s the forge is asked, and the card's log holds `pull.opened` of link 1.
#[tokio::test]
async fn an_effect_whose_program_died_falls_due_once_its_trys_time_has_gone() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let held = Held::holding(PullState::Open);
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    tokio::select! {
        performed = both.performs(10, effect, &held) => panic!("the forge answered: {performed:?}"),
        () = held.asked.notified() => {}
    }
    let due = (both.owed(199).await.len(), both.owed(200).await.len());
    let early = both.performs(199, effect, &forge).await;
    // The unit that began no try was dropped, and may hold the card that the next locks.
    both.until_free().await;
    let asked = forge.asked().len();
    let again_performed = both.performs(200, effect, &forge).await;
    let lines = both.pull_lines(made).await;
    both.remove().await;

    assert_eq!(due, (0, 1));
    assert_eq!((early, asked), (Ok(again(200)), 0));
    assert_eq!(again_performed, Ok(again(1_100)));
    assert_eq!(forge.asked(), [vec![pull(1)]]);
    assert_eq!(lines, [(link(1), PullState::Open)]);
}

/// A second call for an effect whose try runs begins none: one try of it runs at a time.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that is held open; while it is, it is performed again at 11 s, over another. The first forge then answers that the pull is open.
///
/// Expected behavior:
/// - the second answers that the next try may begin at 200 s, 10 s after the first's end, and its forge is not asked;
/// - the first is settled as though it had been alone.
#[tokio::test]
async fn a_second_call_while_a_try_runs_begins_none() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = Held::holding(PullState::Open);
    let other = scripted(vec![(1, Ok(found(1, PullState::Closed)))]);

    let (first, second) = tokio::join!(
        both.performs(10, effect, &forge),
        forge.while_asked(both.performs(11, effect, &other))
    );
    let lines = both.pull_lines(made).await;
    both.remove().await;

    assert_eq!(second, Ok(again(200)));
    assert_eq!(other.asked(), Vec::<Vec<PullRef>>::new());
    assert_eq!(first, Ok(again(910)));
    assert_eq!(lines, [(link(1), PullState::Open)]);
}

/// Whether a try may begin is judged before the card is looked at: a call that comes before the effect is due reads the card's log for no look, and begins nothing.
///
/// Scenario: a card owes the reading of pull 1, which a try at 10 s finds open, so that the next may begin at 910 s. An engine performs the effect at 909 s, and another at 910 s, and each time that either reads the card's log for a look is counted.
///
/// Expected behavior:
/// - at 909 s the answer is that the next try may begin at 910 s, and no look reads the log;
/// - at 910 s two looks do, that of the unit that begins the try and that of the one that settles it, and the next may begin at 1 810 s;
/// - the forge is asked twice: by the try at 10 s and by the one at 910 s.
#[tokio::test]
async fn an_effect_that_may_not_be_tried_yet_is_not_looked_at() {
    let mut both = Both::create().await;
    let (_, _, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);
    let first = both.performs(10, effect, &forge).await;

    let early = both.performs_counted(909, effect, &forge).await;
    // The unit that began no try was dropped, and may hold the card that the next locks.
    both.until_free().await;
    let due = both.performs_counted(910, effect, &forge).await;
    both.remove().await;

    assert_eq!(first, Ok(again(910)));
    assert_eq!(early, (Ok(again(910)), 0));
    assert_eq!(due, (Ok(again(1_810)), 2));
    assert_eq!(forge.asked().len(), 2);
}

/// No try begins at a card whose lock another unit holds: the engine waits for none, and the effect stays due as it was.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. Another unit locks the card and holds it, and the effect is performed at 10 s.
///
/// Expected behavior:
/// - the answer is that the next try may begin at 8 s, when it is due, and the forge is not asked;
/// - the row is as it was, with no try.
#[tokio::test]
async fn a_card_whose_lock_another_unit_holds_begins_no_try() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let held = both.locked(9, &[made]).await;
    let performed = both.performs(10, effect, &forge).await;
    both.board(9).finish(held).await.unwrap();
    let kept = both.owing().await;
    both.remove().await;

    assert_eq!(performed, Ok(again(8)));
    assert_eq!(forge.asked(), Vec::<Vec<PullRef>>::new());
    assert_eq!((kept, kept.tries), (effect, 0));
}

/// Settling a try writes nothing of when its card is due, or of since when the card fails, whether the try did what it was to do or failed.
///
/// Scenario: two cards owe the reading of a pull each from 8 s, the first's pull open and the second's not answered by the forge. The engine keeps at 9 s that a step of each failed. Both effects are performed at 10 s.
///
/// Expected behavior:
/// - each effect is settled: the first's due again at the floor, the second's after the forge's rest;
/// - each card has still failed since 9 s, and is still due at 19 s.
#[tokio::test]
async fn settling_a_try_writes_nothing_of_when_its_card_is_due() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let cards = both.created(5, 2).await;
    let forge = scripted(vec![
        (1, Ok(found(1, PullState::Open))),
        (2, Err(ForgeFailure::Unreachable)),
    ]);
    for (card, n) in cards.iter().zip([1, 2]) {
        both.written(6, &[linked(*card, n)]).await;
        both.advanced(8, lease, *card).await;
        both.failed(9, lease, *card).await;
    }

    for effect in both.owed(FAR).await {
        both.tries(10, effect, &forge).await.0.unwrap();
    }
    let effects = both.owed(FAR).await;
    let due = effects.iter().map(|kept| (card_of(kept.key), kept.due));
    let due: Vec<_> = due.collect();
    let first = both.failing(lease, cards[0]).await;
    let second = both.failing(lease, cards[1]).await;
    both.remove().await;

    assert_eq!(due, [(cards[1], at(70)), (cards[0], at(910))]);
    assert_eq!([first, second], [(Some(at(9)), Some(at(19))); 2]);
}

/// An effect that has nothing more to do is settled with no call, and its row is removed; and one whose row is gone is settled too.
///
/// Scenario: a card owes the reading of pull 1 from 8 s, and a person removes the link at 9 s. The effect is performed at 10 s, and again at 11 s.
///
/// Expected behavior:
/// - both answer that nothing more is owed, and the forge is never asked;
/// - the organisation owes no effect.
#[tokio::test]
async fn an_effect_with_nothing_more_to_do_is_settled_and_its_row_removed() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    both.written(9, &[unlinked(made, 1)]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let performed = both.performs(10, effect, &forge).await;
    let owed = both.owed(FAR).await;
    let gone = both.performs(11, effect, &forge).await;
    both.remove().await;

    assert_eq!(performed, Ok(Performed::Settled));
    assert_eq!(owed, []);
    assert_eq!(gone, Ok(Performed::Settled));
    assert_eq!(forge.asked(), Vec::<Vec<PullRef>>::new());
}
