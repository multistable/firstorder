// SPDX-License-Identifier: Apache-2.0
//! The two calls of a turn, as what runs one of its attempts makes them; the read of its own card, as the turn makes it; and where the server that a turn calls is found, with the token of its attempt.

use firstorder_client::testing::{Answering, response};
use firstorder_client::{Client, found_for_a_turn};
use serde::Serialize;
use serde_json::json;
use wire::access::{KeyId, Signature};
use wire::board::{CardId, TurnCard};
use wire::flow::{Acknowledged, AttemptRef, EndCall, ReportAnswer, ReportCall, TurnNumber};
use wire::{AttemptText, Code, Envelope, Open, Refusal, Sample as _};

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

/// A turn reads its own card by the call by which anybody reads one, and is handed the card alone of what it is told; and no other card, nor its own by another name than its id, is asked for.
///
/// Scenario: the client, for a turn of the card of a sample of what a turn is told, reads that card by its id, of a server that answers the sample; and then, of one that has no answer, a card of another id, and the first by its key.
///
/// Expected behavior:
/// - the first is that card, read and as written, from one call that names it;
/// - each of the others is `no_turn`, says the card that was asked for, and its fix is the line that reads the turn's own; the server is not called.
#[test]
fn a_turn_reads_its_own_card_by_its_id_and_no_other() {
    let told = TurnCard::samples().remove(0);
    let (own, other) = (told.card.id.to_string(), CardId::numbered(7).to_string());
    let attempt = json!({ "card": own, "turn": 1, "attempt": 1 });
    let attempt: AttemptRef = serde_json::from_value(attempt).unwrap();
    let server = answering(&told).called_by(attempt);
    let silent = Answering::new(Vec::new()).called_by(attempt);

    let read = Client::new(&server).card(&own).unwrap();
    let key = told.card.key.to_string();
    let refused = [&other, &key].map(|card| Client::new(&silent).card(card).unwrap_err());

    assert_eq!(read.written, json!(told.card));
    assert_eq!(read.value, told.card);
    assert_eq!(server.calls(), [json!({ "read": own })]);
    for (stop, card) in refused.iter().zip([other, key]) {
        let message = format!(
            "The line reads the card `{card}`, and a turn reads its own card and no other, by that card's id."
        );
        assert_eq!(*stop.refusal, Refusal::new(Code::NoTurn, &message));
        let fix = stop.fix.as_deref().unwrap();
        assert!(
            fix.starts_with(&format!("Run `firstorder card show {own}`")),
            "{fix}"
        );
    }
    assert_eq!(silent.calls(), [json!(null); 0]);
}

/// Returns the token of the attempt 1 of the turn 2 of card 7, of the organisation `acme`, as the program writes one, under a signature that no key made.
fn token() -> String {
    let says = json!({
        "card": CardId::numbered(7),
        "turn": 2,
        "attempt": 1,
        "kind": "build",
        "ends": "2100-01-01T00:00:00Z",
    });
    let text = AttemptText {
        organisation: "acme".parse().unwrap(),
        key: KeyId::read(&"k".repeat(43)).unwrap(),
        says: says.to_string().into_bytes(),
    };
    text.signed(&Signature::new([1; 64]))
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
    let token = token();
    let found = |url: &str, token: Result<String, String>| {
        found_for_a_turn(Some(url.into()), "/run/turn/token", token)
    };
    let address = "http://127.0.0.1:7171";

    let server = found(address, Ok(token.clone()));
    let refused = [
        found("", Ok(token.clone())),
        found(address, Err("No such file or directory.".to_owned())),
        found(address, Ok("fo_laptop_acme_s3cret".to_owned())),
        found(address, Ok("fo_attempt_acme_s3cret".to_owned())),
    ];

    let called = server.as_ref().map(|server| {
        let organisation = server.organisation().as_str();
        (server.url(), server.token() == token, organisation)
    });
    assert_eq!(called, Ok((address, true, "acme")));
    let codes = refused.map(|found| {
        let stop = found.unwrap_err();
        let said = format!("{} {}", stop.refusal, stop.fix.unwrap());
        assert!(said.contains("`FIRSTORDER_TOKEN_FILE`"), "{said}");
        for held in ["s3cret", "kkk", "eyJ"] {
            assert!(!said.contains(held), "{said}");
        }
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
