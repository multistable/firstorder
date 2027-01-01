// SPDX-License-Identifier: Apache-2.0
//! Law 79: which asks of a card an act settles as its line folds, by whom and when, and which it leaves as they stood.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_board_domain::{
    Ask, Attempt, Card, Comment, Decision, Settled, Settling, Standing, WaitingAsk, listed, waiting,
};
use serde_json::json;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    ActorId, Addressee, AskAnswered, AskId, AskKind, AskPut, AskWithdrawn, CardAccepted,
    CardDeclined, CardMoved, CheckSet, CheckState, CheckWaived, Grounds, Role, SIGNOFF, Seq,
    Subject, Via, Why,
};
use wire::log::{Entry, Event};
use wire::{Open, Sample, Time};

use super::{card, fold, later, revision};
use crate::fixtures::{ada, at, bug, engineer, entry, id, now, person, reporter, turn};

/// The numbers of the asks of an acceptance, of those that stand on a card.
const ACCEPTANCES: [u128; 2] = [71, 72];

/// The numbers of the asks of a sign-off, of those that stand on a card.
const SIGNOFFS: [u128; 2] = [73, 74];

/// The numbers of a question, of a trial and of an ask of a kind that a newer program wrote, of those that stand on a card.
const OTHERS: [u128; 3] = [75, 76, 77];

/// A decision that carries a yes, to no brief.
const ACCEPTED: Decision = Decision::Accepted {
    brief_revision: None,
};

/// Returns a build's turn, which puts each ask here.
fn build() -> Caller {
    turn(Kind::Build, Attempt::Live)
}

/// Returns the reporter, at the page.
fn theirs() -> Caller {
    person(reporter(), PersonRole::Reporter)
}

/// Returns the ask `n` of `kind` for `to`, as it is put.
fn put(n: u128, kind: Open<AskKind>, to: Addressee) -> AskPut {
    AskPut {
        ask: id(n),
        kind,
        to: Open::Known(to),
        ..AskPut::sample()
    }
}

/// Returns how an ask stands that an act of `by` settled at `at`: answered, with no option and no words.
fn by_act(by: ActorId, at: Time) -> Settled {
    let how = Settling::Answered {
        option: None,
        words: None,
    };
    Settled { by, at, how }
}

/// Returns the asks that stand on a card, two of an acceptance, two of a sign-off and one of each other kind, for the reporter, for the engineer, whom the card lacks, and for everyone: those that `settled` names as an act of `by` settles them at [`later`], and the others open.
fn asks(settled: &[u128], by: ActorId) -> BTreeMap<AskId, Ask> {
    let [yes, another_yes] = ACCEPTANCES;
    let [work, another_work] = SIGNOFFS;
    let [question, trial, unknown] = OTHERS;
    let estimate = Open::Unknown(json!("estimate"));
    [
        (yes, AskKind::Acceptance.into(), Addressee::Reporter),
        (another_yes, AskKind::Acceptance.into(), Addressee::Engineer),
        (work, AskKind::Signoff.into(), Addressee::Engineer),
        (another_work, AskKind::Signoff.into(), Addressee::Everyone),
        (question, AskKind::Question.into(), Addressee::Reporter),
        (trial, AskKind::Trial.into(), Addressee::Everyone),
        (unknown, estimate, Addressee::Reporter),
    ]
    .map(|(n, kind, to)| {
        let ask = Ask {
            put: put(n, kind, to),
            asker: id(50),
            shown: None,
            settled: settled.contains(&n).then(|| by_act(by, later())),
        };
        (id(n), ask)
    })
    .into()
}

/// Returns the reporter's card in `role`, with `decision`, each ask of [`asks`] open on it, and two comments: 32, the reporter's, and 33, ada's.
fn asked(role: Role, decision: Decision) -> Card {
    let said = |author| Comment {
        author,
        via: Open::Known(Via::Page),
        at: now(),
        reply_to: None,
        to: Open::Known(Addressee::Everyone),
        private: false,
        held_for: None,
        body: "As you say.".to_owned(),
        revision: revision(1),
        standing: Standing::Stands,
    };
    Card {
        role: Open::Known(role),
        decision,
        comments: BTreeMap::from([(id(32), said(reporter())), (id(33), said(ada()))]),
        asks: asks(&[], reporter()),
        ..card()
    }
}

