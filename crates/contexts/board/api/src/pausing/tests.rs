// SPDX-License-Identifier: Apache-2.0
//! What a caller is told to do about a card's stop: whoever pauses a card where the pause would stop nothing, which no request could show, since a policy whose `paused` holds no turns is one that an earlier program kept; and an agent that would end a stop that is not its own person's.

use wire::board::{Command, HandBack, Move, Pause, Reopen, Resume, Role};
use wire::endpoints::Method;
use wire::{Code, Refusal};

use super::stopped;

/// A pause under a policy whose `paused` holds no turns is told how to halt the card's work now, and when a pause works; and no other command that is refused by the same code is told so.
///
/// Scenario: a pause is refused `no_such_move`, in the sentence that the board refuses it by where the policy's `paused` holds no turns; and a move is refused by that code, in a sentence of its own.
///
/// Expected behavior:
/// - the pause is answered its refusal as it is, with a fix that says to send `take`, and that a pause works under a policy that declares `paused` with a hold of turns;
/// - the move is answered its own, with the fix that the code gives: to send what the card's role allows.
#[test]
fn a_pause_that_would_stop_nothing_is_told_how_to_halt_the_cards_work() {
    let pause = Command::Pause(Pause { reason: None });
    let to_working = Command::Move(Move {
        to: Role::Working,
        cites: None,
    });
    let nothing = "The policy in force declares no tag `paused` with a hold of turns, so a pause would stop nothing.";
    let told = |command: &Command, message: &str| {
        let refusal = Refusal::new(Code::NoSuchMove, message);
        stopped(command, Box::new(refusal)).fixed(Method::Post)
    };
    let with = |message: &str, fix: &str| {
        firstorder_http::Stop::of(Refusal::new(Code::NoSuchMove, message), fix)
    };

    assert_eq!(
        told(&pause, nothing),
        with(
            nothing,
            "Send `take` to the card to halt its work now: no turn runs on a card that a person holds, until `hand-back`. A pause works once the organisation is given a policy that declares the tag `paused` with a hold of turns, as each that this program takes does."
        )
    );
    assert_eq!(
        told(&to_working, "The card is closed."),
        with(
            "The card is closed.",
            "Send a move or a command that the card's role allows, as its card view shows under `role`, under a new key."
        )
    );
}

/// An agent that would let go on what somebody else stopped is told to leave it to a person, signed in as themselves, whatever the stop was and by whichever command it would end it.
///
/// Scenario: a resume, a hand back, a reopen and a move of a card are each refused `person_only`.
///
/// Expected behavior:
/// - each is answered with a fix that opens by leaving it to a person, and that says that they do it signed in from a browser.
#[test]
fn whoever_lets_go_on_what_somebody_else_stopped_is_told_to_leave_it_to_a_person() {
    let commands = [
        Command::Resume(Resume { reason: None }),
        Command::HandBack(HandBack {}),
        Command::Reopen(Reopen {
            reason: "It came back.".to_owned(),
        }),
        Command::Move(Move {
            to: Role::Working,
            cites: None,
        }),
    ];

    for command in commands {
        let refusal = Refusal::new(Code::PersonOnly, "The close is somebody else's.");
        let told = stopped(&command, Box::new(refusal.clone())).fixed(Method::Post);

        let resumes = matches!(command, Command::Resume(_));
        let does = if resumes {
            "resumes the card,"
        } else {
            "does it"
        };
        let fix = format!(
            "Leave it to a person, who {does} signed in from a browser, by an address of their own, where the program knows its public address: no token that this door reads is such a session, and a laptop's, the owner's own among them, is an agent's."
        );
        assert_eq!(
            told,
            firstorder_http::Stop::of(refusal, &fix),
            "{command:?}"
        );
    }
}
