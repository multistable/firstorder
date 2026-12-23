// SPDX-License-Identifier: Apache-2.0
//! The clauses of the advance's law that read the card's pulls: what a reading owes the card's log, judged by what the unit folds, and when the card is next due for its read; and the beat's reading, which rests the forge after an asking that it failed.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use board_ports::Line;
use flow_application::{Advanced, Bound, Landing, LeaseNumber, Read, Reading, advance, look};
use flow_processes::beat;
use landing_ports::Forge;
use wire::Open;
use wire::board::{
    CardId, CardMoved, CardTaken, Grounds, Holder, LinkAdded, LinkId, LinkKind, LinkRemoved, Role,
    Target, Why,
};
use wire::flow::{PullClosed, PullMerged, PullOpened};
use wire::landing::{Account, Commit, ForgeFailure, PullFound, PullRef, PullState};
use wire::log::Event;

use super::super::{Both, at, line};
use super::{Held, engine_line, left_investigation, platform};

/// The commit that a merged pull's merge made.
const MERGE: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

/// A stand-in forge: it answers each pull from what it holds, missing where it holds none, and keeps each asking, in order.
#[derive(Clone, Default)]
struct Holding {
    /// What it answers of each pull.
    answers: BTreeMap<PullRef, Result<PullFound, ForgeFailure>>,
    /// The pulls of each asking, in order.
    asked: Arc<Mutex<Vec<Vec<PullRef>>>>,
}

impl Forge for Holding {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> impl Future<Output = Vec<Result<PullFound, ForgeFailure>>> + Send {
        self.asked.lock().unwrap().push(pulls.to_vec());
        let answers = pulls
            .iter()
            .map(|pull| {
                self.answers
                    .get(pull)
                    .cloned()
                    .unwrap_or(Err(ForgeFailure::Missing))
            })
            .collect();
        std::future::ready(answers)
    }
}

impl Holding {
    /// Returns the forge holding `answers`, each of the pull numbered as given.
    fn of(answers: Vec<(u32, Result<PullFound, ForgeFailure>)>) -> Self {
        Self {
            answers: answers
                .into_iter()
                .map(|(n, answer)| (pull(n), answer))
                .collect(),
            asked: Arc::default(),
        }
    }

    /// Returns the pulls of each asking, in order.
    fn asked(&self) -> Vec<Vec<PullRef>> {
        self.asked.lock().unwrap().clone()
    }
}

impl Both {
    /// Looks at `card` at `seconds`, and reads the pulls that the look finds due a read from `forge`.
    async fn reading(&self, seconds: u32, card: CardId, forge: &Holding) -> Read {
        let looked = look(&self.board(seconds), card).await.unwrap();
        Landing::new(forge.clone()).read(&looked.links).await
    }

    /// Advances `card` for the lease numbered `lease`, in a unit at `seconds`, under `held`, as the platform's actor, with `reading`, and returns what the advance answered.
    async fn advance_reading(
        &self,
        seconds: u32,
        lease: LeaseNumber,
        card: CardId,
        held: &Held,
        reading: &Reading,
    ) -> Advanced {
        let platform = flow_application::Platform {
            actor: platform(),
            judging: &held.judging,
            tags: &held.tags,
        };
        advance(
            &self.board(seconds),
            &self.flow(),
            platform,
            lease,
            card,
            reading,
        )
        .await
        .unwrap()
    }

    /// Returns the lines (of the log) of `card`, each as its event, in order.
    async fn events(&self, card: CardId) -> Vec<Event> {
        let board = self.board(0);
        let unit = board_application::begin(&board).await.unwrap();
        let (unit, _) = board_application::lock(&board, unit, card).await.unwrap();
        let (unit, entries) = board_application::lines(&board, unit, card).await.unwrap();
        board_application::finish(&board, unit).await.unwrap();
        entries.into_iter().map(|entry| entry.event).collect()
    }

