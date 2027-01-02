// SPDX-License-Identifier: Apache-2.0
//! The judgement (of a card): each reason (of a step) is given with its step where what it says holds, and none is one that no card reaches.

use firstorder_flow_domain::{Begin, Decided, Judgement, Reason, Situation, Step, judge};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{ConsultId, Holder, Role, Via, Why};
use wire::flow::{Ending, Occasion};

use crate::fixtures::{
    Log, at, attempt, begun, claimed, declined, ended, held, into, paused, person, sample, seq,
    session, situation, started, stopping, turn,
};

/// One case: its name, its log, its situation, and the step and the reason that it expects.
type Case = (&'static str, Log, Situation, Step, Reason);

/// A wait for a line (of the log).
const WAIT: Step = Step::Wait { until: None };

/// Returns `card`, its situation, as a person who took it holds it.
fn taken(card: Situation) -> Situation {
    Situation {
        holder: Open::Known(person()),
        ..card
    }
}

/// Returns a log in which an investigation ran its first turn in session 1.
fn investigated() -> Log {
    Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
}

/// Returns the cases where a turn runs: the first four rows.
fn turns_run() -> Vec<Case> {
    let going = Log::default().program(started(1, 1, Kind::Build));
    let claim = |s| going.clone().by(Via::Engine, s, claimed(1, 1));
    let stop = Step::Stop {
        turn: turn(1),
        attempt: attempt(1),
        cause: None,
    };
    let end = Step::End {
        turn: turn(1),
        attempt: attempt(1),
    };
    let begun = into(Role::Working, Why::Begun);
    let open = || situation(Role::Working);
    let no_one = Situation {
        holder: Open::Known(Holder::NoOne),
        ..open()
    };
    let offered = Situation {
        offered: vec![begun],
        ..situation(Role::WaitingToStart)
    };
    let moves = Step::Move {
        to: Role::Working,
        why: Why::Begun,
    };
    let stops = going.clone().program(stopping(1, 1));
    vec![
        (
            "a claimed turn, four hours after its claim",
            claim(0),
            open(),
            end,
            Reason::LimitReached,
        ),
        (
            "a going turn on a closed card, taken and held",
            going.clone(),
            taken(held(situation(Role::Done))),
            stop,
            Reason::Closed,
        ),
        (
            "a going turn on an open card, taken and held",
            going.clone(),
            taken(held(open())),
            stop,
            Reason::HeldByAPerson,
        ),
        (
            "a going turn on a card that no one holds",
            going.clone(),
            no_one,
            stop,
            Reason::HeldByNobody,
        ),
        (
            "a going turn on a held card",
            going.clone(),
            held(open()),
            stop,
            Reason::TurnsHeld,
        ),
        (
            "a claimed turn, whose card waits to start",
            claim(60),
            offered,
            moves,
            Reason::TurnClaimed,
        ),
        ("a going turn", going, open(), WAIT, Reason::TurnGoing),
        ("a stopping turn", stops, open(), WAIT, Reason::TurnStopping),
    ]
}

/// Returns the cases where a turn runs in a paused organisation: the second row, over the third.
fn turns_run_while_paused() -> Vec<Case> {
    let going = Log::default().program(started(1, 1, Kind::Build));
    let stop = |cause| Step::Stop {
        turn: turn(1),
        attempt: attempt(1),
        cause,
    };
    let offered = Situation {
        offered: vec![into(Role::Working, Why::Begun)],
        ..situation(Role::WaitingToStart)
    };
    vec![
        (
            "a claimed turn, whose card waits to start, in a paused organisation",
            going.clone().by(Via::Engine, 60, claimed(1, 1)),
            paused(offered),
            stop(Some(seq(40))),
            Reason::OrganisationPaused,
        ),
        (
            "a going turn on a held card, in a paused organisation",
            going,
            paused(held(situation(Role::Working))),
            stop(None),
            Reason::TurnsHeld,
        ),
    ]
}

/// Returns the case where no turn runs and the card's consult goes unanswered: the fifth row.
fn consults_go_unanswered() -> Vec<Case> {
    let answered = investigated()
        .program(begun(2, 1, Kind::Investigate, Occasion::Consulted))
        .program(ended(2, 1, Ending::Lost));
    let consult = ConsultId::numbered(70);
    vec![(
        "a card whose answering turn was lost",
        answered,
        Situation {
            consult: Some(consult),
            ..situation(Role::Working)
        },
        Step::Unanswered { consult },
        Reason::NoAnswer,
    )]
}

/// Returns the cases where no turn runs and the card owes a hand-on, a move or a turn, or is kept from a turn that it may owe, or is closed: the sixth row to the tenth.
fn cards_owe() -> Vec<Case> {
    let lost = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Lost));
    let accepted = Situation {
        offered: vec![into(Role::WaitingToStart, Why::Accepted)],
        ..situation(Role::WaitingForYes)
    };
    let newer = Situation {
        holder: Open::Unknown(json!("newer")),
        ..situation(Role::Intake)
    };
    let moves = Step::Move {
        to: Role::WaitingToStart,
        why: Why::Accepted,
    };
    let begins = Step::Begin(Begin {
        turn: turn(1),
        session: session(1),
        kind: Kind::Investigate,
        occasion: Occasion::First,
    });
    vec![
        (
            "a card whose turn was lost",
            lost,
            situation(Role::Working),
            Step::HandOn { turn: turn(1) },
            Reason::HandOnOwed,
        ),
        (
            "an accepted card short of the gate",
            investigated().person(0, sample("card.accepted")),
            accepted,
            moves,
            Reason::MoveOwed,
        ),
        (
            "a card in intake, taken and held",
            Log::default(),
            taken(held(situation(Role::Intake))),
            WAIT,
            Reason::HeldByAPerson,
        ),
        (
            "a card in intake, of a holder that a newer program wrote",
            Log::default(),
            newer,
            WAIT,
            Reason::HeldByNobody,
        ),
        (
            "a held card in intake",
            Log::default(),
            held(situation(Role::Intake)),
            WAIT,
            Reason::TurnsHeld,
        ),
        (
            "a held card that was declined, and whose reporter is to be told",
            investigated().person(0, sample("card.declined")),
            held(declined(Role::Dropped)),
            WAIT,
            Reason::TurnsHeld,
        ),
        (
            "a done card",
            investigated(),
            situation(Role::Done),
            Step::Retire,
            Reason::Closed,
        ),
        (
            "a card in intake that no turn worked",
            Log::default(),
            situation(Role::Intake),
            begins,
            Reason::TurnOwed,
        ),
    ]
}

