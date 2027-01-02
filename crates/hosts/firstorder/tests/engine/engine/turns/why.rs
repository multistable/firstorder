// SPDX-License-Identifier: Apache-2.0
//! Why a card waits, asked just before the engine advances the card or its pool claims: what is told is what then happens. Every state (of a card) is asked for here on the program's own tables, through the use case that an endpoint calls, and the domain's own tests ask the same of whatever card may be; here the two reads are held to each other, the one that the engine's unit makes and the one that a reader's does. The states that wait for people are in `people`, what is told while an attempt is waited for to be gone in `gone`, what is told of an attempt at work beside it in `heard`, and since when, where the board or the policy says what a line (of the log) ended, in `since`.

mod gone;
mod heard;
mod people;
mod since;

use std::collections::BTreeMap;

use access_domain::Email;
use access_ports::Store as _;
use board_application::SignedIn;
use board_ports::{Line, Store as _};
use flow_application::{
    Advanced, Begin, CardCalls as _, CardParts, LeaseNumber, Step, Turned, Unable,
};
use wire::access::Kind;
use wire::board::{ActorId, CardDeclined, CardId, CardTaken, CommentAdded, Role, TagAdded, Why};
use wire::flow::{
    AttemptRef, CardWhy, Ending, Occasion, ReturnedLoss, SessionNumber, Since, StateCode,
    TurnNumber, WaitsOn,
};
use wire::log::Event;
use wire::{Open, Sample, policy};

use super::whole::{LIMIT, Program};
use crate::engine::advance::{accepted, investigation, kept_back};
use crate::engine::arrivals::reference;
use crate::engine::claims::begun;
use crate::engine::offers::LAPSES_AFTER;
use crate::engine::pools::{made, pool, registered};
use crate::engine::{Both, POOL, at, line};
use crate::policy::typed;
use StateCode::{
    AnotherCalled, AtWork, Calling, Closed, DeclineUntold, Gathering, GoneQuiet, InLine,
    LastNotGone, Late, NextStepOwed, NoRoom, NowhereToRun, Offline, OrganisationPaused, Paused,
    StoodStill, Stopping, Taken,
};

/// Grace, whom the policy lists as its owner, so that she reads every card.
const GRACE: u128 = 1;

/// Ada, whom the policy lists as a reporter, so that she reads every card of an open board, and no private words of others.
const ADA: u128 = 0xada;

/// The tags that the tests' policy gains: one more that holds turns, and one that says that nobody accepts a card.
const TAGS: &str = "\n[tag.night]\nmeans = \"By night.\"\nhold = { what = \"turns\" }\n\n[tag.frozen]\nmeans = \"Frozen.\"\naccept = { by = \"nobody\" }\n";

/// Has the engine's lease last past the end of every test, since no beat renews it in a program that a test drives by hand.
const LASTS: &str = "UPDATE fleet SET until = '2028-01-01 00:00:00+00'";

/// Has the engine's lease run out three seconds after the tests' epoch.
const RAN_OUT: &str = "UPDATE fleet SET until = '2027-01-01 00:00:03+00'";

/// How long a pool's runner (of a pool) is silent before its pool is told as offline, in seconds: two minutes, as the flow page (`docs/spec/flow.md`) states.
const SILENT: u32 = 120;

/// How long news gathers after its last line (of the log), in seconds, as the flow page states.
const GATHERS: u32 = 10;

/// That a card waits on the program itself.
const THE_PROGRAM: Option<WaitsOn> = Some(WaitsOn::Program);

/// That a card waits on an admin.
const AN_ADMIN: Option<WaitsOn> = Some(WaitsOn::Admin);

/// That a card waits on an engineer.
const AN_ENGINEER: Option<WaitsOn> = Some(WaitsOn::Engineer);

/// Returns the files of the tests' policy, whose cards of the sample's type ask a yes, with Grace and Ada as its people and with [`TAGS`].
fn read_by_grace() -> BTreeMap<String, String> {
    let mut files = typed("{ feature = { gated = true } }");
    let people = "[[person]]\nemail = \"grace@example.com\"\nname = \"Grace\"\nrole = \"owner\"\n\n[[person]]\nemail = \"ada@example.com\"\nname = \"Ada\"\nrole = \"reporter\"\n";
    files.insert("people.toml".to_owned(), people.to_owned());
    files.get_mut("tags.toml").unwrap().push_str(TAGS);
    files
}

