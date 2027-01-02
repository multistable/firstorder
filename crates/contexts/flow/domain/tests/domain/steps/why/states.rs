// SPDX-License-Identifier: Apache-2.0
//! Each state (of a card) with the one sentence that is said of it, on a card of which it is so.

use std::collections::BTreeSet;

use firstorder_flow_domain::{
    AgentState, Attempt, CardState, GATHERS_AT_MOST_SECONDS, Gate, KeptAttempt,
    LAPSES_AFTER_MINUTES, PoolHeard, Situation, Slots, Unsaid,
};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{
    Addressee, AskId, CardType, ConsultId, Grounds, Holder, Role, Seq, Via, Why as Code,
};
use wire::flow::{Ending, Loss, Since, StateCode, WaitsOn};

use super::told::{CODES, TOLD, number};
use super::{Card, NOW, asked, building, going, heard, line, new, offered, over, tagged, took};
use crate::fixtures::{Log, at, declined, kept, lost, moved, newer_end, platform, sample};

/// Returns `log` with a move of the card from `from` into `to` that its agent makes, 70 seconds after noon.
fn into(log: Log, from: Role, to: Role) -> Log {
    log.by(Via::Turn, 70, moved(from, to, Grounds::Own))
}

/// Returns a card in intake whose investigation is over, and on which the tag `id` was put 70 seconds after noon, as one whose hold stops turns.
fn held_by(id: &str) -> Card {
    let log = over(Kind::Investigate, Ending::Completed).person(70, tagged(id));
    let mut card = Card::new(log, Role::Intake);
    card.situation.turns_held_by = vec![id.parse().unwrap()];
    card
}

/// Returns a card that waits to start, whose build is offered.
fn waiting() -> Card {
    Card::new(going(Kind::Build), Role::WaitingToStart).keeping(offered())
}

/// Returns the states of an agent's work, up to its offer (of an attempt), each with its code.
fn agents_called() -> Vec<(Card, StateCode)> {
    let done = || over(Kind::Investigate, Ending::Completed);
    let mut nowhere = Card::new(new(), Role::Intake).undecided();
    nowhere.unlogged.pool = None;
    let news = |s| Card::new(done().person(s, sample("comment.added")), Role::Intake);
    let mut offline = waiting();
    let silent = PoolHeard {
        heard: Some(at(NOW - 120)),
        ..offline.unlogged.pool.unwrap()
    };
    offline.unlogged.pool = Some(silent);
    let mut no_room = waiting();
    no_room.unlogged.pool = Some(PoolHeard {
        slots: Slots {
            build: 0,
            investigate: 1,
        },
        ..no_room.unlogged.pool.unwrap()
    });
    vec![
        (
            Card::new(new(), Role::Intake).undecided(),
            StateCode::Calling,
        ),
        (news(NOW - 5), StateCode::Gathering),
        (nowhere, StateCode::NowhereToRun),
        (
            news(60).keeping(KeptAttempt {
                stopped: Some(at(25)),
                ..kept(1, 1, Attempt::Leaving)
            }),
            StateCode::LastNotGone,
        ),
        (waiting(), StateCode::InLine),
        (offline, StateCode::Offline),
        (no_room, StateCode::NoRoom),
    ]
}

/// Returns the states of an agent's work once a pool claimed it, each with its code.
fn agents_at_work() -> Vec<(Card, StateCode)> {
    let lapsed = building().by(Via::Engine, 50, lost(1, 1, Loss::Preempted));
    let paused = building().person(70, tagged("paused"));
    vec![
        (
            Card::new(building(), Role::Working).keeping(heard(NOW - 10)),
            StateCode::AtWork,
        ),
        (Card::new(lapsed, Role::Working), StateCode::AnotherCalled),
        (
            Card::new(building(), Role::Working).keeping(heard(NOW - 900)),
            StateCode::GoneQuiet,
        ),
        (
            Card::new(paused, Role::Working)
                .paused()
                .keeping(heard(NOW - 10)),
            StateCode::Stopping,
        ),
    ]
}

