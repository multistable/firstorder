// SPDX-License-Identifier: Apache-2.0
//! The engine of every organisation of one database: which of them have work, and that a beat keeps each one's log, place, policy and platform's actor apart from every other's, though their cards share ids, and that neither one's locked cards nor its log's held head hold up another's.

use std::str::FromStr;
use std::time::Duration;

use access_infrastructure::PostgresStore as AccessStore;
use board_infrastructure::testing::bound_to;
use board_infrastructure::{PostgresCell as BoardCell, PostgresStore as BoardStore};
use board_ports::Store as _;
use flow_application::{
    Advanced, Cell as _, CellParts, Engine as _, EngineParts, Failing, Failure, Following,
    Organisations,
};
use flow_infrastructure::{PostgresCell as FlowCell, PostgresStore as FlowStore};
use flow_processes::{Beat, NotAdvanced, Rotation, Worked, beat};
use landing_application::Landing;
use landing_application::testing::Scripted;
use pg::Timeouts;
use wire::access::OrganisationId;
use wire::board::{ActorId, NoteAdded, PolicyNumber, Role, Seq, TagAdded, TagName, Why};
use wire::log::Event;

use super::advance::{accepted, left_investigation, platform, unheld};
use super::{Both, at, card, line, micros};
use crate::policy::policy;

/// What gives the tests' engine its parts in one organisation, on the tests' database.
pub(super) struct Within<'a> {
    /// The database.
    both: &'a Both,
    /// The seconds, after the tests' epoch, at which each unit is.
    seconds: u32,
    /// Landing's stand-in for the forge.
    forge: Scripted,
}

impl Organisations for Within<'_> {
    type Parts = EngineParts<BoardStore, FlowStore, AccessStore>;

    /// The platform's actor is the one that access keeps in the organisation, or [`platform`] where it keeps none.
    async fn parts(&self, organisation: &OrganisationId) -> Result<Self::Parts, Failure> {
        let bound = bound_to(self.both.empty.database().clone(), organisation);
        let board = BoardStore::new(bound.fixed(micros(self.seconds)));
        let access = AccessStore::new(bound.clone());
        let actor = board_application::platform(&board, &access, platform())
            .await
            .map_err(Failure::Board)?;
        Ok(EngineParts {
            board,
            flow: FlowStore::new(bound),
            access,
            landing: Landing::new(self.forge.clone()).into(),
            actor,
        })
    }
}

impl Both {
    /// Returns the engine of every organisation of the database, whose units are each at `seconds`, reading the cards' pulls from `forge`.
    pub(super) fn engine(
        &self,
        seconds: u32,
        forge: &Scripted,
    ) -> CellParts<BoardCell, FlowCell, Within<'_>> {
        CellParts {
            board: BoardCell::new(self.empty.database().clone()),
            flow: self.cell(seconds),
            organisations: Within {
                both: self,
                seconds,
                forge: forge.clone(),
            },
        }
    }

    /// Beats once at `seconds` for an engine with no lease before, and returns what it did in each organisation, in order.
    async fn beaten(&self, seconds: u32) -> Vec<(OrganisationId, Worked)> {
        let engine = self.engine(seconds, &Scripted::default());
        let rotation = &mut Rotation::default();
        let beaten = beat(&engine, &mut None, &mut None, rotation).await.unwrap();
        match beaten {
            Beat::Held {
                lease: _,
                worked,
                unrenewed: _,
            } => worked
                .into_iter()
                .map(|(organisation, did)| (organisation, did.unwrap()))
                .collect(),
            Beat::StandsBy => panic!("the engine stood by"),
        }
    }

    /// Returns the engine's place in each organisation where it followed a line, by the organisation's id.
    async fn places(&self) -> Vec<(OrganisationId, Seq)> {
        self.cell(0).places().await.unwrap()
    }
}

/// Returns the organisation's id `text`.
fn organisation(text: &str) -> OrganisationId {
    text.parse().unwrap()
}

/// An organisation has work where a line of its log is past the engine's place there, or a card of its own is due, and no other has.
///
/// Scenario: an engine claims a lease at 0 s. In each of five organisations a policy is kept, and in each but `epsilon` a card is created at 5 s. The engine follows each log but `beta`'s at 10 s; a note is added to `acme`'s card at 12 s, which is made due at no time, as `delta`'s is; `gamma`'s stays due.
///
/// Expected behavior:
/// - at 20 s, `acme` has work, by its note's line; `beta`, where the engine followed nothing; and `gamma`, by its card due;
/// - `delta`, whose log is followed and whose card is due at no time, has none, nor has `epsilon`, whose log holds no line;
/// - at 9 s, before `gamma`'s card is due, `gamma` has none.
#[tokio::test]
async fn an_organisation_has_work_where_its_log_moved_or_its_card_is_due() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    for name in ["acme", "beta", "gamma", "delta", "epsilon"] {
        both.within(name);
        both.keep(&policy()).await;
        if name == "epsilon" {
            continue;
        }
        both.created(5, 1).await;
        if name != "beta" {
            both.follow(10, lease, 10).await;
        }
        if ["acme", "delta"].contains(&name) {
            let left = both.advance_unread(11, lease, card(1)).await;
            assert_eq!(left, left_investigation());
        }
    }
    both.within("acme");
    both.noted(12, card(1)).await;

    let forge = Scripted::default();
    let later = both.engine(20, &forge).organisations_with_work().await;
    let before = both.engine(9, &forge).organisations_with_work().await;
    both.remove().await;

    assert_eq!(
        later,
        Ok(["acme", "beta", "gamma"].map(organisation).into())
    );
    assert_eq!(before, Ok(["acme", "beta"].map(organisation).into()));
}

