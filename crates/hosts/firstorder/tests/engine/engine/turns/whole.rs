// SPDX-License-Identifier: Apache-2.0
//! A whole turn, whose attempts the engine offers and a pool claims by hand, through the use case that a runner's call reaches: from its beginning to its end by its losses, what each attempt's work order says, and what a pause of the organisation holds back.

use std::num::NonZeroU32;

use board_ports::Store as _;
use flow_application::{
    Advanced, Attempts as _, Begin, Failure, KeptAttempt, LeaseNumber, Pausing, PoolCalls as _,
    Resuming, Step, Taking, Turned, Unable, pause, resume,
};
use wire::Open;
use wire::access::Kind;
use wire::board::{ActorId, CardId, Role, TagAdded, TagName, TagRemoved};
use wire::flow::{
    AttemptNumber, AttemptRef, ClaimAnswer, Claims, ConversationStart, HandedClaim, Occasion,
    OrderLimits, OrderSession, OrderVersion, ReturnCall, ReturnedLoss, SessionNumber, TagRunner,
    TurnNumber, WorkOrder,
};
use wire::log::Event;

use crate::engine::advance::accepted;
use crate::engine::arrivals::reference;
use crate::engine::claims::answered::{Given, calls, claiming};
use crate::engine::claims::begun;
use crate::engine::pools::runner;
use crate::engine::{Both, POOL, at, line};
use crate::policy::policy;

/// How long a turn may take from its first claim, in seconds: four hours.
pub(super) const LIMIT: u32 = 14_400;

/// A program with the pool [`POOL`], whose engine and whose runner `one` a test drives by hand, each unit a second after the one before.
pub(in crate::engine) struct Program {
    /// Its database.
    pub(in crate::engine) both: Both,
    /// The engine's lease.
    lease: LeaseNumber,
    /// The second of the last unit.
    pub(in crate::engine) seconds: u32,
}

impl Both {
    /// Returns the program whose engine has the lease `lease`, driven by hand from the second after `seconds`: `Both`'s, so that the tests of what arrived, to which this file is private, reach it.
    pub(in crate::engine) fn driven(self, lease: LeaseNumber, seconds: u32) -> Program {
        Program {
            both: self,
            lease,
            seconds,
        }
    }
}

impl Program {
    /// Makes the program, whose pool has two slots of a build and one of an investigation.
    pub(super) async fn begun() -> Self {
        let (both, lease) = begun(2).await;
        both.driven(lease, 1)
    }

    /// Returns the second of a unit after every one before.
    const fn next(&mut self) -> u32 {
        self.seconds += 1;
        self.seconds
    }

    /// Creates a card in intake, which the program holds.
    pub(in crate::engine) async fn created(&mut self) -> CardId {
        let seconds = self.next();
        match self.both.created(seconds, 1).await[..] {
            [made] => made,
            _ => panic!("one card"),
        }
    }

    /// Creates a card that a person accepts and the engine moves to wait for its start, so that its build is owed.
    pub(super) async fn waiting(&mut self) -> CardId {
        let made = self.created().await;
        self.writes(accepted(made).event, made).await;
        self.advances(made).await;
        made
    }

    /// Writes `event` on `card`, by a person.
    pub(in crate::engine) async fn writes(&mut self, event: Event, card: CardId) {
        let seconds = self.next();
        self.both.written(seconds, &[line(card, event)]).await;
    }

    /// Adds to `card` the tag `name`.
    pub(super) async fn tagged(&mut self, card: CardId, name: &str) {
        let tag = TagAdded {
            name: TagName::try_from(name.to_owned()).unwrap(),
            plain: false,
        };
        self.writes(Event::TagAdded(tag), card).await;
    }

    /// Takes from `card` the tag `name`.
    pub(super) async fn untagged(&mut self, card: CardId, name: &str) {
        let tag = TagRemoved {
            name: TagName::try_from(name.to_owned()).unwrap(),
        };
        self.writes(Event::TagRemoved(tag), card).await;
    }

    /// Has the engine advance `card`, and returns what it answered.
    pub(in crate::engine) async fn advances(&mut self, card: CardId) -> Advanced {
        let seconds = self.next();
        self.both.advance_unread(seconds, self.lease, card).await
    }