/// Returns the states of a card that something holds, or that waits at the gate, each with its code.
fn held_or_at_the_gate() -> Vec<(Card, StateCode)> {
    let done = || over(Kind::Investigate, Ending::Completed);
    let no = done().person(70, sample("card.declined"));
    let mut told_no = Card::new(
        no.by(
            Via::Engine,
            71,
            platform(Role::Intake, Role::Dropped, Code::Declined),
        ),
        Role::Dropped,
    );
    told_no.situation = declined(Role::Dropped);
    let mut waits = Card::new(
        into(done(), Role::Intake, Role::WaitingForYes),
        Role::WaitingForYes,
    )
    .undecided();
    waits.detail.card_type = Some(CardType::try_from("bug".to_owned()).unwrap());
    let mut barred =
        Card::new(done().person(71, tagged("frozen")), Role::WaitingForYes).undecided();
    barred.detail.barred_by = Some("frozen".parse().unwrap());
    let accepted = done().person(70, sample("card.accepted"));
    let unasked = into(done(), Role::Intake, Role::WaitingToStart);
    vec![
        (
            Card::new(took(done()), Role::Intake).taken(),
            StateCode::Taken,
        ),
        (held_by("paused"), StateCode::Paused),
        (held_by("night"), StateCode::HeldByTag),
        (
            Card::new(new(), Role::Intake).in_a_paused_organisation(),
            StateCode::OrganisationPaused,
        ),
        (told_no, StateCode::DeclineUntold),
        (waits, StateCode::AwaitsYes),
        (barred, StateCode::NobodyAccepts),
        (Card::new(accepted, Role::Intake), StateCode::HasItsYes),
        (
            Card::new(unasked, Role::WaitingToStart).undecided(),
            StateCode::NoYes,
        ),
    ]
}

/// Returns the states of a card that waits for a person past the gate, each with its code.
fn a_persons() -> Vec<(Card, StateCode)> {
    let done = || over(Kind::Build, Ending::Completed);
    let mut asks = Card::new(done().by(Via::Turn, 70, asked(21)), Role::Working);
    asks.detail.asks = vec![(AskId::numbered(21), Addressee::Engineer.into())];
    let failed = over(Kind::Build, Ending::Failed).by(Via::Engine, 70, sample("card.handed_on"));
    vec![
        (
            Card::new(
                into(new(), Role::Intake, Role::NeedsPerson),
                Role::NeedsPerson,
            ),
            StateCode::PutToAPerson,
        ),
        (asks, StateCode::Asked),
        (Card::new(failed, Role::Working), StateCode::HandedOn),
        (Card::new(done(), Role::Working), StateCode::NothingNew),
        (
            Card::new(
                into(done(), Role::Working, Role::AwaitingSignoff),
                Role::AwaitingSignoff,
            ),
            StateCode::AwaitsSignoff,
        ),
        (
            Card::new(into(done(), Role::Working, Role::Landing), Role::Landing),
            StateCode::Landing,
        ),
    ]
}

/// Returns the states that are the program's own, and that of a closed card, each with its code.
fn the_programs() -> Vec<(Card, StateCode)> {
    let mut late = held_by("paused");
    late.unlogged.failing_since = Some(at(3_000));
    let mut still = held_by("paused");
    still.unlogged.leased_until = Some(at(3_500));
    let closed = over(Kind::Build, Ending::Completed).person(70, sample("card.closed"));
    vec![
        (late, StateCode::Late),
        (still, StateCode::StoodStill),
        (
            Card::new(over(Kind::Build, Ending::Lost), Role::Working),
            StateCode::NextStepOwed,
        ),
        (Card::new(closed, Role::Done), StateCode::Closed),
    ]
}

