// SPDX-License-Identifier: Apache-2.0
//! `serve` as the command line reads its words and its database's address, refused before anything connects. What it serves is held by the built program's tests, in `crates/hosts/firstorder/`, which may read the disk and reach a database.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use firstorder_cli::{AddressRead, COMMANDS, DATABASE_VARIABLE, Program};
use serde_json::{Value, json};
use wire::Effect;

use firstorder_cli::testing::{self, Named, program};

/// Runs the words of `line`, parted by a space, with `variable` as the value of `FIRSTORDER_DATABASE` and a reader that finds `reading` in every text, and returns the exit status and the one line printed.
fn answered(line: &str, variable: Option<OsString>, reading: AddressRead) -> (u8, String) {
    let program = Program {
        database: &Named { variable, reading },
        ..program()
    };
    let (exit, text) = testing::answered(&program, line, std::io::empty()).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    (exit, text)
}

/// An address given as an argument in which the program's reader finds a password is refused before anything connects, with the fix that names the variable, and no line holds the password.
///
/// Scenario: `serve` is given a policy's folder and an address whose user's part holds a password; then one whose parameter `password` holds one, `xxxx`, a placeholder that the scan for secrets passes over; the reader finds a password in each.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`;
/// - its message says that the address holds a password, and its fix names `FIRSTORDER_DATABASE`;
/// - the line printed holds neither the password nor the user, and its arguments are the folder and the address to listen on alone.
#[test]
fn an_address_in_an_argument_that_holds_a_password_is_refused() {
    let lines = [
        (
            "serve --policy policy --database postgresql://keeper:s3cret@db.example/firstorder",
            "s3cret",
        ),
        (
            "serve --database postgres://keeper@db.example/firstorder?password=xxxx --policy policy",
            "xxxx",
        ),
    ];

    for (line, password) in lines {
        let (exit, text) = answered(line, None, AddressRead::Password);
        let said: Value = serde_json::from_str(&text).unwrap();

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        let message = said["error"]["message"].as_str().unwrap();
        assert!(message.contains("holds a password"), "{message}");
        assert!(
            said["fix"]
                .as_str()
                .unwrap()
                .contains("`FIRSTORDER_DATABASE`")
        );
        assert_eq!(
            said["args"],
            json!({"policy": "policy", "listen": "127.0.0.1:7171"})
        );
        for secret in [password, "keeper"] {
            assert!(!text.contains(secret), "{text}");
        }
    }
}

/// An address that the program's reader does not read is refused, given as an argument or held by the variable, with the reader's sentence, the reader's fix where it gives one, and nothing of the text.
///
/// Scenario: `serve` is given a policy's folder and an address as `--database`; then none, with `FIRSTORDER_DATABASE` holding one; the reader reads neither, and says so in a sentence of its own; then each again, where the reader gives a fix of its own too.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, whose message names where the address came from and ends with the reader's sentence;
/// - the first two give `serve`'s fix for an address that does not read, naming where to give one, and the last two the reader's fix;
/// - the line printed holds nothing of the address.
#[test]
fn an_address_that_the_reader_does_not_read_is_refused() {
    let unread = |fix: Option<&str>| AddressRead::Unread {
        why: "The reader's sentence.".to_owned(),
        fix: fix.map(str::to_owned),
    };
    let address = "postgresql:keeper:s3cret@db.example/firstorder";

    let line = format!("serve --policy policy --database {address}");
    let runs = [None, Some("The reader's fix.")].map(|fix| {
        [
            (answered(&line, None, unread(fix)), "`--database` gives"),
            (
                answered("serve --policy policy", Some(address.into()), unread(fix)),
                "`FIRSTORDER_DATABASE` holds",
            ),
        ]
    });

    for (n, ((exit, text), place)) in runs.into_iter().flatten().enumerate() {
        let said: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{text}"
        );
        assert_eq!(
            said["error"]["message"],
            json!(format!(
                "The address that {place} does not read. The reader's sentence."
            ))
        );
        let fix = said["fix"].as_str().unwrap();
        if n < 2 {
            assert!(fix.contains(place.split(' ').next().unwrap()), "{fix}");
        } else {
            assert_eq!(fix, "The reader's fix.");
        }
        for secret in ["s3cret", "keeper"] {
            assert!(!text.contains(secret), "{text}");
        }
    }
}

