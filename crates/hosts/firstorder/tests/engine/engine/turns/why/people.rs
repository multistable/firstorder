// SPDX-License-Identifier: Apache-2.0
//! The states (of a card) that wait for people: each is asked for on a card that its lines bring there, and then the engine advances the card, and waits.

use std::num::NonZeroU32;

use board_ports::Line;
use flow_application::{Advanced, Turned};
use wire::Sample;
use wire::access::Kind;
use wire::board::{
    Addressee, AskPut, CardClosed, CardHandedBack, CardId, CardMoved, CardReopened, CardTaken,
    CheckSet, CheckState, Closing, CommentAdded, Grounds, HeldFor, PolicyNumber, Role, SIGNOFF,
    Subject, Via, Why,
};
use wire::flow::{
    AttemptRef, CardHandedOn, Ending, Occasion, PolicyRow, PullMerged, PullOpened, StateCode,
    TurnNumber, WaitsOn,
};
use wire::log::Event;

use super::{AN_ENGINEER, THE_PROGRAM, declined, known, looked_at, tagged};
use crate::engine::advance::{accepted, investigation, platform};
use crate::engine::arrivals::reference;
use crate::engine::claims::begun;
use crate::engine::effects::{link, linked};
use crate::engine::{at, line};
use StateCode::{
    Asked, AwaitsSignoff, AwaitsYes, Calling, DeclineUntold, HandedOn, HasItsYes, HeldByTag,
    Landing, NextStepOwed, NoYes, NobodyAccepts, NothingNew, Paused, PutToAPerson, Taken,
};

/// A tag that a team declares for a rule of its own, and that holds turns.
const THEIR_OWN: &str =
    "\n[tag.quarantined]\nmeans = \"Put aside by our own rule.\"\nhold = { what = \"turns\" }\n";

/// Returns the move of `card` from `from` into `to` that its agent makes, which is no news.
fn moved(card: CardId, from: Role, to: Role) -> Line {
    let moved = CardMoved {
        from: from.into(),
        to: to.into(),
        grounds: Grounds::Own,
    };
    Line {
        actor: platform(),
        via: Via::Turn,
        ..line(card, Event::CardMoved(moved))
    }
}

/// Returns the lines of a build of `card`, accepted, that did its work, and its agent's move of the card from working into `to` after, where there is one.
fn built(card: CardId, to: Option<Role>) -> Vec<Line> {
    let done = investigation(card, Ending::Completed).map(|mut line| {
        if let Event::TurnStarted(started) = &mut line.event {
            started.kind = Kind::Build.into();
        }
        line
    });
    let begins = [accepted(card), moved(card, Role::Intake, Role::Working)];
    let after = to.map(|to| moved(card, Role::Working, to));
    begins.into_iter().chain(done).chain(after).collect()
}

/// Returns the lines of a card that was looked at, accepted, and moved on by the program to wait for its start; then `back`, a person's, by which it stands short of the gate again; and then of an agent's second look at it, for `occasion`.
fn back_with_its_yes(card: CardId, back: [Event; 2], occasion: Occasion) -> Vec<Line> {
    let on = CardMoved {
        from: Role::Intake.into(),
        to: Role::WaitingToStart.into(),
        grounds: Grounds::Platform(Why::Accepted.into()),
    };
    let on = Line {
        actor: platform(),
        via: Via::Engine,
        ..line(card, Event::CardMoved(on))
    };
    let again = investigation(card, Ending::Completed).map(|mut line| {
        if let Event::TurnStarted(started) = &mut line.event {
            started.turn = TurnNumber::FIRST.next();
            started.occasion = occasion.into();
        }
        if let Event::TurnEnded(ended) = &mut line.event {
            ended.turn = TurnNumber::FIRST.next();
        }
        line
    });
    let back = back.map(|event| line(card, event));
    let then = [accepted(card), on].into_iter().chain(back).chain(again);
    looked_at(card, then)
}

/// Returns a person's move of a card from `from` into `to`, by their own right.
fn moves(from: Role, to: Role) -> Event {
    Event::CardMoved(CardMoved {
        from: from.into(),
        to: to.into(),
        grounds: Grounds::Own,
    })
}

/// Returns the line of the program's hand-on of `card`.
fn handed_on(card: CardId) -> Line {
    let reason = "The agent ran out of time.".to_owned();
    Line {
        actor: platform(),
        via: Via::Engine,
        ..line(card, Event::CardHandedOn(CardHandedOn { reason }))
    }
}

/// A state (of a card) that waits for people, the lines that bring a new card to it, whom it waits on, and what in the policy decides it.
type Scene = (
    StateCode,
    fn(CardId) -> Vec<Line>,
    WaitsOn,
    Option<&'static str>,
);

