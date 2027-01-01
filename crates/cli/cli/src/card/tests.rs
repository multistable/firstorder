// SPDX-License-Identifier: Apache-2.0
//! What a card command prints of its line, and its line to run again: held for each card command of the list, whose form says what is owed and no caller can read; and for one of the test's own that takes a card's words, a flag alone and a flag's value that a shell would part, since no command of the list takes all three.

use client::testing::{Answering, response};
use client::{Read, Stop};
use serde_json::{Map, Value, json};
use wire::board::{CommentId, Committed, Note};
use wire::{Code, Effect, Envelope, Level, Sample};

use super::{Made, Sending};
use crate::answers::{Answer, Program};
use crate::commands::{COMMANDS, Command};
use crate::testing::{program, shell_words};
use crate::words::{Flag, Form, Given, Place, Places, Takes, Values, reading};

/// A command to one card that no list of the program holds: `card planted`, which takes a card, `--text` with a card's words, `--private` alone, `--to` with its value, `--expect` and `--key`.
const PLANTED: Command = Command {
    words: "card planted",
    says: "Plant words on a card.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Three,
    examples: &["card planted ABC-1 --text Words"],
    given: "and one card with `--text`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--text").withheld().required(),
            Flag::alone("--private"),
            Flag::valued("--to"),
            Flag::valued("--expect"),
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&planted(program, given)),
};

/// Answers [`PLANTED`]: a note of its words, with an id made once its key is read.
fn planted(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let sending = Sending {
        entry: &PLANTED,
        given,
    };
    sending.sent(program, |key| {
        Ok(Made {
            command: wire::board::Command::Note(Note {
                text: given.value("--text").unwrap().to_owned(),
            }),
            ids: vec![("planted", Value::from(format!("made of {key}")))],
        })
    })
}

/// The line to run again holds each word that its caller typed, each one word of a shell, in the order of the command's form and then the run's key; but a card's words stand there as placeholders, and are printed nowhere, since no line that the program writes holds them.
///
/// Scenario: `card planted 'A 1' --text Secret --private --to "the reporter's" --expect 3` runs under a new key `k1`, against a server that nothing answered; its form withholds `--text`, and its leaf makes the id `made of k1`.
///
/// Expected behavior:
/// - the one call holds the words, at the revision 3;
/// - it prints the card, `--private` as true, `--to` as typed, the id, the revision and the key;
/// - it offers first the same line, `--text <text>` in its place, with what `text` takes;
/// - what it prints holds the words nowhere.
#[test]
fn the_line_to_run_again_holds_what_was_typed_and_no_words_of_a_card() {
    let away = Stop::new(Code::Away, "Nothing answered.", "Send it again.");
    let server = Answering::new(vec![Err(Box::new(away))]);
    let program = Program {
        transport: &server,
        ..program()
    };
    let given = Given {
        places: vec!["A 1"],
        named: [
            ("--text", "Secret"),
            ("--to", "the reporter's"),
            ("--expect", "3"),
        ]
        .into(),
        alone: ["--private"].into(),
        ..Given::default()
    };

    let said = serde_json::to_value(planted(&program, &given)).unwrap();

    assert_eq!(server.calls()[0]["command"]["args"]["text"], "Secret");
    assert_eq!(server.calls()[0]["expect"], 3);
    let args = json!({
        "card": "A 1",
        "private": true,
        "to": "the reporter's",
        "planted": "made of k1",
        "expect": 3,
        "key": "k1",
    });
    assert_eq!(said["args"], args);
    let again = json!({
        "command": r"firstorder card planted 'A 1' --text <text> --private --to 'the reporter'\''s' --expect 3 --key k1",
        "description": "Plant words on a card.",
        "params": {"text": {"description": "The text that was given before."}},
    });
    assert_eq!(said["next_actions"][0], again);
    assert!(!said.to_string().contains("Secret"), "{said}");
}

/// Returns the value that an example of `command` gives `flag`, the first that gives it one; none where no example does.
fn exampled(command: &Command, flag: &str) -> Option<String> {
    command.examples.iter().find_map(|line| {
        let line = shell_words(line)?;
        let mut words = line.iter().skip_while(|word| word.to_str() != Some(flag));
        words.nth(1)?.to_str().map(ToOwned::to_owned)
    })
}