/// Each state (of a card) is told of a card of which it is so, by its own code and its own sentence, with whom the card waits on, its station, the policy's word on it and since when; and every code is one that a card reaches.
///
/// Scenario: each card is asked about an hour after noon. A card was created ten seconds after noon; what its first turn does comes after, and what a person or its agent does, 70 seconds after noon. An agent's work: the card owes its first turn; heard a comment five seconds ago; owes a turn, in an organisation with no pool; heard a comment an hour ago, while the store keeps an attempt of its last turn; its build is offered, to a pool that calls, to one silent for two minutes, and to one with no slot for a build; its build is claimed, and heard of ten seconds ago, or fifteen minutes ago; its attempt was lost; it was paused while claimed. Held, or at the gate: a person took it; the tags `paused` and `night` each hold one; it owes its first turn, and its organisation was paused; it was declined, and dropped; it was moved to wait for a yes, as a `bug`; the tag `frozen` says that nobody accepts it; it was accepted in intake; it was moved past the gate with no yes. A person's: it was put to a person with no turn; it asks its engineer; its turn failed, and it was handed on; its turn completed; it was moved to await a sign-off, and to land. The program's: the card is paused, and the program fails at it, or no engine has had the lease (of the engine) for 100 seconds; its turn was lost, and it was not handed on yet; and it was closed.
///
/// Expected behavior:
/// - each card is told its code, its sentence, whom it waits on, its station, the tag or the type that decides it, and since when, as the table `TOLD` writes of its code;
/// - no two states have one sentence;
/// - the cases reach every code that there is.
#[test]
fn each_state_is_told_by_its_own_sentence_of_a_card_that_is_in_it() {
    let mut reached = BTreeSet::new();
    let mut sentences = BTreeSet::new();

    for (card, code) in agents_called()
        .into_iter()
        .chain(agents_at_work())
        .chain(held_or_at_the_gate())
        .chain(a_persons())
        .chain(the_programs())
    {
        let why = card.why().unwrap();
        let says = why.state.says();
        let read = (
            why.state.code(),
            says.as_str(),
            why.state.waits_on(),
            why.station,
            why.key.as_deref(),
            why.since,
        );
        let (_, said, waits_on, station, key, (s, seq)) =
            TOLD.into_iter().find(|told| told.0 == code).unwrap();
        let since = Since {
            at: at(s),
            line: seq.and_then(Seq::new),
        };
        assert_eq!(read, (code, said, waits_on, station, key, since));
        reached.insert(number(code));
        sentences.insert(says);
    }

    assert_eq!(reached, (0..CODES).collect());
    assert_eq!(sentences.len(), CODES);
}

/// A sentence that says how long the program waits says the time that it waits: half a minute at most for news that gathers, and fifteen minutes before an agent is told to have gone quiet.
///
/// Scenario: the sentence of a card whose news gathers, and that of one whose agent has gone quiet, are each read beside the time that the program keeps to, how long news gathers at most and how long after it was last heard of a claim lapses.
///
/// Expected behavior:
/// - the first says `half a minute at most`, and its time is 30 seconds;
/// - the second says `for fifteen minutes`, and its time is 15 minutes.
#[test]
fn a_sentence_that_says_a_time_says_the_programs_own() {
    for (state, says, kept, time) in [
        (
            AgentState::Gathering,
            "half a minute at most",
            GATHERS_AT_MOST_SECONDS,
            30,
        ),
        (
            AgentState::GoneQuiet,
            "for fifteen minutes",
            LAPSES_AFTER_MINUTES,
            15,
        ),
    ] {
        let sentence = CardState::Agent(state).says();

        assert_eq!((sentence.contains(says), kept), (true, time), "{sentence}");
    }
}