/// A line that names no database is refused, and so is a variable that holds no text.
///
/// Scenario: `serve` is given a policy's folder and no `--database`, with `FIRSTORDER_DATABASE` not set, then set empty, then set to bytes that are no text.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, whose fix names `FIRSTORDER_DATABASE`;
/// - the first two say that no database is named, and the third that the variable is no text.
#[test]
fn a_line_that_names_no_database_is_refused() {
    let variables = [
        None,
        Some(OsString::new()),
        Some(OsString::from_vec(vec![0xff])),
    ];

    let said = variables.map(|variable| {
        let (exit, text) = answered("serve --policy policy", variable, AddressRead::Address);
        let said: Value = serde_json::from_str(&text).unwrap();
        (
            exit,
            said["error"]["code"].clone(),
            said["error"]["message"].clone(),
            said["fix"].clone(),
        )
    });

    for (exit, code, _, fix) in &said {
        assert_eq!((*exit, code), (2, &json!("usage")));
        assert!(
            fix.as_str().unwrap().contains("`FIRSTORDER_DATABASE`"),
            "{fix}"
        );
    }
    let messages = said.map(|(_, _, message, _)| message.as_str().unwrap().to_owned());
    assert!(
        messages[0].starts_with("No database is named"),
        "{}",
        messages[0]
    );
    assert_eq!(messages[0], messages[1]);
    assert!(messages[2].contains("no UTF-8 text"), "{}", messages[2]);
}

/// Each published sentence that names `--database` names the variable that the program reads the database's address from beside it, by its one constant, so that a caller who does as it says is read.
///
/// Scenario: the sentence of each command of the list that names `--database`.
///
/// Expected behavior:
/// - they are the sentences of `doctor --replay`, `migrate`, `org create`, `org list`, `serve` and `up`;
/// - each names `DATABASE_VARIABLE`'s value, between backticks.
#[test]
fn each_sentence_that_names_the_database_names_the_variable_that_the_program_reads() {
    let naming: Vec<_> = COMMANDS
        .iter()
        .filter(|command| command.says.contains("`--database`"))
        .collect();

    let words: Vec<_> = naming.iter().map(|command| command.words).collect();
    assert_eq!(
        words,
        [
            "doctor --replay",
            "migrate",
            "org create",
            "org list",
            "serve",
            "up"
        ]
    );
    for command in naming {
        assert!(
            command.says.contains(&format!("`{DATABASE_VARIABLE}`")),
            "{}",
            command.says
        );
    }
}

/// A line that gives `serve` words that it does not take is refused as a wrong command line.
///
/// Scenario: `serve` is given no `--policy`; `--policy` twice; a flag that it does not take; a flag with no value; and `--listen` with what is no address.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, naming `serve` as the command, with `describe` to run next.
#[test]
fn a_line_that_serve_does_not_take_is_refused() {
    let lines = [
        "serve --listen 127.0.0.1:0",
        "serve --policy policy --policy other",
        "serve --policy policy --role engine",
        "serve --policy",
        "serve --policy policy --listen nowhere",
    ];

    for line in lines {
        let (exit, text) = answered(
            line,
            Some("postgresql://keeper@db.example/firstorder".into()),
            AddressRead::Address,
        );
        let said: Value = serde_json::from_str(&text).unwrap();

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert_eq!(said["command"], "firstorder serve", "{line}");
        assert_eq!(
            said["next_actions"][0]["command"], "firstorder describe",
            "{line}"
        );
    }
}

/// A `--listen` that is no address is refused with the address that `serve` listens on where none is given, as an example of one and in the fix.
///
/// Scenario: `serve` is given a policy's folder and `nowhere` to listen on.
///
/// Expected behavior:
/// - it is refused, exit 2, with a message and a fix that each name `127.0.0.1:7171`;
/// - it prints the policy's folder and `nowhere`, as they were typed.
#[test]
fn an_address_to_listen_on_that_is_none_is_refused_with_the_default_one() {
    let line = "serve --policy policy --listen nowhere";

    let (exit, text) = answered(line, None, AddressRead::Address);

    let said: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(exit, 2);
    assert_eq!(
        said["error"]["message"],
        "`--listen` takes an address of a host and a port, as `127.0.0.1:7171`, and this one is none."
    );
    assert_eq!(
        said["fix"],
        "Give `--listen` an address and a port of this machine, or leave it out to listen on `127.0.0.1:7171`."
    );
    assert_eq!(
        said["args"],
        json!({"policy": "policy", "listen": "nowhere"})
    );
}

/// `serve` declares that it writes: it brings its database's tables to the program's shape and keeps the policy that it takes.
///
/// Scenario: the command whose words are `serve` is found among every command.
///
/// Expected behavior:
/// - its effect is `Writes`.
#[test]
fn serve_declares_that_it_writes() {
    let serve = COMMANDS.iter().find(|command| command.words == "serve");

    assert_eq!(serve.map(|command| command.effect), Some(Effect::Writes));
}

/// What `serve` writes cannot be undone: it brings its database's tables to the program's shape, and writes the first token to a new file, and no command of the list takes a table back to an older shape or takes the token away.
///
/// Scenario: the command whose words are `serve` is found among every command.
///
/// Expected behavior:
/// - it declares that what it does cannot be undone.
#[test]
fn what_serve_writes_cannot_be_undone() {
    let serve = COMMANDS.iter().find(|command| command.words == "serve");

    assert_eq!(serve.map(|command| command.reversible), Some(false));
}