    /// Has the engine take the next arrival, and returns what it answered.
    pub(in crate::engine) async fn takes_next(&mut self) -> Result<Taking, Failure> {
        let seconds = self.next();
        self.both.takes(seconds, self.lease).await
    }

    /// Lets as long pass as a turn may take.
    pub(in crate::engine) const fn waits_out_the_limit(&mut self) {
        self.seconds += LIMIT;
    }

    /// Has the engine take each arrival that waits, and reads no log.
    pub(super) async fn takes_all(&mut self) {
        loop {
            match self.takes_next().await.unwrap() {
                Taking::Taken(_) => {}
                Taking::Nothing => break,
                taking @ (Taking::Unknown(_)
                | Taking::PassedOver(_)
                | Taking::Newer(_)
                | Taking::Superseded
                | Taking::Overtaken) => panic!("an arrival was not taken: {taking:?}"),
            }
        }
    }

    /// Has the engine take each arrival that waits, and returns the lines that this wrote on `card`.
    pub(in crate::engine) async fn takes(&mut self, card: CardId) -> Vec<Event> {
        let before = self.both.entries(card).await.len();
        self.takes_all().await;
        let entries = self.both.entries(card).await.into_iter().skip(before);
        entries.map(|entry| entry.event).collect()
    }

    /// Answers a `claim` of the runner `one`, which says that its pool holds `names`.
    pub(super) async fn claims(&mut self, names: &[AttemptRef]) -> Claims {
        let seconds = self.next();
        let given = Given::new(&self.both, self.lease);
        let call = claiming("one", Some(names), 1);
        let answer = calls(&self.both, seconds, &given)
            .claim(&POOL.parse().unwrap(), &call)
            .await;
        match answer.unwrap() {
            Some(ClaimAnswer::Claims(claims)) => claims,
            answer @ (Some(ClaimAnswer::NotActive(_)) | None) => panic!("no claims: {answer:?}"),
        }
    }

    /// Answers a `claim` as [`Program::claims`] does, and returns the attempts that it hands.
    pub(in crate::engine) async fn hands(&mut self, names: &[AttemptRef]) -> Vec<AttemptRef> {
        handed(&self.claims(names).await)
    }

    /// Answers the `return` of `attempt` by the runner `one`, taken as `how` says.
    pub(in crate::engine) async fn returns(&mut self, attempt: AttemptRef, how: ReturnedLoss) {
        let seconds = self.next();
        let given = Given::new(&self.both, self.lease);
        let by = runner("one");
        let call = ReturnCall {
            runner: by.id,
            version: by.version,
            build: by.build,
            card: attempt.card,
            turn: attempt.turn,
            attempt: attempt.attempt,
            how,
        };
        let answer = calls(&self.both, seconds, &given)
            .take_return(&POOL.parse().unwrap(), &call)
            .await;
        assert!(answer.unwrap().is_some(), "there is no such pool");
    }

    /// Returns the attempts of `card` that the store keeps.
    pub(super) async fn kept(&self, card: CardId) -> Vec<KeptAttempt> {
        let unit = self.both.locked(0, &[card]).await;
        let read = self.both.attempts().lock_attempts(unit, card).await;
        read.unwrap().1
    }

    /// Pauses the organisation.
    async fn paused(&mut self) {
        let seconds = self.next();
        let board = self.both.board(seconds);
        let unit = board.begin().await.unwrap();
        let by = ActorId::numbered(1);
        match pause(
            &board,
            &self.both.pools(),
            unit,
            by,
            "The bill is being read.",
        )
        .await
        .unwrap()
        {
            Pausing::Paused(unit, _) => board.finish(unit).await.unwrap(),
            Pausing::Already(pause) => panic!("paused already: {pause:?}"),
        }
    }

    /// Resumes the organisation.
    async fn resumed(&mut self) {
        let seconds = self.next();
        let board = self.both.board(seconds);
        let unit = board.begin().await.unwrap();
        match resume(&self.both.pools(), unit).await.unwrap() {
            Resuming::Resumed(unit, _) => board.finish(unit).await.unwrap(),
            Resuming::NotPaused => panic!("not paused"),
        }
    }
}

/// Returns the attempts that `claims` hands.
pub(super) fn handed(claims: &Claims) -> Vec<AttemptRef> {
    claims.claims.iter().map(HandedClaim::attempt_ref).collect()
}