/// The sentence of an ask names whom it waits for by their role, and that of a hand-on says what ended the turn, in words of its own for each end.
///
/// Scenario: a card with one open ask, for its engineer, for its reporter, for everyone, and for the reporters of its duplicates; one with two, the later for its reporter and the first for its engineer; and a card handed on after its turn ended in each of the six ways that owe a hand-on, the last of them one that a newer program wrote.
///
/// Expected behavior:
/// - the ask's sentence names `its engineer`, `whoever asked for it`, and `anyone on it` for both of the others, and the card waits on the same role;
/// - of two asks, the one put first is told;
/// - each hand-on opens with its own sentence, written in full below, and closes with what calls an agent again.
#[test]
fn an_ask_names_its_role_and_a_hand_on_names_what_ended_the_turn() {
    let done = || over(Kind::Build, Ending::Completed);
    let asking = |to: Addressee| {
        let mut card = Card::new(done().by(Via::Turn, 70, asked(21)), Role::Working);
        card.detail.asks = vec![(AskId::numbered(21), to.into())];
        card.why().unwrap().state
    };
    for (to, whom, waits_on) in [
        (Addressee::Engineer, "its engineer", WaitsOn::Engineer),
        (
            Addressee::Reporter,
            "whoever asked for it",
            WaitsOn::Reporter,
        ),
        (Addressee::Everyone, "anyone on it", WaitsOn::Anyone),
        (
            Addressee::DuplicateReporters,
            "anyone on it",
            WaitsOn::Anyone,
        ),
    ] {
        let state = asking(to);
        assert_eq!(
            state.says(),
            format!(
                "The card waits for an answer from {whom}. An agent goes on once the answer is there."
            )
        );
        assert_eq!(state.waits_on(), Some(waits_on));
    }

    let log = done()
        .by(Via::Turn, 70, asked(22))
        .by(Via::Turn, 71, asked(21));
    let mut two = Card::new(log, Role::Working);
    two.detail.asks = vec![
        (AskId::numbered(21), Addressee::Reporter.into()),
        (AskId::numbered(22), Addressee::Engineer.into()),
    ];
    let first = two.why().unwrap();
    assert_eq!(
        (first.state.waits_on(), first.since),
        (Some(WaitsOn::Engineer), line(70, 4))
    );

    let handed = |log: Log| {
        let log = log.by(Via::Engine, 70, sample("card.handed_on"));
        Card::new(log, Role::Working).why().unwrap().state.says()
    };
    let newer = going(Kind::Build).by(Via::Engine, 30, newer_end(1, 1, 2));
    for (log, opens) in [
        (
            over(Kind::Build, Ending::Lost),
            "The card's agents were lost too many times.",
        ),
        (
            over(Kind::Build, Ending::OverDeadline),
            "The agent ran out of time.",
        ),
        (
            over(Kind::Build, Ending::Failed),
            "The agent could not go on with the work.",
        ),
        (
            over(Kind::Build, Ending::OutOfSteps),
            "The agent did all that it may do in one go.",
        ),
        (
            over(Kind::Build, Ending::OutOfMoney),
            "The agent spent all that it may spend in one go.",
        ),
        (
            newer,
            "The agent ended in a way that this program does not know.",
        ),
    ] {
        assert_eq!(
            handed(log),
            format!("{opens} A comment calls an agent again.")
        );
    }
}

/// The type of a card that waits for a yes is named where the policy says that its cards ask one, and nowhere else: a type that the policy does not know decides nothing.
///
/// Scenario: a card that waits for a yes is a `bug`, which the policy says is gated; and the same card, under a policy that does not know the type.
///
/// Expected behavior:
/// - the first names `bug` as what decides it, and the second nothing; both wait for the yes.
#[test]
fn a_type_that_the_policy_does_not_know_is_not_named_as_what_asks_the_yes() {
    let log = into(
        over(Kind::Investigate, Ending::Completed),
        Role::Intake,
        Role::WaitingForYes,
    );
    let told = |gate| {
        let mut card = Card::new(log.clone(), Role::WaitingForYes).undecided();
        card.detail.card_type = Some(CardType::try_from("bug".to_owned()).unwrap());
        card.situation.gate = gate;
        let why = card.why().unwrap();
        (why.state.code(), why.key)
    };

    let known = (StateCode::AwaitsYes, Some("bug".to_owned()));
    assert_eq!(told(Gate::Gated), known);
    assert_eq!(told(Gate::Untyped), (StateCode::AwaitsYes, None));
}

/// What no sentence says is told as such, by name, and never as another state.
///
/// Scenario: a card is held by no one, and by a holder that a newer program wrote; it is in a role that a newer program wrote, with nothing new; it is open in done; its open ask is for someone whom a newer program wrote; and its log says that its turn is claimed, and the store keeps no attempt.
///
/// Expected behavior:
/// - each answers no state, and says which of these is so.
#[test]
fn what_no_sentence_says_is_named_and_not_guessed() {
    let done = || Card::new(over(Kind::Build, Ending::Completed), Role::Working);
    let with = |change: &dyn Fn(&mut Situation)| {
        let mut card = done();
        change(&mut card.situation);
        card
    };
    let newer = || json!("newer");
    let mut asks = done();
    asks.detail.asks = vec![(AskId::numbered(21), Open::Unknown(newer()))];
    let at_work = Card::new(building(), Role::Working);

    for (card, unsaid) in [
        (
            with(&|card| card.holder = Open::Known(Holder::NoOne)),
            Unsaid::NoOneHolds,
        ),
        (
            with(&|card| card.holder = Open::Unknown(newer())),
            Unsaid::Newer,
        ),
        (
            with(&|card| card.role = Open::Unknown(newer())),
            Unsaid::Newer,
        ),
        (
            with(&|card| card.role = Open::Known(Role::Done)),
            Unsaid::OpenThoughDone,
        ),
        (asks, Unsaid::Newer),
        (at_work, Unsaid::AtOdds),
    ] {
        assert_eq!(card.why().unwrap_err(), unsaid);
    }
}