impl Both {
    /// Returns the program of the organisation, whose cards Grace and Ada read, driven by hand from the second after `seconds` by the engine that has the lease `lease`, for as long as the test lasts.
    async fn read_by_grace(self, lease: LeaseNumber, seconds: u32) -> Program {
        self.keep(&read_by_grace()).await;
        let (board, access) = (self.board(seconds), self.access());
        for (address, actor) in [("grace@example.com", GRACE), ("ada@example.com", ADA)] {
            let address: policy::Email = address.parse().unwrap();
            let address = Email::read(&address);
            let unit = board.begin().await.unwrap();
            let person = access.actor(unit, &address, ActorId::numbered(actor));
            board.finish(person.await.unwrap().0).await.unwrap();
        }
        self.empty.kept(LASTS).await.unwrap();
        self.driven(lease, seconds)
    }
}

impl Program {
    /// Returns why `card` waits, as Grace's laptop is told it at the second of the last unit.
    async fn why(&self, card: CardId) -> CardWhy {
        self.why_to(GRACE, card).await
    }

    /// Returns why `card` waits, as the laptop of `reader` is told it at the second of the last unit.
    async fn why_to(&self, reader: u128, card: CardId) -> CardWhy {
        let parts = CardParts {
            organisation: self.both.organisation.clone(),
            access: self.both.access(),
            board: self.both.board(self.seconds),
            readers: self.both.attempts(),
        };
        let reader = SignedIn::Laptop(ActorId::numbered(reader));
        let why = parts.why(reader, &card.to_string()).await;
        why.unwrap().unwrap()
    }

    /// Returns the code of why `card` waits.
    async fn told(&self, card: CardId) -> StateCode {
        known(self.why(card).await.code)
    }

    /// Returns the code of why `card` waits, whom it waits on, and what the engine then did, a second after.
    async fn told_then_advanced(&mut self, card: CardId) -> (StateCode, Option<WaitsOn>, Advanced) {
        let why = self.why(card).await;
        let whom = why.waits_on.map(known);
        (known(why.code), whom, self.advances(card).await)
    }

    /// Creates a card in intake, and writes `lines` on it.
    async fn card_of(&mut self, lines: impl FnOnce(CardId) -> Vec<Line>) -> CardId {
        let card = self.created().await;
        self.seconds += 1;
        self.both.written(self.seconds, &lines(card)).await;
        card
    }
}

/// Returns `told`, which this program knows.
fn known<T>(told: Open<T>) -> T {
    match told {
        Open::Known(told) => told,
        Open::Unknown(word) => panic!("a word that the program does not know: {word}"),
    }
}

/// Returns the line of the tag `id` on `card`.
fn tagged(card: CardId, id: &str) -> Line {
    let tag = TagAdded {
        tag: id.parse().unwrap(),
        plain: false,
        reason: None,
    };
    line(card, Event::TagAdded(tag))
}

/// Returns a person's no to `card`.
fn declined(card: CardId) -> Line {
    let no = CardDeclined::samples().swap_remove(0);
    line(card, Event::CardDeclined(no))
}

/// Returns a person's words on `card`, which reply to none.
fn commented(card: CardId) -> Line {
    let words = CommentAdded::samples().swap_remove(1);
    line(card, Event::CommentAdded(words))
}

/// Returns the lines of an investigation of `card` that did its work, and then `after`.
fn looked_at(card: CardId, after: impl IntoIterator<Item = Line>) -> Vec<Line> {
    let done = investigation(card, Ending::Completed);
    done.into_iter().chain(after).collect()
}