/// Returns a value of `values`, as a word of a shell's line, for a word that an example of its command writes as `example`, where one does: a choice's first; of one held to how it is written, `fresh`, a UUID of its own, where it reads, else the example's, else `3`, the first of them that reads; and of any text, the example's where it is a list of JSON, which a UUID is not, else `fresh`, and never the example's, which may be what the program would say with no such word, as its key.
fn worded(values: Values, example: Option<String>, fresh: String) -> String {
    match values {
        Values::OneOf(choice) => (choice.valid)().remove(0),
        Values::Written(written) => [Some(fresh.clone()), example, Some("3".to_owned())]
            .into_iter()
            .flatten()
            .find(|word| (written.reads)(word))
            .unwrap_or(fresh),
        Values::Any | Values::Withheld => example
            .filter(|word| serde_json::from_str::<Vec<Value>>(word).is_ok())
            .map_or(fresh, |list| format!("'{list}'")),
    }
}

/// Each flag of an either, with a flag that its leaf refuses beside it, which goes with the other one alone.
const NOT_BESIDE: [(&str, &str); 2] = [("--body", "--file"), ("--pass", "--reply-to")];

/// Returns the lines that give `command` each argument that its form takes, one line for each flag of its either where it takes one, without those that [`NOT_BESIDE`] says: each value as [`worded`] gives it, of what the command's own examples write, and of UUIDs counted down from the last, which no sample of the published language holds and every id and name of it reads.
fn whole(command: &Command) -> Vec<String> {
    let mut made = u128::MAX;
    let mut value = |values: Values, example: Option<String>| {
        made -= 1;
        worded(values, example, CommentId::numbered(made).to_string())
    };
    let left_out = command.form.either.map_or_else(
        || vec![None],
        |either| {
            vec![
                Some((either.one, either.other)),
                Some((either.other, either.one)),
            ]
        },
    );
    left_out
        .into_iter()
        .map(|left_out| {
            let mut line = command.words.to_owned();
            let places = match command.form.places {
                Places::These(places) => places.to_vec(),
                Places::OneOrMore(place) | Places::Command(place, _) => vec![place; 2],
            };
            for place in places {
                line = format!("{line} {}", value(place.values, None));
            }
            for flag in command.form.flags {
                let refused = left_out.is_some_and(|(given, other)| {
                    flag.name == other || NOT_BESIDE.contains(&(given, flag.name))
                });
                if refused {
                    continue;
                }
                line = match flag.takes {
                    Takes::Nothing => format!("{line} {}", flag.name),
                    Takes::Value(values) => {
                        let value = value(values, exampled(command, flag.name));
                        format!("{line} {} {value}", flag.name)
                    }
                };
            }
            line
        })
        .collect()
}

/// Returns each argument that `given` holds, as `form` says it is printed: its name, what it may be, and its value as it was typed.
fn owed(form: &Form, given: &Given<'_>) -> Vec<(String, Values, Value)> {
    let mut owed = Vec::new();
    match form.places {
        Places::These(places) => {
            for (place, word) in places.iter().zip(&given.places) {
                owed.push((place.name.to_owned(), place.values, json!(word)));
            }
        }
        Places::OneOrMore(place) | Places::Command(place, _) => {
            owed.push((
                format!("{}s", place.name),
                place.values,
                json!(given.places),
            ));
        }
    }
    for flag in form.flags {
        let name = flag.name.trim_start_matches("--").replace('-', "_");
        match flag.takes {
            Takes::Nothing => {
                if given.alone.contains(flag.name) {
                    owed.push((name, Values::Any, json!(true)));
                }
            }
            Takes::Value(values) => {
                let Some(value) = given.value(flag.name) else {
                    continue;
                };
                let either = form
                    .either
                    .filter(|either| either.one == flag.name || either.other == flag.name);
                owed.push(either.map_or_else(
                    || (name.clone(), values, json!(value)),
                    |either| {
                        let chosen = json!({"form": name, "locator": value});
                        (either.name.to_owned(), values, chosen)
                    },
                ));
            }
        }
    }
    owed
}

