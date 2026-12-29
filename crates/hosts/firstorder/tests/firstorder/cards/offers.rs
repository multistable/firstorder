// SPDX-License-Identifier: Apache-2.0
//! What a card command offers once the server refused it, held to the server's own fix of the refusal: the program is the lowest that may read both.

use board_api::fix;
use cli::testing::{answered, next_lines, program};
use cli::{COMMANDS, Program};
use client::testing::{Answering, response};
use serde_json::Value;
use wire::endpoints::{CARD_AT, COMMAND_AT};
use wire::{Code, Envelope, Level, Open, Refusal};

use crate::calls::served;
use crate::endpoints::past_limit;
use crate::policy::folder;
use crate::refusals::{each_class, two_steps};
use crate::serve::fresh;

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

/// Returns the words of each command of level 0 that `fix` quotes between backticks, and then of each of a higher level.
fn quoted(fix: &str) -> [Vec<&'static str>; 2] {
    let spans = || fix.split('`').skip(1).step_by(2);
    let named = |words: &str| {
        spans()
            .map(|span| span.strip_prefix("firstorder ").unwrap_or(span))
            .any(|span| span == words || span.starts_with(&format!("{words} ")))
    };
    let of = |zero: bool| {
        let commands = COMMANDS.iter();
        let kept = commands.filter(|command| (command.level == Level::Zero) == zero);
        kept.map(|command| command.words)
            .filter(|words| named(words))
            .collect()
    };
    [of(true), of(false)]
}

/// The card commands pass the server's fix on as it came, and most of them are of level 0, so no fix of the server's names a command of a higher level: whoever runs one machine is never sent to a command of those who run a deployment.
///
/// Scenario: for each code of the published language, the fix that the board's API gives it, where a command is sent and where a card is read, is read for the commands that it quotes; so is the fix of each answer of a program that serves the organisation `local`, made on an empty test database with a first token, to the requests of `each_class`, `two_steps` and `past_limit`, which are refused by each step that reads a request and words a fix of its own: the path, the command's name, its key, its query, and its body, past the limit or no arguments of its command; and so is a planted fix that quotes `org create --first-token` beside `up`.
///
/// Expected behavior:
/// - no fix that a code is given, and none that a step words, quotes a command of a higher level than 0;
/// - those of `not_signed_in` and `token_ended` quote `up`;
/// - each answer holds a fix, and the planted one is found to quote `org create`.
#[tokio::test]
async fn no_fix_of_the_servers_names_a_command_of_a_higher_level() {
    let test = fresh().await;
    let policy = folder("offers levels", "OPS", "grace@example.com");
    let server = served(&test, &policy, "levels", &[]);
    let token = server.token.clone();
    let mut answers = Vec::from(each_class(server.listen, &token));
    answers.extend(two_steps(server.listen, &token));
    answers.extend(past_limit(server.listen, &token));
    drop(server);
    test.remove().await.unwrap();

    for code in Code::ALL {
        for address in [COMMAND_AT, CARD_AT] {
            let said = fix(&Open::Known(*code), address.method);
            let [zero, higher] = quoted(said);

            assert_eq!(higher, [""; 0], "{code:?}: {said}");
            if [Code::NotSignedIn, Code::TokenEnded].contains(code) {
                assert_eq!(zero, ["up"], "{code:?}: {said}");
            }
        }
    }
    for (_, answer) in &answers {
        let [_, higher] = quoted(answer["fix"].as_str().expect("the answer holds a fix"));

        assert_eq!(higher, [""; 0], "{answer}");
    }
    let planted = "Use the token of `up`, or the one that `org create --first-token` writes.";
    assert_eq!(quoted(planted), [["up"], ["org create"]]);
}