/// From the call of an agent to its stop, what is told of a card is what the engine, or the pool, then does with it; a claim that the engine has not taken yet is told as an agent at work.
///
/// Scenario: a card waits to start. Before each step Grace asks why it waits. The engine begins its turn; the pool claims, and the engine takes the claim and advances the card; the attempt is returned, preempted, and the engine takes that, and offers the next; that one is claimed, and neither it nor its pool is heard of for fifteen minutes, and the engine lapses it, and advances the card again; the pool calls, first as one that could not read what it holds and then naming the attempt, and the engine advances the card after each; the pool lets go of it, and the engine takes that and offers the third; that is claimed, a person takes the card, and the engine stops the turn, and advances the card again; the attempt is returned, the engine takes that, and advances the card.
///
/// Expected behavior:
/// - the card is told, waits on whom, and the engine then does, as the list below says, step by step: on an admin while the pool that has the attempt is silent, and on the program once it calls;
/// - the offer is told as in line, and the pool is then handed it; and the claim is told as an agent at work before the engine has taken it.
#[tokio::test]
async fn an_agents_way_is_told_as_the_engine_and_the_pool_then_go_it() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let card = program.waiting().await;

    let mut seen = vec![program.told_then_advanced(card).await];
    let in_line = (program.told(card).await, program.hands(&[]).await);
    let untaken = program.told(card).await;
    program.takes(card).await;
    let taken = program.seconds - 1;
    seen.push(program.told_then_advanced(card).await);
    program
        .returns(reference(1, 1), ReturnedLoss::Preempted)
        .await;
    program.takes(card).await;
    seen.push(program.told_then_advanced(card).await);
    program.claims(&[]).await;
    program.takes(card).await;
    program.seconds += LAPSES_AFTER;
    seen.push(program.told_then_advanced(card).await);
    seen.push(program.told_then_advanced(card).await);
    program.calls(None).await;
    seen.push(program.told_then_advanced(card).await);
    program.claims(&[reference(1, 2)]).await;
    seen.push(program.told_then_advanced(card).await);
    program.claims(&[]).await;
    program.takes(card).await;
    seen.push(program.told_then_advanced(card).await);
    program.claims(&[]).await;
    program.takes(card).await;
    let person = CardTaken::samples().swap_remove(0);
    program.writes(Event::CardTaken(person), card).await;
    seen.push(program.told_then_advanced(card).await);
    seen.push(program.told_then_advanced(card).await);
    program
        .returns(reference(1, 3), ReturnedLoss::Crashed)
        .await;
    program.takes(card).await;
    seen.push(program.told_then_advanced(card).await);
    program.both.remove().await;

    let waits = |until| Advanced::Waits { until };
    let limit = waits(Some(at(taken + LIMIT)));
    let step = |a, turned: fn(AttemptRef) -> Turned| Advanced::Turned(turned(reference(1, a)));
    assert_eq!(
        seen,
        [
            (Calling, THE_PROGRAM, step(1, Turned::Began)),
            // The pool claimed a second before the engine took that.
            (
                AtWork,
                THE_PROGRAM,
                waits(Some(at(taken - 1 + LAPSES_AFTER)))
            ),
            (AnotherCalled, THE_PROGRAM, step(2, Turned::Offered)),
            (Offline, AN_ADMIN, step(2, Turned::Lapsed)),
            (Offline, AN_ADMIN, limit.clone()),
            (GoneQuiet, THE_PROGRAM, limit.clone()),
            (Stopping, THE_PROGRAM, limit.clone()),
            (AnotherCalled, THE_PROGRAM, step(3, Turned::Offered)),
            (Stopping, THE_PROGRAM, step(3, Turned::Stopping)),
            (Stopping, THE_PROGRAM, limit),
            (Taken, AN_ENGINEER, waits(None)),
        ]
    );
    assert_eq!(in_line, (InLine, vec![reference(1, 1)]));
    assert_eq!(untaken, AtWork);
}

/// Where agents run is told as the engine and a claim then find it: that there is no place, that the place has no room for the kind, and that it is offline since its runner (of a pool) last called.
///
/// Scenario: in an organisation with no pool, one card waits to start and another to be looked at; Grace asks why each waits, and the engine advances it. A pool with no slot for a build and one for an investigation is made, and its runner registers; Grace asks, and the engine advances, again. The pool claims, returns what it was handed, preempted, and the engine takes that and offers the next. Two minutes after the claim Grace asks of both; the pool claims again, and she asks once more.
///
/// Expected behavior:
/// - with no pool, neither turn begins, and each card waits on an admin; with one, both begin;
/// - the build is then told as without room, before and after each claim, which hands it to nobody; the investigation is in line, and is handed;
/// - after two minutes the investigation is told as offline, since the last claim, and waits on an admin; once the pool calls, it is handed, and is at work.
#[tokio::test]
async fn where_agents_run_is_told_as_a_claim_then_finds_it() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let mut program = both.read_by_grace(lease, 1).await;
    let (build, look) = (program.waiting().await, program.created().await);

    let mut seen = Vec::new();
    for card in [build, look] {
        seen.push(program.told_then_advanced(card).await);
    }
    made(&program.both, &pool(POOL, 0)).await.unwrap();
    let pools = program.both.pools();
    assert!(registered(&program.both, &pools, program.seconds, POOL, "one").await);
    for card in [build, look] {
        seen.push(program.told_then_advanced(card).await);
    }
    let offered = [program.told(build).await, program.told(look).await];
    let handed = program.hands(&[]).await;
    let called = program.seconds;
    let no_room = program.told(build).await;
    program
        .returns(reference(2, 1), ReturnedLoss::Preempted)
        .await;
    program.takes(look).await;
    program.advances(look).await;
    program.seconds = called + SILENT;
    let silent = program.why(look).await;
    let still = program.told(build).await;
    let again = program.hands(&[]).await;
    let last = [program.told(build).await, program.told(look).await];
    program.both.remove().await;

    let left = |kind| Advanced::Left {
        step: Step::Begin(Begin {
            turn: TurnNumber::FIRST,
            session: SessionNumber::FIRST,
            kind,
            occasion: Occasion::First,
        }),
        why: Unable::NoPool,
    };
    let began = |n| Advanced::Turned(Turned::Began(reference(n, 1)));
    assert_eq!(
        seen,
        [
            (NowhereToRun, AN_ADMIN, left(Kind::Build)),
            (NowhereToRun, AN_ADMIN, left(Kind::Investigate)),
            (Calling, THE_PROGRAM, began(1)),
            (Calling, THE_PROGRAM, began(2)),
        ]
    );
    assert_eq!(
        (offered, no_room, still),
        ([NoRoom, InLine], NoRoom, NoRoom)
    );
    let since = Since {
        at: at(called),
        line: None,
    };
    assert_eq!((known(silent.code), silent.since), (Offline, since));
    assert_eq!(silent.waits_on.map(known), AN_ADMIN);
    assert_eq!(handed, [reference(2, 1)]);
    assert_eq!((again, last), (vec![reference(2, 2)], [NoRoom, AtWork]));
}

