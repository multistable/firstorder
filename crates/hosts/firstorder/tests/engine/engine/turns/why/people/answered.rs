// SPDX-License-Identifier: Apache-2.0
//! Why a card waits whose build asked a question that was answered, while the answer is held for the card's engineer, and once it is not.

use board_ports::Line;
use flow_application::{Advanced, Turned};
use wire::Sample;
use wire::board::{AskPut, CardId, CommentAdded, CommentId, ConsultAsked, HandoverGiven};
use wire::flow::{AttemptRef, Ending, Occasion, SessionNumber, StateCode, TurnNumber};
use wire::log::Event;

use super::super::{AN_ENGINEER, THE_PROGRAM};
use super::{built, said_at_work};
use crate::engine::advance::investigation;
use crate::engine::arrivals::reference;
use crate::engine::claims::begun;

/// Returns the lines of `card`, whose build, turn 1, asked an investigation the sample's question, and whose answering turn, turn 2, handed over its answer, the comment 25, which the ask of that id holds.
fn answer_held(card: CardId) -> Vec<Line> {
    let asks = Event::ConsultAsked(ConsultAsked::samples().swap_remove(0));
    let build = said_at_work(built(card, None), card, [asks]);
    let second = TurnNumber::FIRST.next();
    let answering = investigation(card, Ending::Completed).map(|mut line| {
        if let Event::TurnStarted(started) = &mut line.event {
            started.turn = second;
            started.session = SessionNumber::FIRST.next();
            started.occasion = Occasion::Consulted.into();
        }
        if let Event::TurnEnded(ended) = &mut line.event {
            ended.turn = second;
        }
        line
    });
    let answer = [
        Event::CommentAdded(CommentAdded::samples().swap_remove(2)),
        Event::AskPut(AskPut {
            blocking: true,
            ..AskPut::samples().swap_remove(2)
        }),
        Event::HandoverGiven(HandoverGiven {
            comment: CommentId::numbered(25),
            ..HandoverGiven::samples().swap_remove(0)
        }),
    ];
    let lines = build.into_iter().chain(answering).collect();
    said_at_work(lines, card, answer)
}

/// A card whose build waits for an answer that is held is told so, and waits on its engineer, as the engine then waits for a line; once the answer is passed on, an agent is called, and the build begins.
///
/// Scenario: a card's build asked an investigation a question, and that one's turn handed its answer over, which is held, and ended. Grace asks why the card waits, and the engine advances it; an engineer passes the answer on, and both do so once more, a second after.
///
/// Expected behavior:
/// - first its answer is held, it waits on an engineer, and the engine waits for a line;
/// - then an agent is being called, it waits on the program, and the engine begins turn 3, though a person's comment gathers for longer.
#[tokio::test]
async fn a_card_whose_answer_is_held_waits_on_its_engineer_and_then_on_the_program() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let card = program.card_of(answer_held).await;
    let passes = CommentAdded::samples().swap_remove(3);

    let mut seen = vec![program.told_then_advanced(card).await];
    program.writes(Event::CommentAdded(passes), card).await;
    seen.push(program.told_then_advanced(card).await);
    program.both.remove().await;

    let waits = Advanced::Waits { until: None };
    let third = AttemptRef {
        turn: TurnNumber::FIRST.next().next(),
        ..reference(1, 1)
    };
    let begins = Advanced::Turned(Turned::Began(third));
    assert_eq!(
        seen,
        [
            (StateCode::AnswerHeld, AN_ENGINEER, waits),
            (StateCode::Calling, THE_PROGRAM, begins),
        ]
    );
}