/// The engine judges each organisation's cards by that organisation's own policy, and moves them by its own platform's actor, though the two organisations' cards share their ids.
///
/// Scenario: in `acme` a policy whose tag `paused` holds nothing is kept, and in `beta` that policy and then one whose tag `paused` holds turns; access keeps a platform's actor of its own in each. In each, cards 1 and 2 are created at 5 s; card 1 is accepted, and card 2 tagged `paused`, at 6 s. The engine beats at 10 s.
///
/// Expected behavior:
/// - in each, card 1 moves into waiting to start, by a line of that organisation's platform's actor, which carries the number of that organisation's policy: the first in `acme`, and the second in `beta`;
/// - `acme`'s card 2 has its investigation left, and `beta`'s waits, under its policy's hold.
#[tokio::test]
async fn each_organisation_is_judged_by_its_own_policy_and_moved_by_its_own_actor() {
    let mut both = Both::create().await;
    let actors = ["a", "b"].map(|end| {
        ActorId::from_str(&format!("00000000-0000-0000-0000-0000000000{end}0")).unwrap()
    });
    let tag = TagAdded {
        name: TagName::try_from("paused".to_owned()).unwrap(),
        plain: false,
    };
    let mut numbers: Vec<PolicyNumber> = Vec::new();
    for (name, actor) in ["acme", "beta"].into_iter().zip(actors) {
        both.within(name);
        let mut number = both.keep(&unheld()).await;
        if name == "beta" {
            number = both.keep(&policy()).await;
        }
        numbers.push(number);
        let kept = board_application::platform(&both.board(1), &both.access(), actor).await;
        assert_eq!(kept, Ok(actor));
        both.created(5, 2).await;
        let tagged = line(card(2), Event::TagAdded(tag.clone()));
        both.written(6, &[accepted(card(1)), tagged]).await;
    }

    let beaten = both.beaten(10).await;
    let mut moved = Vec::new();
    for name in ["acme", "beta"] {
        both.within(name);
        let last = both.entries(card(1)).await.pop().unwrap();
        moved.push((last.actor, last.policy));
    }
    both.remove().await;

    let accepted = Advanced::Moved {
        to: Role::WaitingToStart,
        why: Why::Accepted,
    };
    let answers: Vec<_> = beaten
        .into_iter()
        .map(|(name, worked)| (name, worked.advanced))
        .collect();
    let waits = Advanced::Waits { until: None };
    assert_eq!(
        answers,
        [("acme", left_investigation()), ("beta", waits)].map(|(name, second)| (
            organisation(name),
            vec![(card(1), Ok(accepted.clone())), (card(2), Ok(second))]
        ))
    );
    assert_ne!(numbers[0], numbers[1]);
    assert_eq!(moved, [(actors[0], numbers[0]), (actors[1], numbers[1])]);
}

/// One organisation's cards whose locks another unit holds do not hold up another organisation's: the beat passes each over, waits for none, and advances the other's cards.
///
/// Scenario: two cards are created in `acme` and one in `beta` at 5 s. Another unit locks both of `acme`'s and holds them while the engine beats at 10 s; the unit ends, and the engine beats at 60 s, once its first lease ran out.
///
/// Expected behavior:
/// - the first beat passes over `acme`'s two cards, neither of them a failure, and then advances `beta`'s, whose investigation is left;
/// - `acme`'s cards are still due after it, by 10 s, as the beat's follow made them;
/// - the second works in `acme` alone, and advances both its cards, whose investigations are left.
#[tokio::test]
async fn one_organisations_cards_that_are_locked_do_not_hold_up_anothers_within_a_beat() {
    let mut both = Both::create().await;
    for (name, count) in [("beta", 1), ("acme", 2)] {
        both.within(name);
        both.keep(&policy()).await;
        both.created(5, count).await;
    }

    let held = both.locked(9, &[card(1), card(2)]).await;
    let first = both.beaten(10).await;
    both.board(9).finish(held).await.unwrap();
    let due = both.due(10).await;
    let second = both.beaten(60).await;
    both.remove().await;

    let advanced = |beaten: Vec<(OrganisationId, Worked)>| -> Vec<_> {
        let each = beaten.into_iter();
        each.map(|(name, worked)| (name, worked.advanced)).collect()
    };
    let passed = |n| (card(n), Ok(Advanced::PassedOver));
    let left = |n| (card(n), Ok(left_investigation()));
    assert_eq!(
        advanced(first),
        [
            (organisation("acme"), vec![passed(1), passed(2)]),
            (organisation("beta"), vec![left(1)]),
        ]
    );
    assert_eq!(due, [card(1), card(2)]);
    assert_eq!(
        advanced(second),
        [(organisation("acme"), vec![left(1), left(2)])]
    );
}