/// Returns the case where the card's build waits for an answer that is held: the eleventh row.
fn answers_are_held() -> Vec<Case> {
    let answered = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Completed))
        .program(begun(2, 2, Kind::Investigate, Occasion::Consulted))
        .program(sample("handover.given"))
        .program(ended(2, 1, Ending::Completed));
    vec![(
        "a card whose build's question was answered, and the answer is held",
        answered,
        Situation {
            held_answers: vec![ConsultId::numbered(70)],
            ..situation(Role::Working)
        },
        WAIT,
        Reason::AnswerHeld,
    )]
}

/// Returns the cases where the card owes no turn: the eleventh row.
fn cards_wait() -> Vec<Case> {
    let built = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(ended(1, 1, Ending::Completed));
    let awaited = |role| Situation {
        decided: Decided::Awaited,
        ..situation(role)
    };
    let reopened = Situation {
        closed: false,
        ..situation(Role::Done)
    };
    let newer = Situation {
        role: Open::Unknown(json!("newer")),
        ..situation(Role::Working)
    };
    let gathers = Step::Wait {
        until: Some(at(14_405)),
    };
    vec![
        (
            "an investigated card, five seconds after a comment",
            investigated().person(14_395, sample("comment.added")),
            situation(Role::WaitingForYes),
            gathers,
            Reason::NewsGathers,
        ),
        (
            "a gated card that waits to start with no yes",
            investigated(),
            awaited(Role::WaitingToStart),
            WAIT,
            Reason::NoYes,
        ),
        (
            "a card that needs a person, on which no turn ran",
            Log::default(),
            situation(Role::NeedsPerson),
            WAIT,
            Reason::NeedsAPerson,
        ),
        (
            "a built card that needs a person, with no yes",
            built,
            awaited(Role::NeedsPerson),
            WAIT,
            Reason::NeedsAPerson,
        ),
        (
            "a card that awaits its sign-off",
            investigated(),
            situation(Role::AwaitingSignoff),
            WAIT,
            Reason::AwaitsSignoff,
        ),
        (
            "a card in done that the board reads open",
            investigated(),
            reopened,
            WAIT,
            Reason::RoleGivesNoTurn,
        ),
        (
            "a card in a role that a newer program wrote",
            investigated(),
            newer,
            WAIT,
            Reason::RoleGivesNoTurn,
        ),
        (
            "an investigated card that waits for a yes",
            investigated(),
            situation(Role::WaitingForYes),
            WAIT,
            Reason::NothingNew,
        ),
    ]
}