/// Returns what the answer to `line`, a line of `command`, parted as a shell parts it, leaves out of the line or holds against it, a sentence for each, and how many calls it made; run under a new key `k1`, against a server that answers what a command committed. A value may be printed as the number that it is, and a value withheld is looked for as JSON writes it.
fn unprinted(command: &Command, line: &str) -> (Vec<String>, usize) {
    let line = shell_words(line).unwrap();
    let own = command.words.split(' ').count();
    let given = reading(&command.form, &line[own..])
        .unwrap_or_else(|unread| panic!("{line:?}: {unread:?}"));
    let committed = Committed::samples().remove(0);
    let body = Envelope::answered("card", committed, Vec::new());
    let server = Answering::new(vec![Ok(response(serde_json::to_vec(&body).unwrap()))]);
    let program = Program {
        transport: &server,
        ..program()
    };
    let answer = (command.run)(&program, &given, &mut std::io::empty(), &mut |_| true).unwrap();
    let said: Value = serde_json::from_str(&answer.line).unwrap();

    let mut faults = Vec::new();
    for (name, values, value) in owed(&command.form, &given) {
        let printed = &said["args"][&name];
        if values.withheld() {
            let written = value.to_string();
            let said_back = answer.line.contains(written.trim_matches('"'));
            if said_back || !printed.is_null() {
                faults.push(format!("it holds the value of `{name}`"));
            }
        } else if *printed != value && json!(printed.to_string()) != value {
            faults.push(format!("it does not print `{name}` as it was typed"));
        }
    }
    (faults, server.calls().len())
}

/// Each card command prints each argument that its line gave, under its name and as it was typed, but one that its form withholds, which no part of its answer holds; so that an agent that keeps the answer alone knows what was asked, and a new card command is held from the change that lists it.
///
/// Scenario: for each command of the list whose words open with `card`, each of its examples, and the lines that give every argument that its form takes, one for each flag of its either and without what goes with the other one alone, are run under a new key against a server that answers what a command committed; and so are the latter with `é`, which is no key, as their key, which stands last. A line whose values do not all read is refused before the server is called, and is held as the others.
///
/// Expected behavior:
/// - each answer prints under `args` each argument of its line, and an either's under the either's name with the flag that was given;
/// - no answer holds a value that its form withholds;
/// - of each command, an example at least is sent, and, counted apart, a line at least that gives every argument, so that an argument that an example leaves out is held after a call too; and no line is sent whose key is no key, so that what is printed is held before a call as well;
/// - `--key` stands last in each form that takes it, so that the line whose key is no key loses no other argument.
#[test]
fn each_card_command_prints_each_argument_that_its_line_gave() {
    let mut held = Vec::new();

    for command in COMMANDS {
        if !command.words.starts_with("card ") {
            continue;
        }
        let examples = command.examples.iter().map(|line| (*line).to_owned());
        for (which, lines) in [
            ("example", examples.collect()),
            ("line that gives every argument", whole(command)),
        ] {
            let mut sent = 0;
            for line in lines {
                let (faults, calls) = unprinted(command, &line);
                assert_eq!(faults, [""; 0], "{line}");
                sent += calls;
            }
            assert!(sent > 0, "no {which} of `{}` is sent", command.words);
        }
        let mut flags = command.form.flags.iter().map(|flag| flag.name);
        assert!(
            !flags.clone().any(|name| name == "--key") || flags.next_back() == Some("--key"),
            "`--key` is not the last flag of `{}`",
            command.words
        );
        for line in whole(command) {
            if let Some((before, _)) = line.split_once(" --key ") {
                let line = format!("{before} --key é");
                assert_eq!(unprinted(command, &line), (Vec::new(), 0), "{line}");
            }
        }
        held.push(command.words);
    }
    assert!(held.contains(&"card create") && held.contains(&"card link"));
}

