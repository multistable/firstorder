// SPDX-License-Identifier: Apache-2.0
//! `doctor` as a turn runs it: its credential is asked of by the one read that it opens, that of the turn's own card, and never by who the caller is, which the server tells no turn.

use client::testing::Answering;
use serde_json::{Value, json};
use wire::board::TurnCard;
use wire::{Code, Sample};

use super::asked::{Answer, HERE, answered, of_the_credential, refuses, silence, takes_for};

/// Runs `doctor --check credential` as the attempt 3 of the turn 2 of a sample's card, against a server that answers `answer`. Returns the exit status and the one line printed, once it is seen to have asked for that card and for nothing else.
fn asked_by_a_turn(answer: Answer) -> (u8, Value) {
    let own = TurnCard::samples().remove(0).card.id;
    let attempt = json!({"card": own, "turn": 2, "attempt": 3});
    let attempt = serde_json::from_value(attempt).unwrap();
    let server = Answering::new(vec![answer]).at(HERE).called_by(attempt);

    let said = answered("doctor --check credential", &server);

    assert_eq!(server.calls(), [json!({"read": own})], "{}", said.1);
    said
}

/// A turn whose card is read by its attempt's token is told as that turn of that card, and never as nobody.
///
/// Scenario: a turn runs `doctor --check credential` against a server that answers it its card.
///
/// Expected behavior:
/// - it asks for its own card by the card's id, and not who the caller is;
/// - it exits 0 with one line at `ok`, which names the turn, its card and its attempt, and says no end of the token.
#[test]
fn a_turn_is_told_as_the_turn_of_its_card() {
    let told = TurnCard::samples().remove(0);

    let (exit, said) = asked_by_a_turn(Ok(takes_for(&told)));

    assert_eq!(exit, 0, "{said}");
    let card = told.card.id;
    assert_eq!(
        of_the_credential(&said, "/result"),
        json!({
            "level": "ok",
            "about": "credential",
            "says": format!("You call as turn 2 of the card `{card}`, by the token of its attempt 3."),
        })
    );
}

/// An attempt's token that the server does not take is at fault, in the server's words and by its fix, the token of an attempt that is not live among them.
///
/// Scenario: a turn runs `doctor --check credential` against a server that refuses the read of its card `not_signed_in`; against one that refuses it `token_ended`; and against one that refuses it `not_live`.
///
/// Expected behavior:
/// - each asks for the turn's own card alone;
/// - each exits 6 `not_well`, its one line at `fail`, which holds the server's sentence, and has the server's fix.
#[test]
fn an_attempts_token_that_the_server_does_not_take_is_a_fault() {
    for code in [Code::NotSignedIn, Code::TokenEnded, Code::NotLive] {
        let (exit, said) = asked_by_a_turn(Ok(refuses(code)));

        assert_eq!((exit, &said["error"]["code"]), (6, &json!("not_well")));
        assert_eq!(
            of_the_credential(&said, "/error/details"),
            json!({
                "level": "fail",
                "about": "credential",
                "says": "The server does not take this credential: The server's sentence.",
            }),
            "{code:?}"
        );
        assert_eq!(said["fix"], json!("The server's fix."));
    }
}

/// A server that does not say whether it takes an attempt's token leaves the credential unread, and never at fault, nor as it should be.
///
/// Scenario: a turn runs `doctor --check credential` where nothing answers; against a server that refuses the read of its card `busy`; and against one that refuses it `newer_card`, since a newer program wrote what the card holds.
///
/// Expected behavior:
/// - each asks for the turn's own card alone;
/// - each leaves its one line at `not_known`, in the words of whoever refused;
/// - the first two exit 7 `away`, and the last 4 `newer_card`, as the read was refused, since the same line meets it again.
#[test]
fn a_server_that_does_not_say_leaves_an_attempts_token_unread() {
    let cases = [
        (silence(), "The server did not answer.", (7, "away")),
        (
            Ok(refuses(Code::Busy)),
            "The server's sentence.",
            (7, "away"),
        ),
        (
            Ok(refuses(Code::NewerCard)),
            "The server's sentence.",
            (4, "newer_card"),
        ),
    ];

    for (answer, why, (status, code)) in cases {
        let (exit, said) = asked_by_a_turn(answer);

        assert_eq!((exit, &said["error"]["code"]), (status, &json!(code)));
        assert_eq!(
            of_the_credential(&said, "/error/details"),
            json!({
                "level": "not_known",
                "about": "credential",
                "says": format!("Credential could not be read: {why} That is no sign that all is well."),
            })
        );
    }
}
