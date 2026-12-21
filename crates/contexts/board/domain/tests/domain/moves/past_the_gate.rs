// SPDX-License-Identifier: Apache-2.0
//! An agent's move into accepted work of a card short of the gate, whatever was decided of it, and its refusals said of the card refused.

use firstorder_board_domain::{Attempt, Card, Decision, decide};
use wire::access::Kind;
use wire::board::{
    Assignment, CardAssigned, CardMoved, Command, Grounds, Move, Piece, Role, Split,
};
use wire::log::Event;
use wire::{Code, Open};

use crate::fixtures::{ada, bug, code_of, engineer, given, id, now, short_of_the_gate, turn};

/// Returns what `command` by `caller` writes on `card`, or the code and the sentence of its refusal.
fn decided(
    card: &Card,
    command: &Command,
    caller: &wire::access::Caller,
) -> Result<Vec<Event>, (Code, String)> {
    decide(Some(card), command, caller, &given(), now())
        .map(|lines| lines.into_iter().map(|line| line.event).collect())
        .map_err(|refused| (code_of(&refused), refused.to_string()))
}

/// Returns an agent's move into `role`, citing nothing.
fn to(role: Role) -> Command {
    Command::Move(Move {
        to: role,
        cites: None,
    })
}

/// An agent's move out of a role that waits for a yes into accepted work, where no row of its table opens it, is refused whatever was decided of the card, by a sentence said of the card refused: it stands short of the gate, and the mover's table opens no move of it from there. An ungated card in intake is short of the gate too, and passes it by the row for ungated cards, without a yes.
///
/// Scenario: a build's turn moves into working each of the three bugs of [`short_of_the_gate`], accepted in intake, accepted in waiting for a yes, and reopened after a withdrawal, and an untyped copy of the bug in intake. The turn then moves a question, which waits for no yes, from intake into working, and into needs a person; and ada splits the question.
///
/// Expected behavior:
/// - each of the three bugs and the untyped card is refused `before_acceptance`: "The card stands in intake, short of the gate: the mover's table opens no move of it from there into working.", and from waiting for a yes, the same sentence of waiting for a yes;
/// - the question's move into working writes `card.moved` and `card.assigned` to ada by the round robin, and its move into needs a person is refused `before_acceptance` with the sentence of intake and needs a person;
/// - the question's split is refused `before_acceptance`: "A card in intake is not split: only a card past the gate is.", so that both sentences hold of it.
#[test]
fn an_agent_moves_no_card_short_of_the_gate_into_work_whatever_was_decided() {
    let build = turn(Kind::Build, Attempt::Live);
    let typed = |card_type: Option<&str>| Card {
        card_type: card_type.map(|name| name.parse().unwrap()),
        ..bug().0
    };
    let mut cards = short_of_the_gate().to_vec();
    cards.push(typed(None));
    let question = typed(Some("question"));
    let split = Command::Split(Split {
        pieces: vec![Piece {
            card: id(101),
            title: "Read the export".to_owned(),
        }],
    });

    let refused: Vec<_> = cards
        .iter()
        .map(|card| (card.decision, decided(card, &to(Role::Working), &build)))
        .collect();
    let question_met = [
        decided(&question, &to(Role::Working), &build),
        decided(&question, &to(Role::NeedsPerson), &build),
        decided(&question, &split, &engineer()),
    ];

    let sentence = |from: &str, to: &str| {
        Err((
            Code::BeforeAcceptance,
            format!(
                "The card stands in {from}, short of the gate: the mover's table opens no move of it from there into {to}."
            ),
        ))
    };
    let yes = Decision::Accepted {
        brief_revision: None,
    };
    assert_eq!(
        refused,
        [
            (yes, sentence("intake", "working")),
            (yes, sentence("waiting for a yes", "working")),
            (Decision::Awaited, sentence("intake", "working")),
            (Decision::Awaited, sentence("intake", "working")),
        ]
    );
    assert_eq!(
        question_met,
        [
            Ok(vec![
                Event::CardMoved(CardMoved {
                    from: Open::Known(Role::Intake),
                    to: Open::Known(Role::Working),
                    grounds: Grounds::Own,
                }),
                Event::CardAssigned(CardAssigned {
                    engineer: ada(),
                    how: Open::Known(Assignment::RoundRobin),
                }),
            ]),
            sentence("intake", "needs a person"),
            Err((
                Code::BeforeAcceptance,
                "A card in intake is not split: only a card past the gate is.".to_owned()
            )),
        ]
    );
}

/// An agent's refused move into landing is said of the card refused. No row of the agent's table moves a question, which waits for no yes, or an untyped card into landing: from intake each stands short of the gate, and from working no row opens the move to it, though one opens it to a gated card.
///
/// Scenario: a build's turn moves a question and an untyped copy of the bug into landing, each from intake and from working.
///
/// Expected behavior:
/// - from intake, each is refused `before_acceptance`: "The card stands in intake, short of the gate: the mover's table opens no move of it from there into landing.";
/// - from working, each is refused `no_such_move`: "The mover's table opens no move of this card from working into landing."
#[test]
fn an_agents_refused_move_into_landing_is_said_of_the_card() {
    let build = turn(Kind::Build, Attempt::Live);
    let typed = |card_type: Option<&str>, role: Role| Card {
        card_type: card_type.map(|name| name.parse().unwrap()),
        role: Open::Known(role),
        ..bug().0
    };

    let met: Vec<_> = [Some("question"), None]
        .into_iter()
        .flat_map(|card_type| [Role::Intake, Role::Working].map(|role| typed(card_type, role)))
        .map(|card| decided(&card, &to(Role::Landing), &build))
        .collect();

    let short = Err((
        Code::BeforeAcceptance,
        "The card stands in intake, short of the gate: the mover's table opens no move of it from there into landing.".to_owned(),
    ));
    let past = Err((
        Code::NoSuchMove,
        "The mover's table opens no move of this card from working into landing.".to_owned(),
    ));
    assert_eq!(met, [short.clone(), past.clone(), short, past]);
}
