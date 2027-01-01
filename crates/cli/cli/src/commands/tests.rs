// SPDX-License-Identifier: Apache-2.0
//! What an entry of the list says twice: what its command takes, as its form reads a line and as `given` says it in a refusal's fix. Nothing else holds the two to agree, so each entry is held here, as the census holds what a command answers. And what an entry's form gives of a line: the names that its arguments are printed under, and the line to run again of a command that opens a database; and a line made of a word that holds a space, which those tests, which part a line at its spaces, cannot give.

use serde_json::{Map, Value, json};
use wire::{Code, Refusal};

use super::{COMMANDS, Command, DEV_CASES, DEV_READ, DEV_REPLAY, SERVE};
use crate::card::marks::link::CARD_LINK;
use crate::card::show::CARD_SHOW;
use crate::card::{linking, moving, show};
use crate::org::{create::ORG_CREATE, migrate::MIGRATE};
use crate::policy::refused;
use crate::takes;
use crate::testing::{next_lines, words};
use crate::words::{Form, Places, reading};

/// What `given` says of a command that takes nothing after its words.
const NOTHING: &str = "and nothing after it";

/// Returns each word of `given`, without the marks that quote it or end a clause.
fn said(given: &str) -> Vec<&str> {
    given
        .split_whitespace()
        .map(|word| word.trim_matches(|mark| matches!(mark, '`' | ',' | '.')))
        .collect()
}

/// Returns what `command`'s `given` leaves out of its form, or says against it.
fn unsaid(command: &Command) -> Vec<&'static str> {
    let words = said(command.given);
    let named = |what: &str| words.contains(&what);
    let mut faults = Vec::new();
    if (command.given == NOTHING) != command.form.takes_nothing() {
        faults.push("it says that it takes nothing, or does not say so of a form that does");
    }
    let places = match command.form.places {
        Places::These(places) => places.to_vec(),
        Places::OneOrMore(place) | Places::Command(place, _) => vec![place],
    };
    if !places
        .iter()
        .all(|place| named(place.what) || named(&format!("{}s", place.what)))
    {
        faults.push("it does not name a word by place by what it names");
    }
    let mut flags = command.form.flags.iter();
    if !flags.all(|flag| !flag.is_required() || named(flag.name)) {
        faults.push("it does not name a flag that a line must give");
    }
    let either = command.form.either;
    if either.is_some_and(|either| !(named(either.one) && named(either.other))) {
        faults.push("it does not name each flag of its either");
    }
    faults
}

/// Each command of the list says what it takes, in the sentence that a refusal gives, as its form reads it: each word by place by what it names, each flag that a line must give and each flag of its either, or that it takes nothing.
///
/// Scenario: each command of the list is read for its `given` and its form.
///
/// Expected behavior:
/// - no command's `given` leaves anything out of its form, or says against it.
#[test]
fn each_commands_sentence_names_what_its_form_takes() {
    for command in COMMANDS {
        assert_eq!(unsaid(command), [""; 0], "{}", command.words);
    }
}

/// The test refuses a command whose sentence of what it takes leaves out what its form takes, or says against it.
///
/// Scenario: commands of the list are planted, one fault each, with a `given` that names no card for `card show`; no `--callers-role` for `migrate`; no `--address` for `card link`; nothing for `dev replay`, which takes a flag; and a word by place for `dev cases`, which takes nothing.
///
/// Expected behavior:
/// - each is refused for its own fault alone.
#[test]
fn a_planted_sentence_of_what_a_command_takes_is_refused() {
    let planted = [
        (
            Command {
                given: "and one thing",
                ..CARD_SHOW
            },
            "it does not name a word by place by what it names",
        ),
        (
            Command {
                given: "and two roles",
                ..MIGRATE
            },
            "it does not name a flag that a line must give",
        ),
        (
            Command {
                given: "and one card with `--kind` and `--card`",
                ..CARD_LINK
            },
            "it does not name each flag of its either",
        ),
        (
            Command {
                given: NOTHING,
                ..DEV_REPLAY
            },
            "it says that it takes nothing, or does not say so of a form that does",
        ),
        (
            Command {
                given: "and one word",
                ..DEV_CASES
            },
            "it says that it takes nothing, or does not say so of a form that does",
        ),
    ];
    for (command, why) in planted {
        assert_eq!(unsaid(&command), [why], "{}", command.given);
    }
}