/// How many reasons there are: one for each arm of [`number`]. A reason that is added owes this count, a number there, and a case above that reaches it, since the build stops for the number alone.
const REASONS: usize = 20;

/// Returns the number of `reason`, from 0. It names each, so that one that is added stops the build here until it has a number, and a case that reaches it.
const fn number(reason: Reason) -> usize {
    match reason {
        Reason::LimitReached => 0,
        Reason::Closed => 1,
        Reason::HeldByAPerson => 2,
        Reason::HeldByNobody => 3,
        Reason::TurnsHeld => 4,
        Reason::TurnClaimed => 5,
        Reason::TurnGoing => 6,
        Reason::TurnStopping => 7,
        Reason::HandOnOwed => 8,
        Reason::MoveOwed => 9,
        Reason::TurnOwed => 10,
        Reason::NewsGathers => 11,
        Reason::NoYes => 12,
        Reason::NeedsAPerson => 13,
        Reason::AwaitsSignoff => 14,
        Reason::RoleGivesNoTurn => 15,
        Reason::NothingNew => 16,
        Reason::NoAnswer => 17,
        Reason::OrganisationPaused => 18,
        Reason::AnswerHeld => 19,
    }
}

/// Each step comes with its reason, the first that holds where its row holds in several ways, and each reason is one that a card reaches.
///
/// Scenario: each card is judged at four in the afternoon. A build's turn runs: claimed at noon, four hours before; going, on a done card that a person took and a tag holds, on an open one so taken and held, on one that no one holds and on one that a tag holds; in a paused organisation, claimed a minute after noon on a card that waits to start and is offered `begun`, and going on one that a tag holds; claimed a minute after noon, on a card that waits to start and is offered `begun`; going, and stopping, on a card in working. No turn runs: the last was lost, one that a consult began, which stands, and a build's; a card short of the gate was accepted, and is offered `accepted`; a card in intake is taken and held, is of a holder that a newer program wrote, or is held; a held card was declined, and nobody told its reporter; a card is done; a card in intake was worked by no turn; an investigated card that waits for a yes heard a comment five seconds ago, or nothing; a gated card waits to start with no yes; a card needs a person, and no turn ran on it, or a build did and it has no yes; an investigation answered what a card's build asked, and the answer is held; a card awaits its sign-off; the board reads a card in done as open; and a card's role is one that a newer program wrote.
///
/// Expected behavior:
/// - each case is judged to take its step, for its reason;
/// - of the going turn's stops, the closed card's says that it is closed, though it is taken and held too, and the taken card's that a person holds it, though it is held too, as the taken card in intake says; and the held card's of a paused organisation that a tag holds it;
/// - the cases reach every reason that there is.
#[test]
fn each_step_comes_with_its_reason_and_every_reason_is_reached() {
    let mut reached = Vec::new();

    for (name, log, situation, step, reason) in turns_run()
        .into_iter()
        .chain(turns_run_while_paused())
        .chain(consults_go_unanswered())
        .chain(cards_owe())
        .chain(answers_are_held())
        .chain(cards_wait())
    {
        assert_eq!(
            judge(&log.run(), &situation, at(14_400)),
            Judgement { step, reason },
            "{name}"
        );
        reached.push(number(reason));
    }

    reached.sort_unstable();
    reached.dedup();
    assert_eq!(reached, Vec::from_iter(0..REASONS));
}