    /// Returns the pull lines (of the log) of `card`, each as its link and the state that it holds, in order.
    async fn pull_lines(&self, card: CardId) -> Vec<(LinkId, PullState)> {
        self.events(card).await.iter().filter_map(pull_line).collect()
    }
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

/// Returns the pull `multistable/firstorder#n`.
fn pull(n: u32) -> PullRef {
    format!("multistable/firstorder#{n}").parse().unwrap()
}

/// Returns the link numbered `n`'s id.
fn link(n: u32) -> LinkId {
    format!("00000000-0000-0000-0000-0000000a{n:04}")
        .parse()
        .unwrap()
}

/// Returns a person's link numbered `n` on `card`, of the kind `pull`, to pull `n`.
fn linked(card: CardId, n: u32) -> Line {
    line(
        card,
        Event::LinkAdded(LinkAdded {
            link: link(n),
            kind: LinkKind::pull(),
            target: Open::Known(Target::Address(pull(n).to_string())),
        }),
    )
}

/// Returns a person's taking of `card` from the program.
fn taken(card: CardId) -> Line {
    line(
        card,
        Event::CardTaken(CardTaken {
            from: Open::Known(Holder::Program),
        }),
    )
}

/// Returns a person's removal of the link numbered `n` from `card`.
fn unlinked(card: CardId, n: u32) -> Line {
    line(
        card,
        Event::LinkRemoved(LinkRemoved {
            link: link(n),
            reason: "Another card's.".to_owned(),
        }),
    )
}

/// Returns the commit of a merge.
fn merge() -> Commit {
    MERGE.parse().unwrap()
}

/// Returns pull `n` as found in `state`.
fn found(n: u32, state: PullState) -> PullFound {
    PullFound {
        pull: pull(n),
        state,
        draft: false,
        latest: "4b825dc642cb6eb9a060e54bf8d69288fbee4904".parse().unwrap(),
        branch: "reminder".parse().unwrap(),
        fork: false,
        author: Account::Person("ada".parse().unwrap()),
        text: "Card: FO-12".to_owned(),
    }
}

/// A reading writes, as the platform's, the state that each link that it reached is owed, and a card whose read reached every link is next due at the floor.
///
/// Scenario: a card that the program holds is created at 5 s, and linked at 6 s to pulls 1, 2 and 3, each by a link of the kind `pull`; the forge holds pull 1 open and pull 2 merged, and no pull 3. The engine reads the card at 9 s, and advances it at 10 s with that reading, then again at 11 s with the same reading.
///
/// Expected behavior:
/// - the card's log holds `pull.opened` of link 1 and `pull.merged` of link 2, in that order, and nothing of link 3;
/// - the second advance writes nothing more, since each line already holds what its pull is;
/// - the card is next due at the floor, 900 s after the second advance, since pulls 1 and 3 are still due a read.
#[tokio::test]
async fn a_reading_writes_what_each_link_is_owed_and_the_card_is_due_at_the_floor() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1), linked(made, 2), linked(made, 3)])
        .await;
    let forge = Holding::of(vec![
        (1, Ok(found(1, PullState::Open))),
        (2, Ok(found(2, PullState::Merged { commit: merge() }))),
    ]);
    let read = Reading::Read(both.reading(9, made, &forge).await);

    both.advance_reading(10, lease, made, &held, &read).await;
    both.advance_reading(11, lease, made, &held, &read).await;
    let lines = both.pull_lines(made).await;

    assert_eq!(
        lines,
        [
            (link(1), PullState::Open),
            (link(2), PullState::Merged { commit: merge() }),
        ]
    );
    assert_eq!(forge.asked(), [vec![pull(1), pull(2), pull(3)]]);
    assert_eq!(both.due(910).await, []);
    assert_eq!(both.due(911).await, [made]);
    both.remove().await;
}

/// The advance folds the lines that the reading wrote before its step, so that the platform's move that they call for is taken in the same unit, on the card as they left it.
///
/// Scenario: a card is created in intake at 5 s, a person takes it at 6 s and links it to pull 1, by a link of the kind `pull`; the forge holds pull 1 open. The engine reads the card at 9 s, and advances it once at 10 s with that reading.
///
/// Expected behavior:
/// - the advance moves the card into working, for `pull_opened`;
/// - after the person's three lines, the card's log holds `pull.opened` of link 1, then the platform's move from intake into working for `pull_opened`, and nothing else;
/// - the card reads as in working.
#[tokio::test]
async fn a_pull_found_open_moves_the_held_card_into_working_in_the_same_advance() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[taken(made), linked(made, 1)]).await;
    let forge = Holding::of(vec![(1, Ok(found(1, PullState::Open)))]);
    let read = Reading::Read(both.reading(9, made, &forge).await);

    let advanced = both.advance_reading(10, lease, made, &held, &read).await;
    let events = both.events(made).await;
    let after = both.read(made).await;

    assert_eq!(
        advanced,
        Advanced::Moved {
            to: Role::Working,
            why: Why::PullOpened
        }
    );
    let moved = CardMoved {
        from: Open::Known(Role::Intake),
        to: Open::Known(Role::Working),
        grounds: Grounds::Platform(Open::Known(Why::PullOpened)),
    };
    assert_eq!(
        events[3..],
        [
            Event::PullOpened(PullOpened { link: link(1) }),
            Event::CardMoved(moved),
        ]
    );
    assert_eq!(after.role, Open::Known(Role::Working));
    both.remove().await;
}

