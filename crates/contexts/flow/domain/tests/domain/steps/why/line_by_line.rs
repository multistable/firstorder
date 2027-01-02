// SPDX-License-Identifier: Apache-2.0
//! Since when a card is as it is told, after each of every three acts that may come to it one after another: what is told anew is so since the line (of the log) of that act, and what is told still is so since it was.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_flow_domain::{
    AfterConsult, Attempt, Decided, Gate, KeptAttempt, Run, Step, Turn, judge,
};
use wire::Open;
use wire::access::Kind;
use wire::board::{Addressee, AskId, Grounds, Holder, Role, TagId, Via};
use wire::flow::{Ending, Occasion, Since, StateCode, TurnStarted};
use wire::log::Event;

use super::asks::withdrawn;
use super::ended::tags;
use super::told::number;
use super::{CONSULT, Card, NOW, answer_held, asked, going, line, new, over, tagged, untagged};
use crate::fixtures::{at, begun, claimed, ended, kept, moved, passed, person, sample};

/// What may come to a card, each by one line (of the log), but a hand-over, which is two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    /// A person comments.
    Comments,
    /// A person takes it.
    Takes,
    /// That person hands it back.
    HandsBack,
    /// An engineer accepts it.
    Accepts,
    /// A person closes it, as done.
    Closes,
    /// A person opens it again.
    OpensAgain,
    /// A person moves it into this role.
    MovesInto(Role),
    /// This tag is put on it.
    Puts(&'static str),
    /// This tag is taken off it.
    TakesOff(&'static str),
    /// A person is asked: for its yes, where it has none.
    Asks,
    /// That ask is withdrawn.
    Withdraws,
    /// The answering turn that a pool has hands its answer over, after the ask that holds it.
    HandsOver,
    /// An engineer passes that answer on, whether or not its ask was settled before.
    PassesOn,
    /// The ask that holds that answer is withdrawn.
    KeepsBack,
    /// Its organisation is paused, by a line that the log numbers among the card's own.
    Pauses,
    /// The engine begins the turn that it owes.
    Begins,
    /// The pool claims the turn's attempt.
    Claims,
    /// The turn that a pool has ends so.
    Ends(Ending),
    /// The turn ends, as it has to stop.
    Stops,
    /// The engine hands it on.
    HandsOn,
    /// The engine says that its consult went unanswered.
    SaysUnanswered,
}

use Act::{
    Accepts, Asks, Begins, Claims, Closes, Comments, Ends, HandsBack, HandsOn, HandsOver,
    KeepsBack, MovesInto, OpensAgain, PassesOn, Pauses, Puts, SaysUnanswered, Stops, Takes,
    TakesOff, Withdraws,
};

/// Every act that is tried on each card.
const ACTS: [Act; 29] = [
    Comments,
    Takes,
    HandsBack,
    Accepts,
    Closes,
    OpensAgain,
    MovesInto(Role::Intake),
    MovesInto(Role::Working),
    MovesInto(Role::NeedsPerson),
    MovesInto(Role::AwaitingSignoff),
    Puts("night"),
    TakesOff("night"),
    Puts("frozen"),
    TakesOff("frozen"),
    Puts("shut"),
    TakesOff("shut"),
    Asks,
    Withdraws,
    HandsOver,
    PassesOn,
    KeepsBack,
    Pauses,
    Begins,
    Claims,
    Ends(Ending::Completed),
    Ends(Ending::Failed),
    Stops,
    HandsOn,
    SaysUnanswered,
];

/// The states that are told in whatever column the card stands, so that a move into another changes nothing of them.
const IN_ANY_COLUMN: [StateCode; 6] = [
    StateCode::InLine,
    StateCode::AtWork,
    StateCode::Stopping,
    StateCode::Taken,
    StateCode::HeldByTag,
    StateCode::NextStepOwed,
];

/// The states whose time is asked about: the test names the others, and says why each is left out.
const ASKED_ABOUT: [StateCode; 17] = [
    StateCode::Calling,
    StateCode::InLine,
    StateCode::AtWork,
    StateCode::Stopping,
    StateCode::Taken,
    StateCode::HeldByTag,
    StateCode::OrganisationPaused,
    StateCode::NobodyAccepts,
    StateCode::HasItsYes,
    StateCode::NoYes,
    StateCode::PutToAPerson,
    StateCode::AnswerHeld,
    StateCode::Asked,
    StateCode::HandedOn,
    StateCode::NothingNew,
    StateCode::AwaitsSignoff,
    StateCode::NextStepOwed,
];

/// What is told of a card: its code, what in the policy decides it, and since when.
type Told = (StateCode, Option<String>, Since);

/// Returns what is told of `card`, an hour after noon.
fn told(card: &Card) -> Told {
    let why = card.why().unwrap();
    (why.state.code(), why.key, why.since)
}

/// Returns the number of the turn that runs in `run`, where one does.
fn turn_of(run: &Run) -> Option<u32> {
    match &run.turn {
        Turn::Running(running) => Some(running.turn.to_string().parse().unwrap()),
        Turn::Settled(_) => None,
    }
}

/// Returns whether the store keeps of `card` an attempt that is as `is` says.
fn keeps(card: &Card, is: Attempt) -> bool {
    card.unlogged.kept.iter().any(|kept| kept.is == is)
}

/// Returns whether `card`, whose run is `run`, has its yes and two tags by which nobody accepts it, of which `id` was put on it first.
fn is_first_of_two(card: &Card, run: &Run, id: &str) -> bool {
    let bars = card.detail.bars.iter();
    let put: Vec<_> = bars
        .filter_map(|bar| Some((*run.tagged.get(bar)?, bar.as_str())))
        .collect();
    let first = put.iter().min().is_some_and(|(_, first)| *first == id);
    card.situation.decided == Decided::Yes && put.len() == 2 && first
}

/// Returns the act by which the program takes its next step of `card`, whose run is `run`, with the line (of the log) that it writes; or none where that is to wait, or a step that no card of the walk owes, or to begin a turn that a pause of the organisation keeps back.
fn next_of(card: &Card, run: &Run) -> Option<(Act, Event)> {
    match judge(run, &card.situation, at(NOW)).step {
        Step::Begin(_) if card.unlogged.paused_since.is_some() => None,
        Step::Begin(begin) => {
            let started = TurnStarted {
                turn: begin.turn,
                session: begin.session,
                kind: begin.kind.into(),
                occasion: begin.occasion.into(),
                may_read: None,
            };
            Some((Begins, Event::TurnStarted(started)))
        }
        Step::Stop {
            turn: _,
            attempt: _,
            cause: _,
        } => turn_of(run).map(|n| (Stops, ended(n, 1, Ending::Stopped))),
        Step::HandOn { turn: _ } => Some((HandsOn, sample("card.handed_on"))),
        Step::Unanswered { consult: _ } => Some((SaysUnanswered, sample("consult.unanswered"))),
        Step::End {
            turn: _,
            attempt: _,
        }
        | Step::Move { to: _, why: _ }
        | Step::Wait { until: _ }
        | Step::Retire => None,
    }
}

/// Returns the line (of the log) that a person writes on `card`, whose run is `run`, by `act`, or none where the board would not take it of the card as it stands, or it is an act of the program's.
fn by_people(card: &Card, run: &Run, act: Act) -> Option<Event> {
    let situation = &card.situation;
    let (open, held) = (!situation.closed, situation.holder == person().into());
    let accepted = situation.decided == Decided::Yes;
    let on = |id| run.tagged.contains_key(&tags(&[id])[0]);
    let role = match situation.role {
        Open::Known(role) => role,
        Open::Unknown(_) => return None,
    };
    let may_accept = || open && !accepted && (held || card.detail.barred_by.is_none());
    let answer_held = !situation.held_answers.is_empty();
    let answered = Some(AfterConsult::Answered(CONSULT));
    match act {
        Comments => Some(sample("comment.added")),
        Takes => (open && !held).then(|| sample("card.taken")),
        HandsBack => (open && held).then(|| sample("card.handed_back")),
        Accepts => may_accept().then(|| sample("card.accepted")),
        Closes => open.then(|| sample("card.closed")),
        OpensAgain => (!open).then(|| sample("card.reopened")),
        MovesInto(to) => (role != to).then(|| moved(role, to, Grounds::Own)),
        Puts(id) => (!on(id)).then(|| tagged(id)),
        TakesOff(id) => (on(id) && !is_first_of_two(card, run, id)).then(|| untagged(id)),
        Withdraws => (!card.detail.asks.is_empty()).then(|| withdrawn(21)),
        PassesOn => (answer_held || run.after_consult == answered).then(passed),
        KeepsBack => answer_held.then(|| withdrawn(28)),
        Pauses => (card.unlogged.paused_since.is_none()).then(|| sample("org.paused")),
        Asks | HandsOver | Begins | Claims | Ends(_) | Stops | HandsOn | SaysUnanswered => None,
    }
}

/// Returns the line (of the log) that the program or an agent writes on `card`, whose run is `run`, by `act`, where the program's next step is not that act; or none where neither would write it, or it is an act of a person's.
fn by_the_program(card: &Card, run: &Run, act: Act) -> Option<Event> {
    let turn_in = |is| turn_of(run).filter(|_| keeps(card, is));
    match act {
        Asks => {
            let first = card.detail.asks.is_empty() && card.detail.settled.is_empty();
            (first && !card.situation.closed).then(|| asked(21))
        }
        HandsOver => turn_in(Attempt::Claimed)
            .filter(|_| card.situation.consult.is_some())
            .map(|_| sample("handover.given")),
        Claims => turn_in(Attempt::Offered).map(|n| claimed(n, 1)),
        Ends(how) => turn_in(Attempt::Claimed).map(|n| ended(n, 1, how)),
        Comments | Takes | HandsBack | Accepts | Closes | OpensAgain | MovesInto(_) | Puts(_)
        | TakesOff(_) | Withdraws | PassesOn | KeepsBack | Pauses | Begins | Stops | HandsOn
        | SaysUnanswered => None,
    }
}

/// Has each ask that stands on `card` be settled, which was for its yes where it has none.
fn settle(card: &mut Card) {
    let settled: Vec<AskId> = card.detail.asks.drain(..).map(|(ask, _)| ask).collect();
    if card.situation.decided == Decided::Awaited {
        card.detail.asked_for_a_yes.extend(&settled);
    }
    card.detail.settled.extend(settled);
}

/// Returns each act that may come to `card` as it stands, with the card once it came, `s` seconds after noon. Where the program's next step is to stop its turn, to hand it on or to say that its consult went unanswered, nothing comes before that but a comment.
fn after(card: &Card, s: u32) -> Vec<(Act, Card)> {
    let run = card.log.run();
    let next = next_of(card, &run);
    let at_once = next.as_ref().is_some_and(|(next, _)| *next != Begins);
    let after = |act| {
        let own = next.as_ref().filter(|(next, _)| *next == act);
        let (via, event) = match own {
            Some((_, event)) => (Via::Engine, event.clone()),
            None if at_once && act != Comments => return None,
            None => match by_people(card, &run, act) {
                Some(event) => (Via::Page, event),
                None => (Via::Engine, by_the_program(card, &run, act)?),
            },
        };
        let mut card = card.clone();
        if act == HandsOver {
            card.log = card.log.by(Via::Turn, s, asked(28));
        }
        card.log = card.log.by(via, s, event);
        Some((act, tells(card, act, s)?))
    };
    ACTS.into_iter().filter_map(after).collect()
}

/// Returns `card`, whose last line (of the log) wrote `act`, `s` seconds after noon, with what the board and the store tell of it then.
fn tells(mut card: Card, act: Act, s: u32) -> Option<Card> {
    match act {
        Comments | HandsOn => {}
        Takes => card.situation.holder = person().into(),
        HandsBack => card.situation.holder = Holder::Program.into(),
        Accepts => {
            settle(&mut card);
            card.situation.decided = Decided::Yes;
        }
        Closes => {
            card.situation.role = Role::Done.into();
            card.situation.closed = true;
            card.situation.consult = None;
        }
        OpensAgain => {
            card.situation.role = Role::Working.into();
            card.situation.closed = false;
        }
        MovesInto(role) => {
            card.situation.role = role.into();
            card.situation.closed = false;
        }
        Puts(_) | TakesOff(_) => {
            let on = card.log.run().tagged;
            let of = |tags: &[TagId]| -> Vec<TagId> {
                let on = tags.iter().filter(|tag| on.contains_key(*tag));
                on.cloned().collect()
            };
            card.situation.turns_held_by = of(&card.detail.holds);
            card.detail.barred_by = of(&card.detail.bars).into_iter().next();
        }
        Asks => card.detail.asks = vec![(AskId::numbered(21), Addressee::Engineer.into())],
        Withdraws => settle(&mut card),
        HandsOver => {
            card.situation.consult = None;
            card.situation.held_answers = vec![CONSULT];
        }
        PassesOn | KeepsBack => card.situation.held_answers.clear(),
        Pauses => {
            let since = line(s, card.log.lines());
            card.situation.organisation_paused = since.line;
            card.unlogged.paused_since = Some(since);
        }
        Begins => {
            let turn = turn_of(&card.log.run())?;
            card.unlogged.kept = vec![kept(turn, 1, Attempt::Offered)];
        }
        Claims => card.unlogged.kept = vec![at_work(turn_of(&card.log.run())?)],
        Ends(_) | Stops => card.unlogged.kept.clear(),
        SaysUnanswered => card.situation.consult = None,
    }
    Some(card)
}

/// Returns the first attempt of the turn numbered `n`, which an agent has, and which was heard of ten seconds before the card is asked about.
fn at_work(n: u32) -> KeptAttempt {
    KeptAttempt {
        heard: Some(at(NOW - 10)),
        ..kept(n, 1, Attempt::Claimed)
    }
}

/// Returns each card that the walk starts from: one that nothing came to; one in intake that an agent looked at, without a yes and with one; such a card with no yes that its agent moved into needs person; one that was built; one that is being built for a comment; and three that asked a consult: one whose answering turn ended with no answer, one whose answering turn is at work, and one whose build a stop ended and whose answer is held.
fn starts() -> [Card; 9] {
    let looked = over(Kind::Investigate, Ending::Completed);
    let needs = moved(Role::Intake, Role::NeedsPerson, Grounds::Own);
    let put = (going(Kind::Investigate).by(Via::Turn, 25, needs)).by(
        Via::Engine,
        30,
        ended(1, 1, Ending::Completed),
    );
    let built = over(Kind::Build, Ending::Completed);
    let again = (built.clone().person(40, sample("comment.added")))
        .by(Via::Engine, 50, begun(2, 1, Kind::Build, Occasion::News))
        .by(Via::Engine, 55, claimed(2, 1));
    let consulted = |s, event| {
        let answering = begun(2, 2, Kind::Investigate, Occasion::Consulted);
        let log = (going(Kind::Build).by(Via::Turn, 25, sample("consult.asked")))
            .by(Via::Engine, 30, ended(1, 1, Ending::Completed))
            .by(Via::Engine, 40, answering)
            .by(Via::Engine, s, event);
        let mut card = Card::new(log, Role::Working);
        card.situation.consult = Some(CONSULT);
        card
    };

    [
        Card::new(new(), Role::Intake).undecided(),
        Card::new(looked.clone(), Role::Intake).undecided(),
        Card::new(looked.person(40, sample("card.accepted")), Role::Intake),
        Card::new(put, Role::NeedsPerson).undecided(),
        Card::new(built, Role::Working),
        Card::new(again, Role::Working).keeping(at_work(2)),
        consulted(50, ended(2, 1, Ending::Completed)),
        consulted(45, claimed(2, 1)).keeping(at_work(2)),
        answer_held(Ending::Stopped),
    ]
    .map(|mut card| {
        card.situation.gate = Gate::Untyped;
        card.detail.holds = tags(&["night"]);
        card.detail.bars = tags(&["frozen", "shut"]);
        card
    })
}

/// Returns since when `card` is as `now` tells it, by what was told of it before `act`, whose line (of the log) is `this`: since that line, where it is told anew, or what it waits for is what its column says and it was moved into that; else since it was.
fn ruled(card: &Card, act: Act, (before, now): (&Told, &Told), this: Since) -> Since {
    let anew = (&before.0, &before.1) != (&now.0, &now.1);
    // A consult is owed its answer wherever the card stands.
    let anywhere = IN_ANY_COLUMN.contains(&now.0) || card.situation.consult.is_some();
    let enters = match act {
        MovesInto(_) => !anywhere,
        Comments | Takes | HandsBack | Accepts | Closes | OpensAgain | Puts(_) | TakesOff(_)
        | Asks | Withdraws | HandsOver | PassesOn | KeepsBack | Pauses | Begins | Claims
        | Ends(_) | Stops | HandsOn | SaysUnanswered => false,
    };
    if anew || enters { this } else { before.2 }
}

/// Of whatever three of these acts come to a card one after another, each tells what it changed and nothing else: where the code or the policy's word is another than before it, it is told since its line; and where both are the same, so is the time, unless what the card waits for is what its column says, and this act moved it there.
///
/// Scenario: every sequence of up to three of the acts above, where the board takes each of the card as it stands then, or the program does it next, from each of the nine cards that `starts` returns, in an organisation with a pool that calls, under a policy whose tag `night` holds turns and whose tags `frozen` and `shut` say that nobody accepts a card. The three come 1,000, 1,100 and 1,200 seconds after noon, and the card is asked about before the first and after each, an hour after noon. Left out, since no line of the card's gives them, or the line is not the one that came last:
/// - `gathering`, `offline`, `no_room`, `nowhere_to_run`, `last_not_gone`, `another_called`, `gone_quiet`, `late` and `stood_still`, which rest on the clock or on what the store alone knows;
/// - `awaits_yes` and `landing`, which are told since the card entered its column, and `closed`, since it was closed, whatever was told of it since;
/// - `paused` and `decline_untold`, which this policy and these acts give no card: their cases stand with those of the other states;
/// - the line `turn.stopping`, and a second cause to stop a turn that has to: the program stops a turn at once here;
/// - what no act here brings, as a no, a pull, a second ask, or a move of the platform's, so that a card that is accepted in intake stays there with its yes;
/// - the resuming of an organisation, which no line of the card's says; and, of a card that has its yes, the taking off of the tag that was put on it first of two that say that nobody accepts it, since its sentence names neither.
///
/// Expected behavior:
/// - what is told after each act is told since the line that the rule above gives;
/// - each other state is told somewhere on the way, so that none goes unasked.
#[test]
fn each_line_moves_the_time_of_what_it_changes_and_of_nothing_else() {
    // The first fault of each act and the state that is told after it.
    let mut faults = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut cards: Vec<_> = starts()
        .into_iter()
        .map(|card| (told(&card), card, Vec::new()))
        .collect();
    for s in [1_000, 1_100, 1_200] {
        let mut next = Vec::new();
        for (before, card, acts) in &cards {
            for (act, card) in after(card, s) {
                let this = line(s, card.log.lines());
                let now = told(&card);
                let acts: Vec<Act> = acts.iter().copied().chain([act]).collect();
                if ASKED_ABOUT.contains(&now.0) {
                    seen.insert(number(now.0));
                    let ruled = ruled(&card, act, (before, &now), this);
                    if now.2 != ruled {
                        let fault = format!("{acts:?}: {before:?}, then {now:?}, ruled {ruled:?}");
                        faults
                            .entry(format!("{act:?}, {:?}", now.0))
                            .or_insert(fault);
                    }
                }
                next.push((now, card, acts));
            }
        }
        cards = next;
    }

    assert_eq!(faults, BTreeMap::new());
    assert_eq!(seen, ASKED_ABOUT.map(number).into());
}