/// Returns `card.accepted`, of a card with no brief.
fn accepted() -> Event {
    Event::CardAccepted(CardAccepted {
        brief_revision: None,
        cites: None,
    })
}

/// Returns `card.declined`, of a card with no brief.
fn declined() -> Event {
    Event::CardDeclined(CardDeclined {
        brief_revision: None,
        cites: None,
        reason: "Nobody reads the export.".to_owned(),
    })
}

/// Returns `check.set` that puts the check `name` of `subject` in `state`.
fn set(name: &str, subject: Open<Subject>, state: Open<CheckState>) -> Event {
    Event::CheckSet(CheckSet {
        check: name.parse().unwrap(),
        subject,
        state,
        ..CheckSet::sample()
    })
}

/// Returns `check.set` that puts the card's check `signoff` in `state`.
fn signoff(state: Open<CheckState>) -> Event {
    set(SIGNOFF, Subject::Card.into(), state)
}

/// What a line does to a card: the card, who writes the line, and the line.
type Act = (Card, Caller, Event);

/// Returns the act of `by` that moves a card, which stands in `from` with `decision`, into `to` on `grounds`.
fn moves(from: Role, decision: Decision, by: Caller, (to, grounds): (Role, Grounds)) -> Act {
    let moved = CardMoved {
        from: from.into(),
        to: to.into(),
        grounds,
    };
    (asked(from, decision), by, Event::CardMoved(moved))
}

/// Returns each yes and each no to a card: ada's `accept` and `decline`; the move into waiting to start, hers, hers of a card that is accepted already, and a turn's that cites her; and the move into dropped, hers and a turn's that cites her.
fn decisions() -> Vec<Act> {
    let intake = || asked(Role::Intake, Decision::Awaited);
    let from_intake = |by, into| moves(Role::Intake, Decision::Awaited, by, into);
    let hers = || Grounds::Cited(id(33));
    let start = Role::WaitingToStart;
    vec![
        (intake(), engineer(), accepted()),
        (intake(), engineer(), declined()),
        from_intake(engineer(), (start, Grounds::Own)),
        moves(
            Role::WaitingForYes,
            ACCEPTED,
            engineer(),
            (start, Grounds::Own),
        ),
        from_intake(build(), (start, hers())),
        from_intake(engineer(), (Role::Dropped, Grounds::Own)),
        from_intake(build(), (Role::Dropped, hers())),
    ]
}

/// Returns each state of the check `signoff` that is a person's yes or no to the card's work, as ada sets it.
fn signed() -> Vec<Act> {
    [CheckState::Passed, CheckState::Rejected, CheckState::Failed]
        .map(|state| {
            let card = asked(Role::AwaitingSignoff, ACCEPTED);
            (card, engineer(), signoff(state.into()))
        })
        .into()
}

/// Returns each move that decides nothing: the reporter's into dropped, which withdraws the card, and a turn's that cites them; the platform's, of a yes and of a no; a move into a role that waits for a yes; and two out of working, which waits for none.
fn undecided() -> Vec<Act> {
    let platform = || Caller::Platform { actor: id(70) };
    let of = |from, by, to, grounds| moves(from, Decision::Awaited, by, (to, grounds));
    let follows = |why: Why| Grounds::Platform(why.into());
    let (intake, dropped, start) = (Role::Intake, Role::Dropped, Role::WaitingToStart);
    vec![
        of(intake, theirs(), dropped, Grounds::Own),
        of(intake, build(), dropped, Grounds::Cited(id(32))),
        of(intake, platform(), start, follows(Why::Accepted)),
        of(intake, platform(), dropped, follows(Why::Declined)),
        of(intake, engineer(), Role::WaitingForYes, Grounds::Own),
        of(Role::Working, engineer(), start, Grounds::Own),
        of(Role::Working, engineer(), dropped, Grounds::Own),
    ]
}

/// Returns each line about a check that gives and refuses no sign-off: `signoff` in each other state, one of a newer program's among them; `signoff` passed of a subject of a newer program's; another check passed; and `signoff` waived.
fn unsigned() -> Vec<Act> {
    let waived = Event::CheckWaived(CheckWaived {
        check: SIGNOFF.parse().unwrap(),
        ..CheckWaived::sample()
    });
    let passed = || CheckState::Passed.into();
    [
        signoff(CheckState::Pending.into()),
        signoff(CheckState::NotNeeded.into()),
        signoff(CheckState::Waived.into()),
        signoff(Open::Unknown(json!("deferred"))),
        set(SIGNOFF, Open::Unknown(json!("pull")), passed()),
        set("ci", Subject::Card.into(), passed()),
        waived,
    ]
    .map(|line| (asked(Role::AwaitingSignoff, ACCEPTED), engineer(), line))
    .into()
}

