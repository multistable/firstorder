// SPDX-License-Identifier: Apache-2.0
//! The commands of the asks on a card, `card ask`, `card withdraw-ask` and `card answer`: what each sends, what each refuses before any call, and what each declares.

use std::ffi::OsString;

use firstorder_cli::testing::{answered_json, next_lines, program, words};
use firstorder_cli::{COMMANDS, Program, takes};
use serde_json::{Value, json};
use wire::Sample;
use wire::board::Committed;

use super::itself::published;
use super::{answered, answering, first, nothing_answered, recording};

/// The id of an ask on the card.
const ASK: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// The id that the key `k1` makes an ask, as Python's `hashlib` and `uuid` made it of the name `ask k1`.
const OF_K1: &str = "33745540-70a2-8753-85d5-c3e5e4cdb810";

/// The id that the key `k2` makes an ask, as they made it of the name `ask k2`.
const OF_K2: &str = "e21a001d-cf6a-8944-9dae-377b18fef1e3";

/// Each command of the asks on a card sends, by one call, the board's command that its line says, with each argument that the line gives, and prints the line but for a card's words; and an ask's id is the one that its key makes.
///
/// Scenario: an ask with every flag, two options among them, under the key `k2` and at the revision 3; an ask with what it must give alone; an answer with an option, one with words, and one with both, at the revision 4; and a withdrawal, each of the card `ABC-1`, run against a server that answers each with what a command committed. Each of a card's words holds `Secret`. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, the board's command with the arguments of its line and no other, its key, and the revision expected, or none; an ask has the id that its key makes, and says that it is private, can be undone or holds its card up only where its line does;
/// - each prints its card, its arguments, the id that it made and its key, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn a_command_of_the_asks_on_a_card_sends_what_its_line_says() {
    let lines = [
        (
            r#"card ask ABC-1 --kind signoff --to engineer --private --need governance --question Secret1 --options [{"key":"keep","text":"Secret2"},{"key":"drop","text":"Secret3"}] --recommend keep --default drop --after-seconds 600 --reversible --blocking --expect 3 --key k2"#.to_owned(),
            json!({"command": "ask", "args": {
                "ask": OF_K2,
                "kind": "signoff",
                "to": "engineer",
                "private": true,
                "question": "Secret1",
                "options": [{"key": "keep", "text": "Secret2"}, {"key": "drop", "text": "Secret3"}],
                "recommend": "keep",
                "default": {"option": "drop", "after_seconds": 600},
                "reversible": true,
                "blocking": true,
                "need": "governance",
            }}),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "kind": "signoff", "to": "engineer", "private": true, "need": "governance", "recommend": "keep", "default": "drop", "after_seconds": "600", "reversible": true, "blocking": true, "ask": OF_K2, "expect": 3, "key": "k2"}),
        ),
        (
            "card ask --kind question --to everyone --need friction --question Secret4 ABC-1".to_owned(),
            json!({"command": "ask", "args": {"ask": OF_K1, "kind": "question", "to": "everyone", "question": "Secret4", "options": [], "need": "friction"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "kind": "question", "to": "everyone", "need": "friction", "ask": OF_K1, "key": "k1"}),
        ),
        (
            format!("card answer ABC-1 --ask {ASK} --option keep"),
            json!({"command": "answer", "args": {"ask": ASK, "option": "keep"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "ask": ASK, "option": "keep", "key": "k1"}),
        ),
        (
            format!("card answer ABC-1 --ask {ASK} --words Secret5"),
            json!({"command": "answer", "args": {"ask": ASK, "words": "Secret5"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "ask": ASK, "key": "k1"}),
        ),
        (
            format!("card answer ABC-1 --ask {ASK} --option drop --words Secret6 --expect 4"),
            json!({"command": "answer", "args": {"ask": ASK, "option": "drop", "words": "Secret6"}}),
            ("k1", json!(4)),
            json!({"card": "ABC-1", "ask": ASK, "option": "drop", "expect": 4, "key": "k1"}),
        ),
        (
            format!("card withdraw-ask ABC-1 --ask {ASK} --reason Secret7"),
            json!({"command": "withdraw-ask", "args": {"ask": ASK, "reason": "Secret7"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "ask": ASK, "key": "k1"}),
        ),
    ];

    for (line, command, (key, expect), args) in lines {
        let server = recording(vec![Ok(answering(Committed::sample()))]);

        let (exit, said) = answered(&line, &server);

        let call = json!({"card": "ABC-1", "command": command, "key": key, "expect": expect});
        assert_eq!(server.calls(), [call], "{line}");
        assert_eq!((exit, &said["args"]), (0, &args), "{line}");
        assert_eq!(first(&said), "firstorder card show ABC-1", "{line}");
        assert!(!said.to_string().contains("Secret"), "{line}: {said}");
    }
}

/// A command of the asks on a card that nothing answered is offered again as it was typed, under the key that the run made, but for a card's words, whose places placeholders hold.
///
/// Scenario: `card ask`, private and with an option, `card answer` with an option and words, and `card withdraw-ask`, each of the card `ABC-1` and with no key, run against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - each is `away`, exit 7, and its first next action is the same line with a placeholder for each of the question, the options, the words and the reason, and with `--key k1`;
/// - what each prints holds `Secret` nowhere.
#[test]
fn a_command_of_the_asks_on_a_card_is_offered_again_without_its_words() {
    let lines = [
        (
            r#"card ask ABC-1 --kind question --to reporter --private --need findable --question Secret --options [{"key":"keep","text":"Secret"}] --recommend keep"#.to_owned(),
            "firstorder card ask ABC-1 --kind question --to reporter --private --need findable --question <question> --options <options> --recommend keep --key k1".to_owned(),
        ),
        (
            format!("card answer ABC-1 --ask {ASK} --option keep --words Secret"),
            format!("firstorder card answer ABC-1 --ask {ASK} --option keep --words <words> --key k1"),
        ),
        (
            format!("card withdraw-ask ABC-1 --ask {ASK} --reason Secret"),
            format!("firstorder card withdraw-ask ABC-1 --ask {ASK} --reason <reason> --key k1"),
        ),
    ];

    for (line, again) in lines {
        let server = recording(vec![Err(Box::new(nothing_answered()))]);

        let (exit, said) = answered(&line, &server);

        let code = &said["error"]["code"];
        assert_eq!((exit, code), (7, &json!("away")), "{line}");
        assert_eq!(first(&said), again, "{line}");
        assert!(!said.to_string().contains("Secret"), "{line}: {said}");
    }
}

/// What a line of the asks on a card gives that the form does not take is a wrong line, refused before any call, by the flag alone: a wait that is no number from 1, a default without its wait or a wait without its default, and an ask named by no id.
///
/// Scenario: `card ask` whose default's wait is `1` and `4294967295`, the least and the most that there is, is read by its form; then `card ask` whose wait is `0`, `+5`, `4294967296` and `s3cret`; one with `--default` alone, and one with `--after-seconds` alone; and `card answer` and `card withdraw-ask` of the ask `s3cret`, each of the card `ABC-1`, run against a server that answers nothing.
///
/// Expected behavior:
/// - the form takes the least wait and the most;
/// - each other line is refused `usage`, exit 2, by a fix that says how the flag is written, or that the two go together, and, for an ask, where the card's view gives its id;
/// - each offers `describe` alone, and holds no `s3cret`;
/// - no call is made.
#[test]
fn a_line_of_the_asks_on_a_card_that_the_form_does_not_take_is_refused_before_any_call() {
    let server = recording(Vec::new());
    let ask = "card ask ABC-1 --kind question --to reporter --need findable --question Why";
    let wait =
        "Give `card ask` each `--after-seconds` written `a whole number from 1 to 4294967295`.";
    let mut lines: Vec<(String, String)> = ["0", "+5", "4294967296", "s3cret"]
        .map(|given| {
            let line = format!("{ask} --default keep --after-seconds {given}");
            (line, wait.to_owned())
        })
        .into();
    let apart = [
        ("--default keep", "--default", "--after-seconds"),
        ("--after-seconds 5", "--after-seconds", "--default"),
    ];
    lines.extend(apart.map(|(given, one, other)| {
        let fix =
            format!("Give `card ask` both `{one}` and `{other}`, each with its value, or neither.");
        (format!("{ask} {given}"), fix)
    }));
    let unnamed = [
        ("card answer", "--words Yes"),
        ("card withdraw-ask", "--reason Moot"),
    ];
    lines.extend(unnamed.map(|(command, more)| {
        let fix = format!(
            "Give `{command}` each `--ask` written `a UUID`, as `card show` of the card gives it under `asks`."
        );
        (format!("{command} ABC-1 --ask s3cret {more}"), fix)
    }));

    for taken in ["1", "4294967295"] {
        let line = format!("{ask} --default keep --after-seconds {taken}");
        assert!(takes(&words(&line)), "{line}");
    }
    for (line, fix) in lines {
        let (exit, said) = answered(&line, &server);

        let code = &said["error"]["code"];
        assert_eq!((exit, code), (2, &json!("usage")), "{line}");
        assert_eq!(said["fix"], fix, "{line}");
        assert_eq!(next_lines(&said), ["firstorder describe"], "{line}");
        assert!(!said.to_string().contains("s3cret"), "{line}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// What a leaf of the asks on a card cannot make into the board's command is refused before any call, with what to give in its place, and with nothing of a card's words said back.
///
/// Scenario: `card ask` whose options are a text that is no JSON, an object, and a list whose one option has an empty key, each holding `Secret`; one that recommends an empty key, and one whose default is an empty key; a private one for everyone on the card; and `card answer` with an empty option, and with neither an option nor words, each of the card `ABC-1`, run against a server that answers nothing.
///
/// Expected behavior:
/// - the options, the private ask for everyone and the answer that gives nothing are each `usage`, exit 2, and each empty key `bad_ref`, exit 6, by the sentence and the fix written here;
/// - each offers `describe` alone, and holds no `Secret`;
/// - no call is made.
#[test]
fn an_ask_or_an_answer_that_a_line_does_not_make_is_refused_before_any_call() {
    let server = recording(Vec::new());
    let ask = "card ask ABC-1 --kind question --need findable --question Secret";
    let answer = format!("card answer ABC-1 --ask {ASK}");
    let usage = (2, "usage");
    let unread = (
        usage,
        "This line gives `--options` a value that is no JSON list of the options of an ask.",
        r#"Give `card ask` `--options` a JSON list with an object for each option, its `key`, which is not empty, and its `text`, as `[{"key":"keep","text":"Keep it"}]`, in one word of the line; or leave `--options` out, so that words answer the ask."#,
    );
    let empty = |fix| ((6, "bad_ref"), "A key of an option is never empty.", fix);
    let to_one = format!("{ask} --to reporter");
    let lines: [(&str, &[&str], _); 8] = [
        (&to_one, &["--options", "Secret"], unread),
        (
            &to_one,
            &["--options", r#"{"key":"keep","text":"Secret"}"#],
            unread,
        ),
        (
            &to_one,
            &["--options", r#"[{"key":"","text":"Secret"}]"#],
            unread,
        ),
        (
            &to_one,
            &["--recommend", ""],
            empty("Give `--recommend` the key of an option of `--options`, or leave it out."),
        ),
        (
            &to_one,
            &["--default", "", "--after-seconds", "5"],
            empty(
                "Give `--default` the key of an option of `--options`, or leave out both it and `--after-seconds`.",
            ),
        ),
        (
            ask,
            &["--to", "everyone", "--private"],
            (
                usage,
                "The line gives `--private` to words that are for everyone on the card.",
                "Give `card ask` `--to` with whom alone the words are for, `reporter`, `engineer` or `duplicate_reporters`, beside `--private`; or leave `--private` out.",
            ),
        ),
        (
            &answer,
            &["--option", ""],
            empty(
                "Give `--option` the key of an option that the ask offers, or leave it out and answer with `--words`.",
            ),
        ),
        (
            &answer,
            &[],
            (
                usage,
                "The line gives neither an option nor words.",
                "Give `card answer` `--option` with the key of an option that the ask offers, `--words` with the answer in words, or both.",
            ),
        ),
    ];

    for (line, more, ((status, code), message, fix)) in lines {
        let program = Program {
            transport: &server,
            ..program()
        };
        let mut given = words(line);
        given.extend(more.iter().map(OsString::from));
        let (exit, said) = answered_json(&program, &given, std::io::empty()).unwrap();

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (status, &json!(code)), "{more:?}");
        assert_eq!(error["message"], message, "{more:?}");
        assert_eq!(said["fix"], fix, "{more:?}");
        assert_eq!(next_lines(&said), ["firstorder describe"], "{more:?}");
        assert!(!said.to_string().contains("Secret"), "{more:?}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// An option that is a list, its key and its text in their order, is no option of `--options`, though the published language's own reader would take it for one; nor is one that writes its text twice, since one of the two would be lost: the list that holds either is refused as any other value that is no list of options is.
///
/// Scenario: `card ask` of the card `ABC-1` is run with a list of one list, with a list of an option and then a list, and with a list of an option with two texts, each holding `Secret`, against a server that answers nothing.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, naming `--options`, by the sentence that says that the value is no JSON list of options;
/// - none holds `Secret`, and no call is made.
#[test]
fn an_option_that_is_a_list_or_has_two_texts_is_refused_before_any_call() {
    let server = recording(Vec::new());
    let ask = "card ask ABC-1 --kind question --to reporter --need findable --question Why";

    for options in [
        r#"[["keep","Secret"]]"#,
        r#"[{"key":"keep","text":"Secret"},["drop","Secret"]]"#,
        r#"[{"key":"keep","text":"Keep","text":"Secret"}]"#,
    ] {
        let (exit, said) = answered(&format!("{ask} --options {options}"), &server);

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{options}");
        assert_eq!(error["details"]["argument"], "--options", "{options}");
        assert_eq!(
            error["message"],
            "This line gives `--options` a value that is no JSON list of the options of an ask.",
            "{options}"
        );
        assert!(!said.to_string().contains("Secret"), "{options}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// What an ask may be, whom it may be for and what it may say is needed are, on the command line, the values that the contract of the board's commands publishes: one that the language gains, and that the command does not take, fails here.
///
/// Scenario: the contract is read for the known kinds of ask, addressees and needs; `card ask` is asked with each; and then it is run with `Secret`, which is none, for each of the three flags, against a server that answers nothing.
///
/// Expected behavior:
/// - the program takes each value of the contract;
/// - `Secret` is refused `usage`, exit 2, naming the flag, with the contract's values and no other under `valid`, and is not said back;
/// - no call is made.
#[test]
fn what_an_ask_may_say_of_itself_is_what_the_contract_publishes() {
    let named = |values: &Value| {
        let values = values.as_array().unwrap().iter();
        let mut names: Vec<String> = values
            .map(|name| name.as_str().unwrap().to_owned())
            .collect();
        names.sort();
        names
    };
    let server = recording(Vec::new());
    let sets = [
        ("--kind", "AskKind", "--to reporter --need findable"),
        ("--to", "Addressee", "--kind question --need findable"),
        ("--need", "Need", "--kind question --to reporter"),
    ];

    for (flag, name, others) in sets {
        let valid = named(&published(name)["examples"]);
        let line = format!("card ask ABC-1 --question Words {others} {flag}");

        assert_ne!(valid, Vec::<String>::new(), "{flag}");
        for value in &valid {
            assert!(takes(&words(&format!("{line} {value}"))), "{flag} {value}");
        }
        let (exit, said) = answered(&format!("{line} Secret"), &server);

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{said}");
        assert_eq!(error["details"]["argument"], flag, "{said}");
        assert_eq!(named(&error["details"]["valid"]), valid, "{said}");
        assert!(!said.to_string().contains("Secret"), "{said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// Each command of the asks on a card declares that it writes, and that it cannot be undone: an ask withdrawn stands on the card as withdrawn, and an ask that is answered or withdrawn is settled for good, so that one put again is another.
///
/// Scenario: the three commands are found among every command.
///
/// Expected behavior:
/// - each declares that it writes, that what it does cannot be undone, that it reaches nothing outside, and the level 1.
#[test]
fn a_command_of_the_asks_on_a_card_declares_that_it_writes_and_is_not_undone() {
    let three = ["card ask", "card withdraw-ask", "card answer"];
    let declared = three.map(|words| {
        let command = COMMANDS.iter().find(|command| command.words == words);
        command.map(|command| {
            json!([
                command.effect,
                command.reversible,
                command.external,
                command.level
            ])
        })
    });

    assert_eq!(
        declared,
        [(); 3].map(|()| Some(json!(["writes", false, false, 1])))
    );
}