/// Returns the kind of each of `events`.
pub(super) fn kinds(events: &[Event]) -> Vec<&'static str> {
    events.iter().map(Event::kind).collect()
}

/// A turn runs whole: the engine begins it with an offer, its card moves into work once a pool claims it and not before, each next attempt is offered once the one before is gone, and the fourth counted loss ends it and hands its card on.
///
/// Scenario: a card waits to start, and the engine advances it. Four times, the pool claims, the engine takes what arrived, the pool returns the attempt that it was handed, crashed, and the engine takes that and advances the card. The card's role is read after the beginning, after the first claim is taken, and last.
///
/// Expected behavior:
/// - the first advance begins the turn 1 with its attempt 1; each of the next three offers the next attempt, and the last hands the card on;
/// - the four claims hand the attempts 1 to 4, one each;
/// - the first claim taken writes `attempt.claimed` and the card's move, and each later one its line alone; the first three returns write `attempt.lost`, and the fourth `turn.ended`;
/// - the card waits to start once the turn began, works once the claim is taken, and needs a person at the end; and no attempt is kept.
#[tokio::test]
async fn a_turn_claimed_by_hand_runs_whole_and_ends_at_its_fourth_counted_loss() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;

    let mut advanced = vec![program.advances(card).await];
    let mut roles = vec![program.both.read(card).await.role];
    let (mut claimed, mut wrote) = (Vec::new(), Vec::new());
    for a in 1..=4 {
        claimed.push(handed(&program.claims(&[]).await));
        wrote.push(kinds(&program.takes(card).await));
        roles.push(program.both.read(card).await.role);
        program
            .returns(reference(1, a), ReturnedLoss::Crashed)
            .await;
        wrote.push(kinds(&program.takes(card).await));
        advanced.push(program.advances(card).await);
    }
    let last = program.both.read(card).await.role;
    let kept = program.kept(card).await;
    program.both.remove().await;

    let offered = |a| Advanced::Turned(Turned::Offered(reference(1, a)));
    assert_eq!(
        advanced,
        [
            Advanced::Turned(Turned::Began(reference(1, 1))),
            offered(2),
            offered(3),
            offered(4),
            Advanced::Turned(Turned::HandedOn(TurnNumber::FIRST)),
        ]
    );
    assert_eq!(claimed, [1, 2, 3, 4].map(|a| vec![reference(1, a)]));
    let (claim, loss) = (vec!["attempt.claimed"], vec!["attempt.lost"]);
    assert_eq!(
        wrote,
        [
            vec!["attempt.claimed", "card.moved"],
            loss.clone(),
            claim.clone(),
            loss.clone(),
            claim.clone(),
            loss,
            claim,
            vec!["turn.ended"],
        ]
    );
    let known = [Role::WaitingToStart, Role::Working].map(Open::Known);
    assert_eq!(roles[..2], known);
    assert_eq!(last, Open::Known(Role::NeedsPerson));
    assert_eq!(kept, []);
}

/// Returns the files of the tests' policy, with a tag `heavy` that says how a card's turns run.
fn heavy() -> std::collections::BTreeMap<String, String> {
    let mut files = policy();
    let tag = "\n[tag.heavy]\nmeans = \"Heavy.\"\nrunner = { model = \"a-model\", effort = \"high\", steps = 200, fake = true }\n";
    files.get_mut("tags.toml").unwrap().push_str(tag);
    files
}

