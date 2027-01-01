// SPDX-License-Identifier: Apache-2.0
//! The card commands as a turn runs them: the read of its own card, which prints what a person's read does, and what each of them offers to run next, which is a line that a turn may run.

use client::testing::Answering;
use firstorder_cli::testing::{answered_json, next_lines, program, shell_words};
use firstorder_cli::{COMMANDS, Program};
use serde_json::{Value, json};
use wire::board::{Committed, TurnCard};
use wire::flow::AttemptRef;
use wire::{Code, Envelope, Refusal, Sample};

use super::{answered, answering, recording};

/// The id of an ask that stands on no sample of a card.
const ASK: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// Returns the id of the card of a sample of what a turn is told, and that sample.
fn told() -> (String, TurnCard) {
    let told = TurnCard::samples().remove(0);
    (told.card.id.to_string(), told)
}

/// Returns the server that answers `answer` to the first turn of the card `own`.
fn to_a_turn(own: &str, answer: Vec<u8>) -> Answering {
    let attempt: AttemptRef =
        serde_json::from_value(json!({ "card": own, "turn": 1, "attempt": 1 })).unwrap();
    recording(vec![Ok(answer)]).called_by(attempt)
}

/// Runs `line`, parted as a shell parts it, against `server`, and returns what it prints.
fn ran(line: &str, server: &Answering) -> Value {
    let program = Program {
        transport: server,
        ..program()
    };
    let words = shell_words(line).unwrap();
    answered_json(&program, &words, std::io::empty()).unwrap().1
}

/// `card show` of a turn's own card prints what it prints to a person who reads the same card, and a turn is told of no other card.
///
/// Scenario: `card show` of the card of a sample runs as a person, of a server that answers the card's view; and as that card's turn, of one that answers what the turn is told, without `--detail full` and with it. It then runs as that turn with another card, and `ask show` with the turn's card by its key.
///
/// Expected behavior:
/// - the two lines printed are the same, and each exits 0;
/// - `--detail full` is taken and prints the turn the same card, which the server tells it with nothing of what it may do;
/// - each of the other two is `no_turn`, calls nothing, and offers `card show` of the turn's own card by its id, which its fix says too, and then `describe`.
#[test]
fn a_turns_card_show_prints_what_a_persons_does_and_shows_no_other_card() {
    let (own, told) = told();
    let line = format!("card show {own}");
    let key = told.card.key.to_string();

    let of_a_person = answered(&line, &recording(vec![Ok(answering(&told.card))]));
    let of_a_turn = answered(&line, &to_a_turn(&own, answering(&told)));
    let in_full = answered(
        &format!("{line} --detail full"),
        &to_a_turn(&own, answering(&told)),
    );

    assert_eq!(of_a_turn, of_a_person);
    assert_eq!(
        (of_a_turn.0, &of_a_turn.1["result"]),
        (0, &json!(told.card))
    );
    assert_eq!((in_full.0, &in_full.1["result"]), (0, &json!(told.card)));
    for line in [
        format!("card show {ASK}"),
        format!("ask show {key} --ask {ASK}"),
    ] {
        let server = to_a_turn(&own, Vec::new());
        let (_, said) = answered(&line, &server);

        assert_eq!(said["error"]["code"], "no_turn", "{said}");
        let fix = said["fix"].as_str().unwrap();
        let show = format!("firstorder card show {own}");
        assert!(fix.contains(&format!("`{show}`")), "{said}");
        assert_eq!(next_lines(&said), [show.as_str(), "firstorder describe"]);
        assert_eq!(server.calls(), [json!(null); 0], "{line}");
    }
}

/// What a card command offers a turn once the server did what it asks is a line that the turn may run, on its own card: it reads and moves no card that it made, and answers no ask.
///
/// Scenario: as the turn of a sample's card, `card show` of it, `card comment` on it, `card create`, and `ask show` of an open question on it that has an option, each answered.
///
/// Expected behavior:
/// - the first offers the move and the link of the turn's card, and each other `card show` of it alone.
#[test]
fn what_a_turn_is_offered_next_is_on_its_own_card() {
    let (own, told) = told();
    let mut asked = json!(told);
    let ask = json!({
        "ask": ASK,
        "to": "reporter",
        "private": false,
        "put": {
            "ask": ASK,
            "kind": "question",
            "to": "reporter",
            "private": false,
            "question": "Keep the column?",
            "options": [{ "key": "keep", "text": "Keep it." }],
            "reversible": true,
            "blocking": false,
            "need": "product_decision",
        },
        "asker": "00000000-0000-0000-0000-000000000005",
    });
    asked["card"]["asks"].as_array_mut().unwrap().push(ask);
    let show = format!("firstorder card show {own}");
    let committed = answering(Committed::sample());
    let cases = [
        (
            format!("card show {own}"),
            answering(&told),
            vec![
                format!("firstorder card move {own} <role>"),
                format!("firstorder card link {own} --kind pull --address <address>"),
            ],
        ),
        (
            format!("card comment {own} --body Seen"),
            committed.clone(),
            vec![show.clone()],
        ),
        ("card create Mend".to_owned(), committed, vec![show.clone()]),
        (
            format!("ask show {own} --ask {ASK}"),
            answering(asked),
            vec![show],
        ),
    ];

    for (line, answer, offered) in cases {
        let said = ran(&line, &to_a_turn(&own, answer));

        assert_eq!(said["ok"], true, "{said}");
        assert_eq!(next_lines(&said), offered, "{line}");
    }
}

/// Whatever the server refuses a turn, no card command offers it a line that a turn may not run.
///
/// Scenario: the first example of each command of the list whose words open with `card`, and of `ask show`, with the turn's card in the place of `ABC-1`, runs as the turn of a sample's card, refused by each code of the published language.
///
/// Expected behavior:
/// - each line that is offered is `card show` of the turn's card, the same command again, or `describe`;
/// - some refusal of each of them but `card list`, which names no card, offers the turn's card.
#[test]
fn no_refusal_offers_a_turn_a_line_that_it_may_not_run() {
    let (own, _) = told();
    let show = format!("firstorder card show {own}");
    let commands = COMMANDS
        .iter()
        .filter(|command| command.words.starts_with("card ") || command.words == "ask show");

    for command in commands {
        let line = command.examples[0].replace("ABC-1", &own);
        let again = format!("firstorder {} ", command.words);
        let mut shown = false;
        for code in Code::ALL {
            let refusal = Refusal::new(*code, "The server's sentence.");
            let refused = Envelope::<()>::refused("card", refusal, "The fix.", Vec::new());
            let server = to_a_turn(&own, serde_json::to_vec(&refused).unwrap());
            let said = ran(&line, &server);

            for offered in next_lines(&said) {
                shown |= offered == show;
                let may = offered == show
                    || offered == "firstorder describe"
                    || format!("{offered} ").starts_with(&again);
                assert!(may, "{line}, refused {code:?}, offers {offered}");
            }
        }
        assert_eq!(shown, command.words != "card list", "{line}");
    }
}