/// A card whose turn the pause of its organisation keeps back is told so, and waits on an admin, for as long as the engine leaves that turn for the pause; once the organisation is resumed, its agent is called.
///
/// Scenario: a card waits to start, and its organisation is paused. Grace asks why the card waits, and the engine advances it; the organisation is resumed, and both do so once more.
///
/// Expected behavior:
/// - first its organisation is paused, since the line that paused it, and the engine leaves the beginning of its turn for that;
/// - then an agent is being called, and the turn begins.
#[tokio::test]
async fn a_card_that_a_pause_keeps_back_is_an_admins_until_the_organisation_is_resumed() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let card = program.waiting().await;

    let pause = program.paused().await;
    let since = program.why(card).await.since;
    let mut seen = vec![program.told_then_advanced(card).await];
    program.resumed().await;
    seen.push(program.told_then_advanced(card).await);
    program.both.remove().await;

    assert_eq!((since.at, since.line), (pause.since, Some(pause.line)));
    let left = kept_back(TurnNumber::FIRST, Kind::Build);
    let begins = Advanced::Turned(Turned::Began(reference(1, 1)));
    assert_eq!(
        seen,
        [
            (OrganisationPaused, AN_ADMIN, left),
            (Calling, THE_PROGRAM, begins),
        ]
    );
}