/// An attempt's work order names the attempt and its pool, says why its turn began and how the card's tag has it run, and gives what is left of the turn's limit, whole for its first; while an attempt stands, no next one is offered.
///
/// Scenario: a card that waits to start carries a tag that says how its turns run. The engine begins its turn; the pool claims the attempt, and the engine takes that, and advances the card. The pool returns the attempt, preempted; the engine takes that, and advances the card 6,001 s after the claim was taken; and the pool claims again.
///
/// Expected behavior:
/// - the first order says all of that, 240 minutes, and that it may be started for a day from its offer;
/// - with the attempt claimed, the card waits until the claim would lapse, 900 s after the pool made it;
/// - the second order is of the attempt 2, with 139 minutes and a day from its own offer, and is else as the first.
#[tokio::test]
async fn each_attempts_work_order_says_its_turn_and_what_is_left_of_the_limit() {
    let mut program = Program::begun().await;
    program.both.keep(&heavy()).await;
    let card = program.waiting().await;
    program.tagged(card, "heavy").await;

    program.advances(card).await;
    let began = program.seconds;
    let first = program.claims(&[]).await.claims.remove(0).work_order;
    program.takes(card).await;
    let claimed = program.seconds - 1;
    let waits = program.advances(card).await;
    program
        .returns(reference(1, 1), ReturnedLoss::Preempted)
        .await;
    program.seconds = claimed + 5_998;
    program.takes(card).await;
    let next = program.advances(card).await;
    let second = program.claims(&[]).await.claims.remove(0).work_order;
    program.both.remove().await;

    let day = 86_400;
    let order = WorkOrder {
        v: OrderVersion::WRITTEN,
        org: "local".parse().unwrap(),
        pool: POOL.parse().unwrap(),
        card,
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
        kind: Kind::Build.into(),
        why: Occasion::First.into(),
        opening: "The card's first turn of its kind begins.".to_owned(),
        session: OrderSession {
            number: SessionNumber::FIRST,
            start: ConversationStart::New,
            from: None,
        },
        repositories: Vec::new(),
        runner: TagRunner {
            model: Some("a-model".to_owned()),
            fallback: None,
            effort: Some("high".to_owned()),
            steps: NonZeroU32::new(200),
            fake: true,
        },
        limits: OrderLimits {
            minutes: NonZeroU32::new(240).unwrap(),
        },
        not_after: at(began + day),
    };
    assert_eq!(first.read().unwrap(), order);
    // The pool claimed a second before the claim was taken.
    let until = Some(at(claimed - 1 + 900));
    assert_eq!(waits, Advanced::Waits { until });
    assert_eq!(next, Advanced::Turned(Turned::Offered(reference(1, 2))));
    let again = WorkOrder {
        attempt: AttemptNumber::FIRST.next(),
        limits: OrderLimits {
            minutes: NonZeroU32::new(139).unwrap(),
        },
        not_after: at(claimed + 6_001 + day),
        ..order
    };
    assert_eq!(second.read().unwrap(), again);
}

/// While the organisation is paused, no turn begins and no next attempt is offered; once it is resumed, each is.
///
/// Scenario: a card waits to start. The organisation is paused, and the engine advances the card; it is resumed, and the engine advances it again. The pool claims the attempt and returns it, preempted, and the engine takes both. The organisation is paused, the card advanced, the organisation resumed, and the card advanced.
///
/// Expected behavior:
/// - the first advance leaves the turn's beginning, since the organisation is paused, writes nothing and keeps no attempt; the second begins the turn;
/// - the third waits until the turn's limit, and keeps no attempt; the fourth offers the attempt 2.
#[tokio::test]
async fn a_paused_organisation_is_offered_no_attempt_until_it_is_resumed() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    let before = program.both.entries(card).await.len();

    program.paused().await;
    let held = program.advances(card).await;
    let after = (
        program.both.entries(card).await.len(),
        program.kept(card).await,
    );
    program.resumed().await;
    let begins = program.advances(card).await;
    program.claims(&[]).await;
    program
        .returns(reference(1, 1), ReturnedLoss::Preempted)
        .await;
    program.takes(card).await;
    // Of the claim, the return and the last look, the claim was taken first.
    let claimed = program.seconds - 2;
    program.paused().await;
    let waits = (program.advances(card).await, program.kept(card).await);
    program.resumed().await;
    let goes_on = program.advances(card).await;
    program.both.remove().await;

    let begin = Step::Begin(Begin {
        turn: TurnNumber::FIRST,
        session: SessionNumber::FIRST,
        kind: Kind::Build,
        occasion: Occasion::First,
    });
    let why = Unable::Paused;
    assert_eq!(held, Advanced::Left { step: begin, why });
    assert_eq!(after, (before, vec![]));
    assert_eq!(begins, Advanced::Turned(Turned::Began(reference(1, 1))));
    let until = Some(at(claimed + LIMIT));
    assert_eq!(waits, (Advanced::Waits { until }, vec![]));
    assert_eq!(goes_on, Advanced::Turned(Turned::Offered(reference(1, 2))));
}