/// Returns each name that two arguments of `form` are printed under, the two flags of its either as one.
fn shared(form: &Form) -> Vec<String> {
    let mut names = match form.places {
        Places::These(places) => places.iter().map(|place| place.name.to_owned()).collect(),
        Places::OneOrMore(place) => vec![format!("{}s", place.name)],
        Places::Command(place, _) => vec![place.name.to_owned()],
    };
    names.extend(form.either.map(|either| either.name.to_owned()));
    let of_either = |name: &str| {
        form.either
            .is_some_and(|either| either.one == name || either.other == name)
    };
    let flags = form.flags.iter().filter(|flag| !of_either(flag.name));
    names.extend(flags.map(|flag| flag.name.trim_start_matches("--").replace('-', "_")));
    names.sort();
    let twice = names.windows(2).filter(|two| two[0] == two[1]);
    twice.map(|two| two[0].clone()).collect()
}

/// No two arguments of a command are printed under one name, so that neither takes the other's place.
///
/// Scenario: the form of each command of the list is read for the names of its arguments; then that of `card link` with no either, whose word by place and whose flag `--card` are each named `card`.
///
/// Expected behavior:
/// - no form of the list gives one name to two arguments;
/// - the planted form gives `card` to two.
#[test]
fn no_two_arguments_of_a_command_are_printed_under_one_name() {
    for command in COMMANDS {
        assert_eq!(shared(&command.form), [""; 0], "{}", command.words);
    }
    let planted = Form {
        either: None,
        ..CARD_LINK.form
    };
    assert_eq!(shared(&planted), ["card"]);
}

/// A command that opens a database prints and offers to run again all that its line gave, each word one of a shell, but the database's address and what names the file of a key or of a secret, each of which has a placeholder in its place and is printed nowhere.
///
/// Scenario: `serve` with each of the flags that its front takes but those of the issuers, the database's first and the part, `front`, last, and then with each that its engine takes; `org create` with a first token's file `it's`, which a shell would part, and its database in the middle; and `dev replay` with its database; each read by its form.
///
/// Expected behavior:
/// - `serve` prints its part, its address to listen on and that of its metrics, and its line to run again gives the three as they were typed, and then `--signing-key <signing_key> --checking-key <checking_key> --delivery-secret <delivery_secret> --database <database>`; of its engine, it prints the part alone, and its line gives `--order-signing-key <order_signing_key> --client-secret <client_secret> --app-client <app_client> --database <database>` after it;
/// - `org create` prints its id, its first admin's address, the first token's file and the server's address; its line to run again gives the four as they were typed, the file between quotes, and then `--database <database>`;
/// - `dev replay` prints nothing, and its line gives `--database <database>`;
/// - each line says what running it does, and that each placeholder is what was given before.
#[test]
fn the_line_to_run_again_of_a_command_that_opens_a_database_holds_all_but_what_is_withheld() {
    let address = "--database postgresql://db.example/firstorder";
    let placeholders = |names: &[&str]| {
        let held = names.iter().map(|name| {
            let description = format!("The {name} that was given before.");
            ((*name).to_owned(), json!({ "description": description }))
        });
        Value::Object(held.collect())
    };
    let lines = [
        (
            SERVE,
            format!(
                "{address} --metrics 127.0.0.1:1 --listen 127.0.0.1:0 --delivery-secret shared.txt --checking-key last.pem --signing-key key.pem --part front"
            ),
            json!({"part": "front", "listen": "127.0.0.1:0", "metrics": "127.0.0.1:1"}),
            "firstorder serve --part front --listen 127.0.0.1:0 --metrics 127.0.0.1:1 --signing-key <signing_key> --checking-key <checking_key> --delivery-secret <delivery_secret> --database <database>",
            placeholders(&["signing_key", "checking_key", "delivery_secret", "database"]),
        ),
        (
            SERVE,
            format!(
                "{address} --app-client made-up-client --client-secret shared.txt --order-signing-key key.pem --part engine"
            ),
            json!({"part": "engine"}),
            "firstorder serve --part engine --order-signing-key <order_signing_key> --client-secret <client_secret> --app-client <app_client> --database <database>",
            placeholders(&[
                "order_signing_key",
                "client_secret",
                "app_client",
                "database",
            ]),
        ),
        (
            ORG_CREATE,
            format!(
                "acme --admin ada@example.com {address} --first-token it's --server http://127.0.0.1:7171"
            ),
            json!({"id": "acme", "admin": "ada@example.com", "first_token": "it's", "server": "http://127.0.0.1:7171"}),
            r"firstorder org create acme --admin ada@example.com --first-token 'it'\''s' --server http://127.0.0.1:7171 --database <database>",
            placeholders(&["database"]),
        ),
        (
            DEV_REPLAY,
            address.to_owned(),
            json!({}),
            "firstorder dev replay --database <database>",
            placeholders(&["database"]),
        ),
    ];

    for (command, line, args, again, params) in lines {
        let line = words(&line);
        let given = reading(&command.form, &line).unwrap();

        assert_eq!(Value::Object(command.args(&given)), args);
        assert_eq!(
            json!(command.again(&given)),
            json!({"command": again, "description": command.says, "params": params})
        );
    }
}

