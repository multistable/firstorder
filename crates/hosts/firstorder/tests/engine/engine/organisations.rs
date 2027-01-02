// SPDX-License-Identifier: Apache-2.0
//! The engine of every organisation of one database: which of them have work, one that owes an effect alone among them, and that a beat keeps each one's log, place, policy and platform's actor apart from every other's, though their cards share ids, and that neither one's locked cards nor its log's held head hold up another's. What the engine does as an organisation is paused and resumed, and how the organisation then stands, is in `paused`, which asks that by what is here.

mod paused;

use std::str::FromStr;
use std::time::Duration;

use access_infrastructure::PostgresStore as AccessStore;
use access_ports::Store as _;
use access_ports::suite::{actor, email};
use board_application::SignedIn;
use board_infrastructure::testing::bound_to;
use board_infrastructure::{PostgresCell as BoardCell, PostgresStore as BoardStore};
use board_ports::Store as _;
use flow_application::{
    Advanced, CardParts, Cell as _, CellParts, EffectKey, Engine as _, EngineParts, Failing,
    Failure, OrganisationCalls as _, Organisations,
};
use flow_infrastructure::{
    PostgresAttempts, PostgresCell as FlowCell, PostgresEffects, PostgresStore as FlowStore,
};
use flow_processes::{Calls, HandedOut, NotAdvanced, Rotation, Tried, Worked, beat};
use landing_application::testing::{Scripted, ScriptedExchange, found};
use landing_application::{AppExchange, Landing};
use pg::Timeouts;
use wire::Refusal;
use wire::access::OrganisationId;
use wire::board::{ActorId, CardId, NoteAdded, PolicyNumber, Role, Seq, TagAdded, TagId, Why};
use wire::flow::OrganisationState;
use wire::landing::PullState;
use wire::log::Event;

use super::advance::{Parts, accepted, left_investigation, platform, unheld};
use super::effects::{again, scripted};
use super::offers::EngineKey;
use super::{Both, at, back, card, each, following, line, micros};
use crate::policy::policy;

/// The people of the tests of how the organisation stands, by their names and roles: one of each role (of a person) but a guest's.
const PEOPLE: [(&str, &str); 3] = [
    ("Grace", "owner"),
    ("Alan", "engineer"),
    ("Ada", "reporter"),
];

/// What the tests' engine asks outside: landing's stand-in for the forge, and, where the program was told of its app there, the one for the exchange (of a code). A clone keeps the same askings.
#[derive(Clone, Default)]
pub(super) struct Outside {
    /// What reads the cards' pulls.
    pub(super) forge: Scripted,
    /// What says whose an installation is.
    pub(super) exchange: Option<ScriptedExchange>,
}

impl Outside {
    /// Returns how many times the engine asked the one or the other.
    pub(super) fn asked(&self) -> usize {
        let exchanged = self.exchange.as_ref().map_or(0, |it| it.asked().len());
        self.forge.asked().len() + exchanged
    }
}

impl From<&Scripted> for Outside {
    fn from(forge: &Scripted) -> Self {
        Self {
            forge: forge.clone(),
            exchange: None,
        }
    }
}

impl From<&Self> for Outside {
    fn from(outside: &Self) -> Self {
        outside.clone()
    }
}

/// What gives the tests' engine its parts in one organisation, on the tests' database.
pub(super) struct Within<'a> {
    /// The database.
    both: &'a Both,
    /// The seconds, after the tests' epoch, at which each unit is.
    seconds: u32,
    /// What the engine asks outside.
    outside: Outside,
}

impl Organisations for Within<'_> {
    type Parts = Parts<BoardStore>;

    /// The platform's actor is the one that access keeps in the organisation, or [`platform`] where it keeps none.
    async fn parts(&self, organisation: &OrganisationId) -> Result<Self::Parts, Failure> {
        let bound = bound_to(self.both.empty.database().clone(), organisation);
        let board = BoardStore::new(bound.fixed(micros(self.seconds)));
        let access = AccessStore::new(bound.clone());
        let actor = board_application::platform(&board, &access, platform())
            .await
            .map_err(Failure::Board)?;
        let exchange = self.outside.exchange.clone();
        Ok(EngineParts {
            board,
            flow: FlowStore::new(bound.clone()),
            attempts: PostgresAttempts::new(bound.clone()),
            effects: PostgresEffects::new(bound),
            access,
            landing: Landing::new(self.outside.forge.clone()).into(),
            exchange: exchange.map(|exchange| AppExchange::new(exchange).into()),
            signatures: EngineKey::held(),
            organisation: organisation.clone(),
            actor,
        })
    }
}