/// A step that begins no turn is told as the program's own next step, and the engine then takes it: a turn's end at its limit, a hand-on, and each move of the platform's; and the turn that comes after is told as called only once it can begin.
///
/// Scenario: an investigation is begun and claimed, and reaches its limit; the engine ends it, and hands the card on; a person comments, and ten seconds pass; the engine advances the card; the pool, silent since its claim, calls and names the attempt, and the engine advances the card again; the pool lets go of the attempt, the engine takes that, and advances the card. A second card is accepted, a third declined before any agent looked at it, and a fourth after, and the engine advances each, the last two twice. A fifth, looked at, is commented on, and advanced at once and ten seconds later. Grace asks why each waits before each advance.
///
/// Expected behavior:
/// - the card is told, waits on whom, and the engine then does, as the list below says, step by step: the attempt that stands in the next turn's way is an admin's to look at while its pool is silent, and the program's to wait out once it calls;
/// - the declined card that an agent had looked at is told as owing its reporter the no, and that turn begins; the other is told as closed, and is retired.
#[tokio::test]
async fn a_step_of_the_programs_own_is_told_so_and_then_taken() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let mut seen = Vec::new();

    let late = program.created().await;
    program.advances(late).await;
    program.claims(&[]).await;
    program.takes(late).await;
    program.seconds += LIMIT;
    seen.push(program.told_then_advanced(late).await);
    seen.push(program.told_then_advanced(late).await);
    program.writes(commented(late).event, late).await;
    program.seconds += GATHERS;
    seen.push(program.told_then_advanced(late).await);
    program.claims(&[reference(1, 1)]).await;
    seen.push(program.told_then_advanced(late).await);
    program.claims(&[]).await;
    program.takes(late).await;
    seen.push(program.told_then_advanced(late).await);
    let yes = program.card_of(|card| vec![accepted(card)]).await;
    seen.push(program.told_then_advanced(yes).await);
    let no = program.card_of(|card| vec![declined(card)]).await;
    let told_no = program
        .card_of(|card| looked_at(card, [declined(card)]))
        .await;
    for card in [no, no, told_no, told_no] {
        seen.push(program.told_then_advanced(card).await);
    }
    let news = program
        .card_of(|card| looked_at(card, [commented(card)]))
        .await;
    let written = program.seconds;
    seen.push(program.told_then_advanced(news).await);
    program.seconds = written + GATHERS;
    seen.push(program.told_then_advanced(news).await);
    program.both.remove().await;

    let second = |n| AttemptRef {
        turn: TurnNumber::FIRST.next(),
        ..reference(n, 1)
    };
    let moves = |to, why| Advanced::Moved { to, why };
    let begins = Step::Begin(Begin {
        turn: TurnNumber::FIRST.next(),
        session: SessionNumber::FIRST,
        kind: Kind::Investigate,
        occasion: Occasion::News,
    });
    let stands = || Advanced::Left {
        step: begins,
        why: Unable::AttemptStands,
    };
    let turned = Advanced::Turned;
    let on_it = |code, did| (code, THE_PROGRAM, did);
    let gathers = Advanced::Waits {
        until: Some(at(written + GATHERS)),
    };
    assert_eq!(
        seen,
        [
            on_it(
                NextStepOwed,
                turned(Turned::Ended(reference(1, 1), Ending::OverDeadline))
            ),
            on_it(NextStepOwed, turned(Turned::HandedOn(TurnNumber::FIRST))),
            (Offline, AN_ADMIN, stands()),
            on_it(LastNotGone, stands()),
            on_it(Calling, turned(Turned::Began(second(1)))),
            on_it(NextStepOwed, moves(Role::WaitingToStart, Why::Accepted)),
            on_it(NextStepOwed, moves(Role::Dropped, Why::Declined)),
            (Closed, None, Advanced::Retired),
            on_it(NextStepOwed, moves(Role::Dropped, Why::Declined)),
            on_it(DeclineUntold, turned(Turned::Began(second(4)))),
            on_it(Gathering, gathers),
            on_it(Calling, turned(Turned::Began(second(5)))),
        ]
    );
}

/// A card at which the program fails is told as the program's own lateness, since the first failure, and never as waiting for a person, though a person holds it back too; once a step of it is taken, it is told as before. Where no engine has the lease, every card is told that the program stands still, but a closed one.
///
/// Scenario: a paused card, and one that was closed. The engine keeps that its step of the paused card failed, twice, ten seconds apart, and Grace asks why the card waits; the engine then advances the card, and she asks again. The engine's lease then runs out, and she asks of both.
///
/// Expected behavior:
/// - after the failures the card is told as late, since the first, waiting on the program, with no row of the policy; and once it was advanced, as paused, waiting on an engineer;
/// - once the lease ran out, it is told that the program stands still, since the lease's end, waiting on the program; the closed card is closed, and waits on nobody.
#[tokio::test]
async fn a_card_at_which_the_program_fails_waits_on_the_program_and_no_person() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let paused = program
        .card_of(|card| looked_at(card, [tagged(card, "paused")]))
        .await;
    let closed = program.card_of(|card| vec![declined(card)]).await;
    program.advances(closed).await;
    let told = |why: CardWhy| (known(why.code), why.waits_on.map(known), why.policy);

    let failed = program.seconds;
    program.both.failed(failed, lease, paused).await;
    program.seconds += 10;
    program.both.failed(program.seconds, lease, paused).await;
    let late = program.why(paused).await;
    program.advances(paused).await;
    let mended = program.why(paused).await;
    program.both.empty.kept(RAN_OUT).await.unwrap();
    let still = program.why(paused).await;
    let over = program.told(closed).await;
    program.both.remove().await;

    let alone = |at| Since { at, line: None };
    assert_eq!(late.since, alone(at(failed)));
    assert_eq!(told(late), (Late, Some(WaitsOn::Program), None));
    assert_eq!(known(mended.code), Paused);
    assert_eq!(mended.waits_on.map(known), Some(WaitsOn::Engineer));
    assert_eq!(still.since, alone(at(3)));
    assert_eq!(told(still), (StoodStill, Some(WaitsOn::Program), None));
    assert_eq!(over, Closed);
}
