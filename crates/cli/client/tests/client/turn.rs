// SPDX-License-Identifier: Apache-2.0
//! The two calls of a turn, as what runs one of its attempts makes them.

use firstorder_client::Client;
use firstorder_client::testing::{Answering, response};
use serde::Serialize;
use serde_json::json;
use wire::board::CardId;
use wire::flow::{Acknowledged, EndCall, ReportAnswer, ReportCall, TurnNumber};
use wire::{Envelope, Sample as _};

/// Returns the server that answers one call with `result`.
fn answering(result: impl Serialize) -> Answering {
    let envelope = Envelope::answered("turn", result, Vec::new());
    Answering::new(vec![Ok(response(serde_json::to_vec(&envelope).unwrap()))])
}

/// Each call of a turn is carried once, to the turn that it names, with what its caller says, and its answer is read as that call's.
///
/// Scenario: the client makes a `report` of card 7's first turn, as the published language's sample says it, of a server that answers each sample of its answer: that the attempt goes on, that it goes on with a token anew, and that it is to stop. It then makes the `end` of each way in which a turn host says that a turn ended, of a server that answers that each was taken.
///
/// Expected behavior:
/// - each answer is read as it was written;
/// - the server was given each call once, with the card, the turn and what the call says.
#[test]
fn each_call_of_a_turn_is_carried_once_and_its_answer_read() {
    let card: CardId = "00000000-0000-0000-0000-000000000007".parse().unwrap();
    let report = ReportCall::samples().remove(1);

    for answer in ReportAnswer::samples() {
        let server = answering(&answer);
        let read = Client::new(&server).report(card, TurnNumber::FIRST, &report);
        assert_eq!(read.unwrap().value, answer);
        assert_eq!(
            server.calls(),
            [json!({"card": card, "turn": 1, "report": report})]
        );
    }

    for end in EndCall::samples() {
        let server = answering(Acknowledged::default());
        let taken = Client::new(&server).end(card, TurnNumber::FIRST, &end);
        assert_eq!(taken.unwrap().value, Acknowledged::default());
        assert_eq!(
            server.calls(),
            [json!({"card": card, "turn": 1, "end": end})]
        );
    }
}