/// The kinds of line whose samples do not show that a line leaves a card's asks as they stood: those that an act is, which the lines written here show, and the two that make the card and put an ask on it.
const APART: [&str; 6] = [
    "card.created",
    "card.accepted",
    "card.declined",
    "card.moved",
    "check.set",
    "ask.put",
];

/// Returns a line of each other kind, as its samples give it, on a card at work.
fn samples() -> Vec<Act> {
    let every = Event::samples().into_iter();
    every
        .filter(|event| !APART.contains(&event.kind()))
        .map(|event| (asked(Role::Working, ACCEPTED), engineer(), event))
        .collect()
}

/// A yes or a no to a card settles each ask of an acceptance that is open on it, and the check `signoff`, passed, rejected or failed, each ask of a sign-off, whomever each was for: answered, by the line's actor, at its time, with no option and no words. No other line settles any, and neither act settles an ask of another kind.
///
/// Scenario: seven asks stand open on the reporter's card, which has no engineer: two of an acceptance, two of a sign-off, a question, a trial and one of a kind that this program does not know. One line is folded into it: each yes and no, by a person and by a turn that cites one; the check `signoff` in each state that a person's yes or no gives it; each move that decides nothing, a withdrawal and the platform's among them; each line about a check that gives and refuses no sign-off; and a sample of every other kind of line, but those that make the card and put an ask.
///
/// Expected behavior:
/// - after each yes and each no, the two asks of an acceptance are answered so, and the others stand open;
/// - after each such state of `signoff`, the two of a sign-off are, and the others stand open;
/// - after every other line, the seven stand open;
/// - the lines hold each kind that this program writes, but the two that make the card and put an ask.
#[test]
fn an_act_settles_the_asks_that_asked_for_it_and_no_other() {
    let none: &[u128] = &[];
    let groups = [
        (decisions(), &ACCEPTANCES[..]),
        (signed(), &SIGNOFFS[..]),
        (undecided(), none),
        (unsigned(), none),
        (samples(), none),
    ];
    let mut kinds = BTreeSet::from(["card.created", "ask.put"]);

    for (acts, settled) in groups {
        for (card, by, line) in acts {
            kinds.insert(line.kind());

            let folded = fold(Some(card), &by, &line).unwrap();

            assert_eq!(folded.asks, asks(settled, *by.actor()), "{by:?} {line:?}");
        }
    }

    let every: BTreeSet<&str> = Event::KINDS.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(kinds, every);
}

/// Returns the line that puts the ask `n` of `kind` to the reporter.
fn puts(n: u128, kind: AskKind) -> Event {
    Event::AskPut(put(n, kind.into(), Addressee::Reporter))
}

/// Returns the line that answers the ask `n` with `words`.
fn answers(n: u128, words: &str) -> Event {
    Event::AskAnswered(AskAnswered {
        ask: id(n),
        option: None,
        words: Some(words.to_owned()),
    })
}

/// Returns the line that withdraws the ask `n` for `reason`.
fn withdraws(n: u128, reason: &str) -> Event {
    Event::AskWithdrawn(AskWithdrawn {
        ask: id(n),
        reason: reason.to_owned(),
    })
}

/// Returns the lines of a card, numbered from 1: its creation at noon, and then `lines`, each by its caller at its time.
fn log(lines: Vec<(Caller, Time, Event)>) -> Vec<Entry> {
    let creation = (theirs(), now(), bug().1.remove(0).event);
    (1..)
        .zip([creation].into_iter().chain(lines))
        .map(|(seq, (by, at, event))| entry(seq, &by, at, &event))
        .collect()
}

/// Returns how each ask of `lines` that `asks` numbers stands once they are folded: none where it is open.
fn stood(lines: &[Entry], asks: &[u128]) -> Vec<Option<Settled>> {
    let (card, _) = listed(lines).unwrap();
    let ask = |n: &u128| card.asks[&id(*n)].settled.clone();
    asks.iter().map(ask).collect()
}