/// A retired run is due at no time, whatever its links: the reading's lines are written, and the card is not due for its read.
///
/// Scenario: a card that the program holds is created in intake at 5 s; at 6 s a person links it to pull 1, by a link of the kind `pull`, and moves it into dropped by their own right, before any turn acted on it; the forge holds pull 1 open. The engine reads the card at 9 s, and advances it at 10 s with that reading.
///
/// Expected behavior:
/// - the advance retires the card's run, since the card is closed and owes nothing;
/// - the card's log holds `pull.opened` of link 1;
/// - the card is due at no time, though its pull is still due a read.
#[tokio::test]
async fn a_retired_card_that_holds_an_open_pull_is_due_at_no_time() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let dropped = Event::CardMoved(CardMoved {
        from: Open::Known(Role::Intake),
        to: Open::Known(Role::Dropped),
        grounds: Grounds::Own,
    });
    both.written(6, &[linked(made, 1), line(made, dropped)]).await;
    let forge = Holding::of(vec![(1, Ok(found(1, PullState::Open)))]);
    let read = Reading::Read(both.reading(9, made, &forge).await);

    let advanced = both.advance_reading(10, lease, made, &held, &read).await;

    assert_eq!(advanced, Advanced::Retired);
    assert_eq!(both.pull_lines(made).await, [(link(1), PullState::Open)]);
    assert_eq!(both.due(100_000).await, []);
    both.remove().await;
}

/// A step that the program cannot take yet keeps the reading's lines, and the card is due at its read's time.
///
/// Scenario: a card that the program holds is created in intake at 5 s, and linked at 6 s to pull 1, by a link of the kind `pull`; the forge holds pull 1 open. The engine reads the card at 9 s, and advances it at 10 s with that reading.
///
/// Expected behavior:
/// - the advance leaves the beginning of the card's investigation, since no runner runs;
/// - the card's log holds `pull.opened` of link 1;
/// - the card is due at 910 s, the floor (of a card's reads) after the advance, and not a second before.
#[tokio::test]
async fn a_step_left_undone_keeps_the_readings_lines_and_is_due_for_its_read() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1)]).await;
    let forge = Holding::of(vec![(1, Ok(found(1, PullState::Open)))]);
    let read = Reading::Read(both.reading(9, made, &forge).await);

    let advanced = both.advance_reading(10, lease, made, &held, &read).await;

    assert_eq!(advanced, left_investigation());
    assert_eq!(both.pull_lines(made).await, [(link(1), PullState::Open)]);
    assert_eq!(both.due(909).await, []);
    assert_eq!(both.due(910).await, [made]);
    both.remove().await;
}

/// The unit judges by what it folds: a link removed since the look gets no line, and one that the reading did not reach keeps the card due at once.
///
/// Scenario: a card that the program holds is created at 5 s and linked at 6 s to pulls 1 and 2; the forge holds both open; the engine reads the card at 7 s. At 8 s a person removes link 1 and links the card to pull 3. The engine advances the card at 10 s with that reading.
///
/// Expected behavior:
/// - the card's log holds `pull.opened` of link 2 alone;
/// - the card is due at 10 s, since the reading did not reach link 3.
#[tokio::test]
async fn a_link_removed_since_the_look_gets_no_line_and_one_added_keeps_the_card_due() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1), linked(made, 2)]).await;
    let forge = Holding::of(vec![
        (1, Ok(found(1, PullState::Open))),
        (2, Ok(found(2, PullState::Open))),
    ]);
    let read = Reading::Read(both.reading(7, made, &forge).await);
    both.written(8, &[unlinked(made, 1), linked(made, 3)]).await;

    both.advance_reading(10, lease, made, &held, &read).await;
    let lines = both.pull_lines(made).await;

    assert_eq!(lines, [(link(2), PullState::Open)]);
    assert_eq!(both.due(9).await, []);
    assert_eq!(both.due(10).await, [made]);
    both.remove().await;
}

/// A merged pull is final and never read again; a closed one is read again, since it may be opened again; a card whose every pull is merged is due for no read.
///
/// Scenario: a card that the program holds is created at 5 s, linked at 6 s to pulls 1 and 2, and holds at 7 s the engine's lines of pull 1 merged and pull 2 closed. The engine looks at it at 8 s; at 9 s a person removes link 2, and the engine advances the card at 10 s with a reading that finds nothing.
///
/// Expected behavior:
/// - the look finds link 2 alone due a read;
/// - after the advance, the card is due at no time.
#[tokio::test]
async fn a_merged_pull_is_final_and_a_closed_one_is_read_again() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1), linked(made, 2)]).await;
    let merged = Event::PullMerged(PullMerged {
        link: link(1),
        commit: merge(),
    });
    let closed = Event::PullClosed(PullClosed { link: link(2) });
    both.written(7, &[engine_line(made, merged), engine_line(made, closed)])
        .await;

    let looked = look(&both.board(8), made).await.unwrap();
    both.written(9, &[unlinked(made, 2)]).await;
    let read = Reading::Read(Landing::new(Holding::default()).read(&[]).await);
    both.advance_reading(10, lease, made, &held, &read).await;

    let links: Vec<LinkId> = looked.links.iter().map(|added| added.link).collect();
    assert_eq!(links, [link(2)]);
    assert_eq!(both.due(100_000).await, []);
    both.remove().await;
}