/// A unit that holds the head of one organisation's log holds up no other organisation's cards: the first card that would write there fails, the rest of that organisation's are passed over, and the beat goes on to the other's.
///
/// Scenario: three cards are created in `acme` and one in `beta` at 5 s; the first two of `acme`'s and `beta`'s are accepted at 6 s. Another unit writes a note on `acme`'s third card, and stays open while the engine beats at 10 s, a lock being waited for 200 ms. The unit ends, and the engine beats at 60 s, once its first lease ran out.
///
/// Expected behavior:
/// - the first beat fails `acme`'s first card as the head is busy, and keeps that; passes over `acme`'s other two, neither of them a failure; and then moves `beta`'s into waiting to start;
/// - the two passed over are still due by 10 s, and the first, which failed once, by 20 s;
/// - the second beat moves `acme`'s two accepted cards, and leaves the investigation of the third.
#[tokio::test]
async fn a_held_head_of_one_organisations_log_holds_up_no_others_cards_within_a_beat() {
    let mut both = Both::create_with(Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(10),
    })
    .await;
    for (name, count) in [("beta", 1), ("acme", 3)] {
        both.within(name);
        both.keep(&policy()).await;
        both.created(5, count).await;
        both.written(6, &[accepted(card(1))]).await;
    }
    both.written(6, &[accepted(card(2))]).await;

    let board = both.board(9);
    let unit = both.locked(9, &[card(3)]).await;
    let (unit, _) = board.now(unit).await.unwrap();
    let note = Event::NoteAdded(NoteAdded {
        text: "Seen.".to_owned(),
    });
    let (held, _) = board.append(unit, &[line(card(3), note)]).await.unwrap();
    let first = both.beaten(10).await;
    board.finish(held).await.unwrap();
    let due = (both.due(10).await, both.due(20).await);
    let second = both.beaten(60).await;
    both.remove().await;

    let moved = Advanced::Moved {
        to: Role::WaitingToStart,
        why: Why::Accepted,
    };
    let busy = NotAdvanced {
        failure: Failure::HeadBusy,
        kept: Ok(Failing::Since(at(10))),
    };
    let first: Vec<_> = first
        .into_iter()
        .map(|(name, worked)| (name, worked.advanced))
        .collect();
    let passed = |n| (card(n), Ok(Advanced::PassedOver));
    assert_eq!(
        first,
        [
            (
                organisation("acme"),
                vec![(card(1), Err(busy)), passed(2), passed(3)]
            ),
            (organisation("beta"), vec![(card(1), Ok(moved.clone()))]),
        ]
    );
    assert_eq!(due.0, [card(2), card(3)]);
    assert_eq!(due.1, [card(2), card(3), card(1)]);
    let again = second
        .into_iter()
        .find(|(name, _)| *name == organisation("acme"));
    assert_eq!(
        again.unwrap().1.advanced,
        [
            (card(2), Ok(moved.clone())),
            (card(3), Ok(left_investigation())),
            (card(1), Ok(moved)),
        ]
    );
}

/// The engine keeps a place of its own in each organisation's log, which another's lines never move.
///
/// Scenario: three cards are created in `acme` and one in `beta` at 5 s, one line each; the engine beats at 10 s; a note is added to `acme`'s first card at 60 s, and the engine beats at 70 s, once its first lease ran out.
///
/// Expected behavior:
/// - the first beat follows three lines in `acme` and one in `beta`, and its places are the lines 3 and 1;
/// - the second works in `acme` alone, where it follows one line; the places are then the lines 4 and 1.
#[tokio::test]
async fn a_place_in_one_organisation_is_not_moved_by_anothers_lines() {
    let mut both = Both::create().await;
    for (name, count) in [("acme", 3), ("beta", 1)] {
        both.within(name);
        both.keep(&policy()).await;
        both.created(5, count).await;
    }

    let first = both.beaten(10).await;
    let after_first = both.places().await;
    both.within("acme");
    both.noted(60, card(1)).await;
    let second = both.beaten(70).await;
    let after_second = both.places().await;
    both.remove().await;

    let followed = |beaten: Vec<(OrganisationId, Worked)>| -> Vec<_> {
        let each = beaten.into_iter();
        each.map(|(name, worked)| (name, worked.followed)).collect()
    };
    let lines = |name, lines| {
        (
            organisation(name),
            Following::Followed { lines, more: false },
        )
    };
    let place = |name, seq| (organisation(name), Seq::new(seq).unwrap());
    assert_eq!(followed(first), [lines("acme", 3), lines("beta", 1)]);
    assert_eq!(after_first, [place("acme", 3), place("beta", 1)]);
    assert_eq!(followed(second), [lines("acme", 1)]);
    assert_eq!(after_second, [place("acme", 4), place("beta", 1)]);
}
