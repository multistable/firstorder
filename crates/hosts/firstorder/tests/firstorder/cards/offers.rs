// SPDX-License-Identifier: Apache-2.0
//! What a card command offers once the server refused it, held to the server's own fix of the refusal: the program is the lowest that may read both.

use board_api::fix;
use cli::Program;
use cli::testing::{answered, next_lines, program};
use client::testing::{Answering, response};
use serde_json::Value;
use wire::endpoints::COMMAND_AT;
use wire::{Code, Envelope, Open, Refusal};

/// How a fix of the server's names what `card show` prints.
const CARD_VIEW: &str = "card view";

/// Returns whether `card move ABC-1 working`, refused with `code` by a stand-in server, offers `card show` of its card.
fn shows(code: Code) -> bool {
    let refusal = Refusal::new(code, "The server's sentence.");
    let refused = Envelope::<()>::refused("move", refusal, "The server's fix.", Vec::new());
    let body = serde_json::to_vec(&refused).unwrap();
    let server = Answering::new(vec![Ok(response(body))]);
    let program = Program {
        transport: &server,
        ..program()
    };
    let (_, line) = answered(&program, "card move ABC-1 working", std::io::empty()).unwrap();
    let said: Value = serde_json::from_str(&line).unwrap();
    next_lines(&said).contains(&"firstorder card show ABC-1")
}

/// The program offers `card show` of the card exactly where the server's fix sends its caller to the card view, so that what a refusal says to do and what it offers to run never part.
///
/// Scenario: for each code of the published language, the fix that the board's API gives it where a command is sent is read for the words `card view`, and `card move ABC-1 working` is refused with it by a stand-in server.
///
/// Expected behavior:
/// - no code's fix names the card view where the program does not offer `card show ABC-1`, and none leaves it out where the program does;
/// - some fix names it, `no_such_move`'s among them.
#[test]
fn the_card_is_offered_exactly_where_the_servers_fix_names_its_view() {
    let named = |code: Code| fix(&Open::Known(code), COMMAND_AT.method).contains(CARD_VIEW);
    let mut apart = Vec::new();

    for code in Code::ALL {
        match (named(*code), shows(*code)) {
            (true, false) => apart.push(format!(
                "{code:?}: its fix names the card view, and `card show` is not offered"
            )),
            (false, true) => apart.push(format!(
                "{code:?}: `card show` is offered, and its fix does not name the card view"
            )),
            (true, true) | (false, false) => {}
        }
    }

    assert_eq!(apart, [""; 0]);
    assert!(named(Code::NoSuchMove));
}