/// A card that is due a read and is not read is advanced as it stands, and is due when it may be read: at the end of the forge's rest, or at once.
///
/// Scenario: two cards that the program holds are created at 5 s, each linked at 6 s to a pull of its own. The engine advances the first at 10 s unread until the rest's end at 70 s, and the second at 10 s unread with no time.
///
/// Expected behavior:
/// - neither card's log holds a pull line;
/// - the first is due at 70 s, and the second at 10 s.
#[tokio::test]
async fn a_card_not_read_is_due_when_it_may_be_read() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [resting, spent] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[linked(resting, 1), linked(spent, 2)])
        .await;

    let until = Reading::Unread {
        until: Some(at(70)),
    };
    both.advance_reading(10, lease, resting, &held, &until)
        .await;
    let now = Reading::Unread { until: None };
    both.advance_reading(10, lease, spent, &held, &now).await;

    assert_eq!(both.pull_lines(resting).await, []);
    assert_eq!(both.pull_lines(spent).await, []);
    assert_eq!(both.due(10).await, [spent]);
    assert_eq!(both.due(70).await, [spent, resting]);
    both.remove().await;
}

/// A card whose own reading the forge failed is due again at the floor, or at the time that the forge named where that is later.
///
/// Scenario: two cards that the program holds are created at 5 s, each linked at 6 s to a pull of its own; the forge answers the first's pull unreachable, and the second's limited until 2000 s. The engine reads each at 9 s and advances each at 10 s with its reading.
///
/// Expected behavior:
/// - the first is due at 910 s, the floor; the second at 2000 s.
#[tokio::test]
async fn a_card_whose_reading_failed_is_due_at_the_floor_or_the_named_time() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [away, limited] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[linked(away, 1), linked(limited, 2)])
        .await;
    let forge = Holding::of(vec![
        (1, Err(ForgeFailure::Unreachable)),
        (2, Err(ForgeFailure::Limited { until: at(2_000) })),
    ]);

    let first = Reading::Read(both.reading(9, away, &forge).await);
    both.advance_reading(10, lease, away, &held, &first).await;
    let second = Reading::Read(both.reading(9, limited, &forge).await);
    both.advance_reading(10, lease, limited, &held, &second)
        .await;

    assert_eq!(both.due(909).await, []);
    assert_eq!(both.due(910).await, [away]);
    assert_eq!(both.due(1_999).await, [away]);
    assert_eq!(both.due(2_000).await, [away, limited]);
    both.remove().await;
}

/// A card whose reading the forge failed does not come first after the rest: the card that the rest left unread is read before it is asked again.
///
/// Scenario: two cards that the program holds are created at 5 s, each linked at 6 s to a pull of its own; the forge answers the first's pull unreachable, and holds the second's open. The engine beats at 10 s, and again at 71 s, past the rest's end, keeping its lease and the rest between the two.
///
/// Expected behavior:
/// - the forge was asked for the first card's pull at 10 s, then for the second's at 71 s, and nothing else;
/// - the second card's log holds `pull.opened`; the first is next due at 910 s, the floor after its failed reading, and the second at 971 s, the floor after its reading.
#[tokio::test]
async fn after_a_rest_the_card_left_unread_is_read_before_the_one_that_failed() {
    let mut both = Both::create().await;
    let held = Held::read();
    let [away, waiting] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[linked(away, 1), linked(waiting, 2)])
        .await;
    let forge = Holding::of(vec![
        (1, Err(ForgeFailure::Unreachable)),
        (2, Ok(found(2, PullState::Open))),
    ]);
    let engine = |seconds: u32| Bound {
        board: both.board(seconds),
        flow: both.flow(),
        landing: Landing::new(forge.clone()),
        actor: platform(),
        judging: held.judging.clone(),
        tags: held.tags.clone(),
    };
    let mut mine = None;
    let mut rest = None;

    beat(&engine(10), &mut mine, &mut rest).await.unwrap();
    beat(&engine(71), &mut mine, &mut rest).await.unwrap();

    assert_eq!(forge.asked(), [vec![pull(1)], vec![pull(2)]]);
    assert_eq!(both.pull_lines(waiting).await, [(link(2), PullState::Open)]);
    assert_eq!(both.due(909).await, []);
    assert_eq!(both.due(910).await, [away]);
    both.remove().await;
}