/// Each state of a card that only a person's act, or anyone's words, takes it out of.
const SCENES: [Scene; 15] = [
    (
        Taken,
        |card| {
            let taken = CardTaken::samples().swap_remove(0);
            vec![line(card, Event::CardTaken(taken))]
        },
        WaitsOn::Engineer,
        None,
    ),
    (
        Paused,
        |card| looked_at(card, [tagged(card, "paused")]),
        WaitsOn::Engineer,
        Some("paused"),
    ),
    (
        HeldByTag,
        |card| looked_at(card, [tagged(card, "night")]),
        WaitsOn::Engineer,
        Some("night"),
    ),
    (
        AwaitsYes,
        |card| looked_at(card, []),
        WaitsOn::Engineer,
        Some("feature"),
    ),
    (
        NobodyAccepts,
        |card| looked_at(card, [tagged(card, "frozen")]),
        WaitsOn::Engineer,
        Some("frozen"),
    ),
    (
        NoYes,
        |card| looked_at(card, [moved(card, Role::Intake, Role::Working)]),
        WaitsOn::Engineer,
        None,
    ),
    (
        PutToAPerson,
        |card| vec![moved(card, Role::Intake, Role::NeedsPerson)],
        WaitsOn::Engineer,
        None,
    ),
    (
        Asked,
        |card| {
            let ask = AskPut::samples().swap_remove(0);
            looked_at(card, [line(card, Event::AskPut(ask))])
        },
        WaitsOn::Reporter,
        None,
    ),
    (
        HandedOn,
        |card| {
            let late = investigation(card, Ending::OverDeadline);
            late.into_iter().chain([handed_on(card)]).collect()
        },
        WaitsOn::Anyone,
        None,
    ),
    (NothingNew, |card| built(card, None), WaitsOn::Anyone, None),
    (
        NothingNew,
        |card| {
            let begins = moved(card, Role::Intake, Role::Working);
            let puts = moved(card, Role::Working, Role::NeedsPerson);
            looked_at(card, [begins, puts])
        },
        WaitsOn::Anyone,
        None,
    ),
    (
        HasItsYes,
        |card| {
            let closed = Event::CardClosed(CardClosed {
                how: Closing::NotPlanned.into(),
                words: None,
            });
            let reopened = Event::CardReopened(CardReopened {
                reason: "It is planned after all.".to_owned(),
            });
            back_with_its_yes(card, [closed, reopened], Occasion::Reopened)
        },
        WaitsOn::Engineer,
        None,
    ),
    (
        HasItsYes,
        |card| {
            let begun = moves(Role::WaitingToStart, Role::Working);
            let back = moves(Role::Working, Role::WaitingForYes);
            back_with_its_yes(card, [begun, back], Occasion::News)
        },
        WaitsOn::Engineer,
        None,
    ),
    (
        AwaitsSignoff,
        |card| built(card, Some(Role::AwaitingSignoff)),
        WaitsOn::Engineer,
        None,
    ),
    (
        Landing,
        |card| built(card, Some(Role::Landing)),
        WaitsOn::Engineer,
        None,
    ),
];

/// A card that waits for people is told so where the engine's next step of it is to wait for a line (of the log), and is told whom it waits on by their role, and by which row of the policy where one decides it.
///
/// Scenario: a card is brought to each state of [`SCENES`] by its lines: taken; held by the tags `paused` and `night`; looked at, with no yes; barred by the tag `frozen`; moved into working with no yes; put to a person; asking its reporter; handed on; built; looked at, and put to a person by the agent that did; accepted, closed as not planned, opened again and looked at, and accepted, moved back to wait for a yes and looked at, each with the yes that the board keeps; and built and moved to await a sign-off, and to land. Grace asks why each waits, and the engine advances it.
///
/// Expected behavior:
/// - each is told by the code, the role and the policy's id that stand beside its lines, the id with the number of the policy in force, the second;
/// - each then waits, for no time.
#[tokio::test]
async fn a_card_that_waits_for_people_is_told_so_and_the_engine_waits_for_a_line() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;

    let mut seen = Vec::new();
    for (_, lines, ..) in SCENES {
        let card = program.card_of(lines).await;
        let why = program.why(card).await;
        let whom = why.waits_on.map(known);
        let advanced = program.advances(card).await;
        seen.push((known(why.code), whom, why.policy, advanced));
    }
    program.both.remove().await;

    let expected = SCENES.map(|(code, _, whom, key)| {
        let policy = key.map(|id| PolicyRow {
            key: id.to_owned(),
            number: PolicyNumber::new(NonZeroU32::new(2).unwrap()),
        });
        (code, Some(whom), policy, Advanced::Waits { until: None })
    });
    assert_eq!(seen, expected);
}