/// Returns `card` in an organisation that was paused since `since`.
fn paused_since(mut card: Card, since: Since) -> Card {
    card.situation.paused = since.line;
    card.unlogged.paused_since = Some(since);
    card
}

/// A pause of the organisation is told of a card whose next turn it keeps back, whatever turn that is and wherever it would go, since the later of the pause and of the card's own lines; a turn that runs has to stop by it, and of a card that owes no turn now nothing is told of it.
///
/// Scenario: an hour after noon, in an organisation that was paused 50 seconds after noon, by its line 9: a card that owes its first turn, where there is a pool and where there is none; one that was declined, looked at and dropped; and one whose consult waits for an investigation, for which the pool has no slot. A card that was commented on 60 seconds after noon, by its fourth line, in an organisation that was paused before that, by its line 2; and the same card five seconds after the comment, and where an attempt of its last turn is not known to be gone. A turn that is offered, one whose next attempt is to be, and one that is claimed, each in the first organisation. A card of its that a person took, and one that has nothing new.
///
/// Expected behavior:
/// - the first four are told that the organisation is paused, which waits on an admin, since the pause; and the one that was commented on, since the comment;
/// - its news gathers, or its last agent is not known to be gone, where that is so;
/// - each of the three turns has to stop, since the line that paused the organisation;
/// - the last two are told as anywhere: taken, and with nothing new.
#[test]
fn a_pause_of_the_organisation_is_told_of_a_card_whose_turn_it_keeps_back() {
    let owes = || Card::new(new(), Role::Intake);
    let mut nowhere = owes();
    nowhere.unlogged.pool = None;
    let no = over(Kind::Investigate, Ending::Completed).person(40, sample("card.declined"));
    let mut told_no = Card::new(no, Role::Dropped);
    told_no.situation = declined(Role::Dropped);
    let mut consults = Card::new(over(Kind::Build, Ending::Completed), Role::Working);
    consults.situation.consult = Some(ConsultId::numbered(70));
    consults.unlogged.pool.as_mut().unwrap().slots.investigate = 0;
    let commented = |s| {
        let log = over(Kind::Investigate, Ending::Completed).person(s, sample("comment.added"));
        paused_since(Card::new(log, Role::Intake), line(15, 2))
    };
    let lost_one = building().by(Via::Engine, 50, lost(1, 1, Loss::Crashed));
    let at_work = Card::new(building(), Role::Working).keeping(heard(NOW - 10));
    let stopping = [waiting(), Card::new(lost_one, Role::Working), at_work];
    let others = [
        Card::new(took(new()), Role::Intake).taken(),
        Card::new(over(Kind::Build, Ending::Completed), Role::Working),
    ];
    let told = |card: &Card, now| {
        let why = card.why_at(now).unwrap();
        (why.state.code(), why.state.waits_on(), why.since)
    };
    let paused = |since| (StateCode::OrganisationPaused, Some(WaitsOn::Admin), since);
    let by_the_program = |code, since| (code, Some(WaitsOn::Program), since);

    for card in [owes(), nowhere, told_no, consults] {
        let card = card.in_a_paused_organisation();
        assert_eq!(told(&card, NOW), paused(line(50, 9)));
    }
    assert_eq!(told(&commented(60), NOW), paused(line(60, 4)));
    assert_eq!(
        told(&commented(60), 65),
        by_the_program(StateCode::Gathering, line(60, 4))
    );
    assert_eq!(
        told(&commented(60).keeping(heard(NOW - 10)), NOW),
        by_the_program(StateCode::LastNotGone, line(60, 4))
    );
    for card in stopping {
        let card = card.in_a_paused_organisation();
        assert_eq!(
            told(&card, NOW),
            by_the_program(StateCode::Stopping, line(50, 9))
        );
    }
    assert_eq!(
        others.map(|card| told(&card.in_a_paused_organisation(), NOW)),
        [
            (StateCode::Taken, Some(WaitsOn::Engineer), line(70, 2)),
            (StateCode::NothingNew, Some(WaitsOn::Anyone), line(30, 3)),
        ]
    );
}