impl Both {
    /// Returns the engine of every organisation of the database, whose units are each at `seconds`, and which asks `outside`, or a forge alone, of which the program has no app.
    pub(super) fn engine(
        &self,
        seconds: u32,
        outside: impl Into<Outside>,
    ) -> CellParts<BoardCell, FlowCell, Within<'_>> {
        CellParts {
            board: BoardCell::new(self.empty.database().clone()),
            flow: self.cell(seconds),
            organisations: Within {
                both: self,
                seconds,
                outside: outside.into(),
            },
        }
    }

    /// Beats once at `seconds` for an engine with no lease before, waits for the calls that the beat handed out, and returns what it did in each organisation, in order.
    pub(super) async fn beaten(&self, seconds: u32) -> Vec<(OrganisationId, Worked)> {
        let engine = self.engine(seconds, &Scripted::default());
        let (mut calls, rotation) = (Calls::default(), &mut Rotation::default());
        let beaten = beat(&engine, &mut None, &mut calls, rotation).await;
        back(&mut calls).await;
        each(beaten)
    }

    /// Keeps the tests' policy with [`PEOPLE`], whom access then knows as the actors from 1.
    async fn peopled(&self) {
        let (board, access) = (self.board(1), self.access());
        let address = |name: &str| format!("{}@example.com", name.to_lowercase());
        let mut unit = board.begin().await.unwrap();
        for (n, (name, _)) in (1..).zip(PEOPLE) {
            unit = access
                .actor(unit, &email(&address(name)), actor(n))
                .await
                .unwrap()
                .0;
        }
        board.finish(unit).await.unwrap();
        let people = PEOPLE.map(|(name, role)| {
            let email = address(name);
            format!("[[person]]\nemail = \"{email}\"\nname = \"{name}\"\nrole = \"{role}\"\n")
        });
        let mut files = policy();
        files.insert("people.toml".to_owned(), people.concat());
        self.keep(&files).await;
    }

    /// Returns how the organisation stands, as `reader` is told it at `seconds`, or what they are refused.
    async fn state(
        &self,
        seconds: u32,
        reader: SignedIn,
    ) -> Result<OrganisationState, Box<Refusal>> {
        let parts = CardParts {
            organisation: self.organisation.clone(),
            access: self.access(),
            board: self.board(seconds),
            readers: self.attempts(),
        };
        parts.state(reader).await.unwrap()
    }

    /// Returns the engine's place in each organisation where it followed a line, by the organisation's id.
    async fn places(&self) -> Vec<(OrganisationId, Seq)> {
        let places = self.cell(0).places().await.unwrap().into_iter();
        places
            .filter_map(|(organisation, place)| Some((organisation, place.followed?)))
            .collect()
    }
}

/// What the advance of each card of an organisation's portion answered, in order.
type Answers = Vec<(CardId, Result<Advanced, NotAdvanced>)>;

/// Returns each organisation of `beaten`, in order, with what the advance of each of its cards answered.
pub(super) fn advanced(beaten: Vec<(OrganisationId, Worked)>) -> Vec<(OrganisationId, Answers)> {
    let each = beaten.into_iter();
    each.map(|(name, worked)| (name, worked.advanced)).collect()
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
            let left = both.advanced(11, lease, card(1)).await;
            assert_eq!(left, left_investigation());
        }
    }
    both.within("acme");
    both.noted(12, card(1)).await;

    let forge = Scripted::default();
    let later = both.engine(20, &forge).organisations_with_work(None).await;
    let before = both.engine(9, &forge).organisations_with_work(None).await;
    both.remove().await;

    assert_eq!(
        later,
        Ok(["acme", "beta", "gamma"].map(organisation).into())
    );
    assert_eq!(before, Ok(["acme", "beta"].map(organisation).into()));
}

/// An organisation that owes an effect that is due, and nothing else, has work, but for a reading while the forge rests, and the beat hands it out there.
///
/// Scenario: in `beta` a card owes the reading of pull 1 from 8 s, its log is followed and the card is due at no time. The engine beats at 60 s, once the first lease ran out, over a forge that holds the pull open.
///
/// Expected behavior:
/// - at 7 s, before the effect is due, no organisation has work, and at 60 s `beta` alone has, but none where the forge rests until 61 s;
/// - the beat works in `beta` alone, where it follows no line and advances no card, and hands out the effect, whose call comes back with that it is due again at the floor, 900 s after.
#[tokio::test]
async fn an_organisation_that_owes_only_an_effect_has_work_and_the_beat_hands_it_out() {
    let mut both = Both::create().await;
    both.within("beta");
    both.keep(&policy()).await;
    let (lease, made, _) = both.owing_a_reading(&[1]).await;
    both.follow(8, lease, 10).await;
    both.advanced(9, lease, made).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let before = both.engine(7, &forge).organisations_with_work(None).await;
    let engine = both.engine(60, &forge);
    let resting = engine.organisations_with_work(Some(at(61))).await;
    let work = engine.organisations_with_work(Some(at(60))).await;
    let (mut calls, rotation) = (Calls::default(), &mut Rotation::default());
    let worked = each(beat(&engine, &mut None, &mut calls, rotation).await);
    let came = back(&mut calls).await;
    both.remove().await;

    assert_eq!((before, resting), (Ok([].into()), Ok([].into())));
    assert_eq!(work, Ok([organisation("beta")].into()));
    let effect = EffectKey::ReadPulls(made);
    let handed = Worked {
        taken: vec![],
        set_aside: None,
        followed: following(0),
        advanced: vec![],
        handed: HandedOut::To(vec![effect]),
    };
    assert_eq!(worked, [(organisation("beta"), handed)]);
    let performed = Tried {
        effect,
        became: Ok(again(960)),
        rest: None,
    };
    assert_eq!(came, [performed]);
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
        tag: TagId::try_from("paused".to_owned()).unwrap(),
        plain: false,
        reason: None,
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
    let waits = Advanced::Waits { until: None };
    assert_eq!(
        advanced(beaten),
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

    let note = Event::NoteAdded(NoteAdded {
        text: "Seen.".to_owned(),
        private: false,
    });
    let held = both.writing(9, &[line(card(3), note)]).await;
    let first = both.beaten(10).await;
    both.board(9).finish(held).await.unwrap();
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
    let passed = |n| (card(n), Ok(Advanced::PassedOver));
    assert_eq!(
        advanced(first),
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
    let lines = |name, lines| (organisation(name), following(lines));
    let place = |name, seq| (organisation(name), Seq::new(seq).unwrap());
    assert_eq!(followed(first), [lines("acme", 3), lines("beta", 1)]);
    assert_eq!(after_first, [place("acme", 3), place("beta", 1)]);
    assert_eq!(followed(second), [lines("acme", 1)]);
    assert_eq!(after_second, [place("acme", 4), place("beta", 1)]);
}