/// Returns `lines`, a card's, with `said` by its agent before the last of its turns ends, as one says it at its work.
fn said_at_work(mut lines: Vec<Line>, card: CardId, said: impl Into<Vec<Event>>) -> Vec<Line> {
    let ends = |line: &Line| line.event.kind() == "turn.ended";
    let end = lines.iter().rposition(ends).unwrap();
    let said = said.into().into_iter().map(|event| Line {
        actor: platform(),
        via: Via::Turn,
        ..line(card, event)
    });
    lines.splice(end..end, said);
    lines
}

/// A comment of an agent's that is held waits for its engineer as an open ask, and no agent waits for what becomes of it, so a card is never told to wait for that one: it is told by what is so of it beside. A question whose words are held is one that an agent waits for, and is told as any.
///
/// Scenario: a card is brought to each state of [`SCENES`] that is `awaits_yes`, `has_its_yes`, `handed_on` or `nothing_new`, and its agent comments as it works, in words that are held, with the ask of the kind `held` that waits on them, so that one of these is a card that its agent then put to a person, for its engineer to find the comment there; on one more, which waits for its yes, the agent asks its reporter a question that is held. Grace asks why each waits, and the engine advances it.
///
/// Expected behavior:
/// - each of the first is told by the code and the role that stand beside its lines in [`SCENES`], as where nothing is held;
/// - the last is told as asking, and waits on an engineer;
/// - each then waits, for no time.
#[tokio::test]
async fn a_card_is_never_told_to_wait_for_what_becomes_of_a_held_comment() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let comment = Event::CommentAdded(CommentAdded::samples().swap_remove(2));
    let held = [comment, Event::AskPut(AskPut::samples().swap_remove(2))];
    let question = AskPut {
        to: Addressee::Engineer.into(),
        private: true,
        held_for: HeldFor::samples().into_iter().next(),
        ..AskPut::samples().swap_remove(0)
    };
    let waits = Advanced::Waits { until: None };

    let (mut seen, mut expected) = (Vec::new(), Vec::new());
    for (code, lines, whom, _) in SCENES {
        if [AwaitsYes, HasItsYes, HandedOn, NothingNew].contains(&code) {
            let held = held.clone();
            let card = program.card_of(|card| said_at_work(lines(card), card, held));
            let card = card.await;
            seen.push(program.told_then_advanced(card).await);
            expected.push((code, Some(whom), waits.clone()));
        }
    }
    let asks = [Event::AskPut(question)];
    let card = program.card_of(|card| said_at_work(looked_at(card, []), card, asks));
    let card = card.await;
    seen.push(program.told_then_advanced(card).await);
    expected.push((Asked, AN_ENGINEER, waits));
    program.both.remove().await;

    assert_eq!(seen, expected);
}

/// The end that a last merge owes a card that a person holds waits for the card's sign-off, also once the person moved the card on, into awaiting sign-off, and the card is told so; once it is signed off, the engine makes the move.
///
/// Scenario: a person takes a card, links it to a pull and sets its check `signoff` pending; the pull is found open, and then merged. Grace asks why the card waits, and the engine advances it; the person moves it into awaiting sign-off, and both do so again; and then sets the sign-off passed, and both do so once more.
///
/// Expected behavior:
/// - twice the card waits for its sign-off, on an engineer, and the engine waits for a line;
/// - signed off, its next step is owed, and the engine moves it into done, for `last_merged`.
#[tokio::test]
async fn a_last_merge_ends_a_held_card_once_its_sign_off_has_passed() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let signs = |state: CheckState| {
        Event::CheckSet(CheckSet {
            check: SIGNOFF.parse().unwrap(),
            subject: Subject::Card.into(),
            stages: Vec::new(),
            state: state.into(),
            url: None,
            detail: None,
        })
    };
    let merged = PullMerged {
        link: link(1),
        ..PullMerged::samples().swap_remove(0)
    };
    let card = program.card_of(|card| {
        let taken = CardTaken::samples().swap_remove(0);
        let then = [
            signs(CheckState::Pending),
            Event::PullOpened(PullOpened { link: link(1) }),
            Event::PullMerged(merged),
        ]
        .map(|event| line(card, event));
        let first = [line(card, Event::CardTaken(taken)), linked(card, 1)];
        first.into_iter().chain(then).collect()
    });
    let card = card.await;

    let mut seen = vec![program.told_then_advanced(card).await];
    for then in [
        moves(Role::Intake, Role::AwaitingSignoff),
        signs(CheckState::Passed),
    ] {
        program.writes(then, card).await;
        seen.push(program.told_then_advanced(card).await);
    }
    program.both.remove().await;

    let waits = || (AwaitsSignoff, AN_ENGINEER, Advanced::Waits { until: None });
    let (to, why) = (Role::Done, Why::LastMerged);
    let ends = (NextStepOwed, THE_PROGRAM, Advanced::Moved { to, why });
    assert_eq!(seen, [waits(), waits(), ends]);
}