/// A word that a shell would read as something else than itself is offered between quotes, so that the line runs as it is written.
///
/// Scenario: a card named `=ls`, which `zsh` reads as the path of the program `ls`, one named `#1`, which a shell reads as a comment, and one named `a=b#1` are offered to be shown.
///
/// Expected behavior:
/// - the first two stand between single quotes, and the third as it is.
#[test]
fn a_word_that_a_shell_reads_as_something_else_is_offered_between_quotes() {
    let shown = ["=ls", "#1", "a=b#1"].map(|card| show(card).command);

    let quoted = [
        "firstorder card show '=ls'",
        "firstorder card show '#1'",
        "firstorder card show a=b#1",
    ];
    assert_eq!(shown, quoted);
}

/// A policy's folder that the program would read as a flag is offered to be checked as a path that it takes.
///
/// Scenario: the policy in the folder `--x`, which `org create` takes as the value of `--policy`, does not hold.
///
/// Expected behavior:
/// - `policy check` of `./--x` is offered, and the program takes the line.
#[test]
fn a_folder_that_opens_as_a_flag_is_offered_as_a_path_that_is_taken() {
    let refusal = Refusal::new(Code::BadPolicy, "It does not hold.");
    let unheld = json!(refused::<()>(
        "firstorder org create",
        refusal,
        "--x",
        Map::new()
    ));

    assert_eq!(next_lines(&unheld), ["firstorder policy check ./--x"]);
    assert!(takes(&words("policy check ./--x")));
}

/// A word that holds a space is one word of a shell in each line that a command offers with words of its own choosing, and the placeholder after it stands as it is, so that the line runs as it is written.
///
/// Scenario: a card named `A 1` is offered to be shown, moved and linked; the policy in the folder `my policy`, which does not hold, is offered to be checked; and `dev read` is given the words `one` and `two three`.
///
/// Expected behavior:
/// - each line holds the word between single quotes, and every other word as it is;
/// - `<role>` and `<address>` stand last, with no quotes.
#[test]
fn a_word_that_holds_a_space_is_one_word_of_each_line_that_is_offered() {
    let [shown, moved, linked] = [show("A 1"), moving("A 1"), linking("A 1")];
    let refusal = Refusal::new(Code::BadPolicy, "It does not hold.");
    let unheld = json!(refused::<()>(
        "firstorder org create",
        refusal,
        "my policy",
        Map::new()
    ));

    assert_eq!(shown.command, "firstorder card show 'A 1'");
    assert_eq!(moved.command, "firstorder card move 'A 1' <role>");
    assert_eq!(
        linked.command,
        "firstorder card link 'A 1' --kind pull --address <address>"
    );
    assert_eq!(next_lines(&unheld), ["firstorder policy check 'my policy'"]);
    assert_eq!(
        DEV_READ.with(&["one", "two three"]),
        "firstorder dev read one 'two three'"
    );
}
