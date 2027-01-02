// SPDX-License-Identifier: Apache-2.0
//! What a card command offers once the server refused it, held to the server's own fix of the refusal: the program is the lowest that may read both. In `why`, what `card why` offers of a card that waits, run against a served program.

#[cfg(test)]
mod why;

use board_api::fix;
use cli::testing::{answered, next_lines, program};
use cli::{COMMANDS, Program};
use client::testing::{Answering, response};
use flow_api::turns_fix;
use serde_json::{Value, json};
use wire::endpoints::{CARD_AT, COMMAND_AT};
use wire::flow::AttemptRef;
use wire::{Code, Envelope, Level, Open, Refusal};

use crate::calls::{CARD, served};
use crate::endpoints::past_limit;
use crate::policy::folder;
use crate::refusals::{each_class, two_steps};
use crate::serve::fresh;

/// How a fix of the server's names what `card show` prints.
const CARD_VIEW: &str = "card view";

/// How a fix that the server gives a turn sends it to its card, in lower case.
const TURNS_CARD: &str = "read the turn's card";

/// Returns whether `card move` of `card` to `working`, refused with `code` by a stand-in server, offers `card show` of that card: run by the card's turn where `turn` is its attempt, and else by a person.
fn shows(card: &str, code: Code, turn: Option<AttemptRef>) -> bool {
    let refusal = Refusal::new(code, "The server's sentence.");
    let refused = Envelope::<()>::refused("move", refusal, "The server's fix.", Vec::new());
    let body = serde_json::to_vec(&refused).unwrap();
    let server = Answering::new(vec![Ok(response(body))]);
    let server = match turn {
        Some(attempt) => server.called_by(attempt),
        None => server,
    };
    let program = Program {
        transport: &server,
        ..program()
    };
    let line = format!("card move {card} working");
    let (_, line) = answered(&program, &line, std::io::empty()).unwrap();
    let said: Value = serde_json::from_str(&line).unwrap();
    next_lines(&said).contains(&format!("firstorder card show {card}").as_str())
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
        match (named(*code), shows("ABC-1", *code, None)) {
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

/// The program offers a turn `card show` of its card exactly where the fix that the server gives a turn has it read that card, and where the line named another card than the turn's.
///
/// Scenario: for each code of the published language, the fix that the flow's API gives it where a turn sends a command is read for the words `read the turn's card`, and `card move` of a turn's card to `working` is refused with it by a stand-in server, which that turn calls.
///
/// Expected behavior:
/// - the codes whose fix has the turn read its card are those for which the program offers `card show` of it, but for `no_turn`, which is offered it, and whose fix the endpoint words where it reads the address;
/// - `no_such_move` and `no_card` are among the first.
#[test]
fn the_turns_card_is_offered_exactly_where_the_servers_fix_has_the_turn_read_it() {
    let attempt = json!({ "card": CARD, "turn": 1, "attempt": 1 });
    let attempt: AttemptRef = serde_json::from_value(attempt).unwrap();
    let read = |code: Code| {
        let fix = turns_fix(&Open::Known(code)).to_lowercase();
        fix.contains(TURNS_CARD)
    };

    let apart: Vec<(Code, bool)> = Code::ALL
        .iter()
        .map(|code| (*code, read(*code)))
        .filter(|(code, read)| *read != shows(CARD, *code, Some(attempt)))
        .collect();

    assert_eq!(apart, [(Code::NoTurn, false)]);
    assert!(read(Code::NoSuchMove) && read(Code::NoCard));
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
/// Scenario: for each code of the published language, the fix that the board's API gives it, where a command is sent and where a card is read, is read for the commands that it quotes; so is the fix that the flow's API gives it where a turn sends a command; so is the fix of each answer of a program that serves the organisation `local`, made on an empty test database with a first token, to the requests of `each_class`, `two_steps` and `past_limit`, which are refused by each step that reads a request and words a fix of its own: the path, the command's name, its key, its query, and its body, past the limit or no arguments of its command; and so is a planted fix that quotes `org create --first-token` beside `up`.
///
/// Expected behavior:
/// - no fix that a code is given, and none that a step words, quotes a command of a higher level than 0;
/// - a turn's quotes no command at all, and a person's of `not_signed_in` and `token_ended` quotes `up`;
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
        let said = turns_fix(&Open::Known(*code));
        assert_eq!(quoted(said), [[""; 0], [""; 0]], "{code:?}: {said}");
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