/// Returns how an ask stands that the reporter answered with `words` at `at`.
fn answered(words: &str, at: Time) -> Settled {
    let how = Settling::Answered {
        option: None,
        words: Some(words.to_owned()),
    };
    let by = reporter();
    Settled { by, at, how }
}

/// Returns how an ask stands that the turn withdrew for `reason` at `at`.
fn withdrawn(reason: &str, at: Time) -> Settled {
    let how = Settling::Withdrawn {
        reason: reason.to_owned(),
    };
    let by = id(50);
    Settled { by, at, how }
}

/// An act settles the asks that are open at its line, and no other: one that was answered or withdrawn before it tells its answer or its withdrawal, and one that is put after it stands open, though the card is accepted, or its sign-off given, by then.
///
/// Scenario: on a card, a turn puts the asks 71 and 72 of an acceptance and 73 and 74 of a sign-off; the reporter answers 71 in words, and the turn withdraws 73. An hour later ada accepts the card, and the turn puts the ask 78 of an acceptance; and ada passes `signoff`, and the turn puts the ask 79 of a sign-off.
///
/// Expected behavior:
/// - 71 is answered by the reporter at noon, in their words, and 73 withdrawn by the turn, for its reason;
/// - 72 and 74 are answered by ada, an hour later, with no option and no words;
/// - 78 and 79 are open, and are alone among the asks that wait on the card, by the lines that put them.
#[test]
fn an_act_settles_neither_an_ask_put_after_it_nor_one_settled_before_it() {
    let lines = log(vec![
        (build(), now(), puts(71, AskKind::Acceptance)),
        (build(), now(), puts(72, AskKind::Acceptance)),
        (build(), now(), puts(73, AskKind::Signoff)),
        (build(), now(), puts(74, AskKind::Signoff)),
        (theirs(), now(), answers(71, "Go on.")),
        (build(), now(), withdraws(73, "The work is not done.")),
        (engineer(), later(), accepted()),
        (build(), later(), puts(78, AskKind::Acceptance)),
        (engineer(), later(), signoff(CheckState::Passed.into())),
        (build(), later(), puts(79, AskKind::Signoff)),
    ]);

    let met = stood(&lines, &[71, 72, 73, 74, 78, 79]);
    let (card, _) = listed(&lines).unwrap();
    let open = waiting(&card, &lines);

    let acted = || Some(by_act(ada(), later()));
    let said = Some(answered("Go on.", now()));
    let taken_back = Some(withdrawn("The work is not done.", now()));
    assert_eq!(met, [said, acted(), taken_back, acted(), None, None]);
    let put_by = |line| WaitingAsk {
        line: Seq::new(line).unwrap(),
        whom: BTreeSet::from([reporter()]),
    };
    assert_eq!(open, [put_by(9), put_by(11)]);
}

/// An ask that its act settled, and that a log then holds an answer to or a withdrawal of, as a release wrote it for which the act settled nothing, tells that answer or that withdrawal.
///
/// Scenario: a turn puts the ask 71 of an acceptance and the ask 73 of a sign-off on a card; an hour later ada declines the card and rejects `signoff`; and in the evening the reporter answers 71 in words, and the turn withdraws 73. The asks are read of the lines to ada's, and of them all.
///
/// Expected behavior:
/// - of the lines to ada's, both are answered by her, with no option and no words;
/// - of them all, 71 is answered by the reporter in the evening, in their words, and 73 withdrawn by the turn, for its reason.
#[test]
fn an_answer_that_a_log_holds_after_the_act_is_what_its_ask_tells() {
    let evening = at("2026-12-19T20:00:00Z");
    let lines = log(vec![
        (build(), now(), puts(71, AskKind::Acceptance)),
        (build(), now(), puts(73, AskKind::Signoff)),
        (engineer(), later(), declined()),
        (engineer(), later(), signoff(CheckState::Rejected.into())),
        (theirs(), evening, answers(71, "I do not mind.")),
        (build(), evening, withdraws(73, "It was said already.")),
    ]);

    let met = [5, 7].map(|read| stood(&lines[..read], &[71, 73]));

    let acted = || Some(by_act(ada(), later()));
    let since = [
        answered("I do not mind.", evening),
        withdrawn("It was said already.", evening),
    ]
    .map(Some);
    assert_eq!(met, [[acted(), acted()], since]);
}