/// A declined card that a person closed while they hold it is told as theirs until they hand it back, and not as closed: its reporter is told of the no only then, and nobody opens the card again for that.
///
/// Scenario: a person takes a card that an agent looked at, declines it, and closes it. Grace asks why it waits, and the engine advances it; the person hands it back, and both do so once more.
///
/// Expected behavior:
/// - first a person has it, and it waits on an engineer; the engine retires its run, since it owes nothing until it is handed back;
/// - then its reporter is still to be told of the no, and the turn that tells it begins.
#[tokio::test]
async fn a_declined_card_is_told_as_a_persons_until_they_hand_it_back() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let card = program
        .card_of(|card| {
            let taken = CardTaken::samples().swap_remove(0);
            let closed = CardClosed {
                how: Closing::NotPlanned.into(),
                words: None,
            };
            let then = [
                line(card, Event::CardTaken(taken)),
                declined(card),
                line(card, Event::CardClosed(closed)),
            ];
            looked_at(card, then)
        })
        .await;

    let mut seen = vec![program.told_then_advanced(card).await];
    program
        .writes(Event::CardHandedBack(CardHandedBack {}), card)
        .await;
    seen.push(program.told_then_advanced(card).await);
    program.both.remove().await;

    let telling = AttemptRef {
        turn: TurnNumber::FIRST.next(),
        ..reference(1, 1)
    };
    let tells = Advanced::Turned(Turned::Began(telling));
    assert_eq!(
        seen,
        [
            (Taken, AN_ENGINEER, Advanced::Retired),
            (DeclineUntold, THE_PROGRAM, tells),
        ]
    );
}

/// A tag that a team declares of its own, under the name `quarantined` as under any other, holds a card's turns as the policy says of it, and is told as what holds the card, as any tag but `paused` is.
///
/// Scenario: a policy that declares `quarantined` with a hold of turns is kept, a card's build is owed, and a person puts that tag on the card. Grace asks why it waits, and the engine advances it; the tag is taken off, and both do so once more.
///
/// Expected behavior:
/// - first the card is held by a tag, `quarantined`, by its row of the policy, and waits on an engineer; and the engine waits for a line;
/// - then an agent is being called, and the turn begins.
#[tokio::test]
async fn a_tag_of_a_teams_own_holds_a_cards_turns_and_is_told_as_what_holds_it() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let mut files = super::read_by_grace();
    let tags = files.get_mut("tags.toml").unwrap();
    tags.push_str(THEIR_OWN);
    let number = program.both.keep(&files).await;
    let card = program.waiting().await;

    program.tagged(card, "quarantined").await;
    let row = program.why(card).await.policy;
    let mut seen = vec![program.told_then_advanced(card).await];
    program.untagged(card, "quarantined").await;
    seen.push(program.told_then_advanced(card).await);
    program.both.remove().await;

    let quarantined = PolicyRow {
        key: "quarantined".to_owned(),
        number,
    };
    assert_eq!(row, Some(quarantined));
    let begins = Advanced::Turned(Turned::Began(reference(1, 1)));
    assert_eq!(
        seen,
        [
            (HeldByTag, AN_ENGINEER, Advanced::Waits { until: None }),
            (Calling, THE_PROGRAM, begins),
        ]
    );
}

/// What is told of a card that a tag of the policy's held is so since that tag was taken off, by the policy's own word on which tags hold turns; the taking off of one that holds none changes nothing of it.
///
/// Scenario: a card is built, and Grace asks why it waits; `night`, whose hold stops turns, is put on it and taken off, and she asks again; then `frozen`, which holds no turns, is, and she asks once more.
///
/// Expected behavior:
/// - each time nothing new has come: first since the build ended, and then, both times, since `night` was taken off.
#[tokio::test]
async fn a_card_is_told_as_it_stands_since_a_tag_that_held_it_was_taken_off() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let card = program.card_of(|card| built(card, None)).await;
    let built = program.seconds;

    let mut seen = vec![program.why(card).await];
    program.tagged(card, "night").await;
    program.untagged(card, "night").await;
    let let_go = program.seconds;
    seen.push(program.why(card).await);
    program.tagged(card, "frozen").await;
    program.untagged(card, "frozen").await;
    seen.push(program.why(card).await);
    program.both.remove().await;

    let told = seen.into_iter().map(|why| (known(why.code), why.since.at));
    assert_eq!(
        told.collect::<Vec<_>>(),
        [built, let_go, let_go].map(|seconds| (NothingNew, at(seconds)))
    );
}