/// Each word by place and each flag of a card command whose value may be any text and holds no words of a card: what names a card, a board, a kind of link, a thing outside, a type of card, a check, where to read more of one, or an option of an ask, a file to read, and a command's key. An option's key is a name that its asker makes, and its text is withheld. What is here is printed and offered again as it was typed; any other is withheld, or is held to how it is written, as an id and a revision are.
const NO_WORDS: &[&str] = &[
    "card",
    "--board",
    "--kind",
    "--address",
    "--type",
    "--check",
    "--url",
    "--recommend",
    "--default",
    "--option",
    "--file",
    "--key",
];

/// Returns each word by place, by its name, and each flag of `form` whose value may be any text, is not withheld and is not among [`NO_WORDS`].
fn told_openly(form: &Form) -> Vec<&'static str> {
    let places = match form.places {
        Places::These(places) => places.to_vec(),
        Places::OneOrMore(place) | Places::Command(place, _) => vec![place],
    };
    let places = places.iter().map(|place| (place.name, place.values));
    let flags = form.flags.iter().filter_map(|flag| match flag.takes {
        Takes::Nothing => None,
        Takes::Value(values) => Some((flag.name, values)),
    });
    places
        .chain(flags)
        .filter(|(name, values)| match values {
            Values::Any => !NO_WORDS.contains(name),
            Values::OneOf(_) | Values::Withheld | Values::Written(_) => false,
        })
        .map(|(name, _)| name)
        .collect()
}

/// A card command withholds each argument whose value may be any text, since it may be a card's words, but those that are listed as holding none: a new one is withheld or held to how it is written, or enters that list on purpose.
///
/// Scenario: the form of each command of the list whose words open with `card` is read for its words by place and its flags; and then a planted form that takes any text as its word by place, `text`, and by `--text`, and withholds `--body`.
///
/// Expected behavior:
/// - no card command of the list takes any text that is neither withheld nor listed;
/// - the planted form does by `text` and by `--text`, and by nothing else.
#[test]
fn each_card_command_withholds_any_text_that_may_be_a_cards_words() {
    const OPEN: Form = Form {
        places: Places::These(&[Place::any("text")]),
        flags: &[
            Flag::valued("--text").required(),
            Flag::valued("--body").withheld(),
            Flag::valued("--key"),
        ],
        either: None,
    };

    for command in COMMANDS {
        if command.words.starts_with("card ") {
            assert_eq!(told_openly(&command.form), [""; 0], "{}", command.words);
        }
    }
    assert_eq!(told_openly(&OPEN), ["text", "--text"]);
}

/// The test of what each card command prints refuses a command that leaves out an argument, and one that prints a value that its form withholds.
///
/// Scenario: the line `card planted ABC-1 --text Secret --private --to reviewer` is run by `card planted`; then by a command of the same form whose leaf prints its card and its key alone; and then by one whose leaf prints all that `card planted` prints and its words under `text`.
///
/// Expected behavior:
/// - the first breaks nothing;
/// - the second is refused for `private` and `to`, by their names;
/// - the third is refused for `text` alone.
#[test]
fn a_planted_card_command_that_drops_an_argument_or_prints_its_words_is_refused() {
    let line = "card planted ABC-1 --text Secret --private --to reviewer";
    let dropping = Command {
        run: |_, given, _, _| {
            let args = [("card", given.places[0]), ("key", "k1")];
            let args = args.map(|(name, value)| (name.to_owned(), json!(value)));
            Answer::of(&told(args.into_iter().collect()))
        },
        ..PLANTED
    };
    let telling = Command {
        run: |_, given, _, _| {
            let mut args = PLANTED.args(given);
            args.insert("text".to_owned(), json!(given.value("--text")));
            Answer::of(&told(args))
        },
        ..PLANTED
    };

    assert_eq!(unprinted(&PLANTED, line).0, [""; 0]);
    assert_eq!(
        unprinted(&dropping, line).0,
        [
            "it does not print `private` as it was typed",
            "it does not print `to` as it was typed"
        ]
    );
    assert_eq!(
        unprinted(&telling, line).0,
        ["it holds the value of `text`"]
    );
}

/// Returns an answer that prints `args` and nothing else of its line.
fn told(args: Map<String, Value>) -> Envelope<()> {
    Envelope::answered("firstorder card planted", (), Vec::new()).with_args(args)
}
