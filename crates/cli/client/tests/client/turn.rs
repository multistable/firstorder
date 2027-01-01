// SPDX-License-Identifier: Apache-2.0
//! The two calls of a turn, as what runs one of its attempts makes them; and where the server that a turn calls is found, with the token of its attempt.

use firstorder_client::testing::{Answering, response};
use firstorder_client::{Client, found_for_a_turn};
use serde::Serialize;
use serde_json::json;
use wire::board::CardId;
use wire::flow::{Acknowledged, EndCall, ReportAnswer, ReportCall, TurnNumber};
use wire::{Code, Envelope, Open, Sample as _};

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

/// A turn calls by the token of its attempt alone, from the file that the environment names, and to the address that the environment names beside it: where either is missing or is another thing it is refused before any call, and nothing of the file is said.
///
/// Scenario: a server is found for a turn, from an address and from the text of the file `/run/turn/token`: an attempt's token; then with no address; with a file that is not there; with one that holds a laptop's token; and with one whose token opens as an attempt's and says none.
///
/// Expected behavior:
/// - the first is the server at that address, called with that token, for the token's organisation;
/// - the next two are `not_signed_in`, and the last two `usage`; each names the variable, and none holds anything of what the file holds.
#[test]
fn a_turn_calls_by_its_attempts_token_from_the_file_and_by_no_other() {
    let says = "eyJjYXJkIjoiMDAwMDAwMDAtMDAwMC0wMDAwLTAwMDAtMDAwMDAwMDAwMDA3IiwidHVybiI6MiwiYXR0ZW1wdCI6MSwia2luZCI6ImJ1aWxkIiwiZW5kcyI6IjIxMDAtMDEtMDFUMDA6MDA6MDBaIn0";
    let token = format!("fo_attempt_acme_key.{says}.c2lnbmF0dXJl");
    let found = |url: &str, token: Result<String, String>| {
        found_for_a_turn(Some(url.into()), "/run/turn/token", token)
    };
    let address = "http://127.0.0.1:7171";

    let server = found(address, Ok(token.clone())).unwrap();
    let refused = [
        found("", Ok(token.clone())),
        found(address, Err("No such file or directory.".to_owned())),
        found(address, Ok("fo_laptop_acme_s3cret".to_owned())),
        found(address, Ok("fo_attempt_acme_s3cret".to_owned())),
    ];

    assert_eq!((server.url(), server.token()), (address, token.as_str()));
    assert_eq!(server.organisation().as_str(), "acme");
    let codes = refused.map(|found| {
        let stop = found.unwrap_err();
        let said = format!("{} {}", stop.refusal, stop.fix.unwrap());
        assert!(said.contains("`FIRSTORDER_TOKEN_FILE`"), "{said}");
        assert!(!said.contains("s3cret") && !said.contains(says), "{said}");
        stop.refusal.code()
    });
    let expected = [
        Code::NotSignedIn,
        Code::NotSignedIn,
        Code::Usage,
        Code::Usage,
    ];
    assert_eq!(codes, expected.map(Open::Known));
}
