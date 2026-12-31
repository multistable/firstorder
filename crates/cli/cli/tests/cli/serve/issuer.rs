// SPDX-License-Identifier: Apache-2.0
//! The issuer that people sign in at from a browser, as a line of `serve` names it: by its three flags together, for the front alone, and never said back. What the three may say is the host's to read, and its tests hold it, in `crates/hosts/firstorder/tests/firstorder/serve/sign_in.rs`.

use std::ffi::OsString;

use firstorder_cli::AddressRead;
use firstorder_cli::testing::describe_action;
use serde_json::{Value, json};

use super::{FRONT, answered};

/// The three flags, in the order in which the form holds them, each with a value.
const FLAGS: [(&str, &str); 3] = [
    ("--issuer", "https://id.example"),
    ("--client", "made-up-client"),
    ("--public-address", "https://cards.example"),
];

/// Returns the line `line` with each flag of [`FLAGS`] after it that `held` says, by its place there.
fn with(line: &str, held: [bool; 3]) -> String {
    let flags = FLAGS.iter().zip(held).filter(|(_, held)| *held);
    flags.fold(line.to_owned(), |line, ((flag, value), _)| {
        format!("{line} {flag} {value}")
    })
}

/// Returns the exit status and the answer of `line`, with `variable` as the value of `FIRSTORDER_DATABASE`, and the text that was printed.
fn said(line: &str, variable: Option<OsString>) -> (u8, Value, String) {
    let (exit, text) = answered(line, variable, AddressRead::Address);
    (exit, serde_json::from_str(&text).unwrap(), text)
}

/// The three flags of an issuer are given together, or none of them is: a line that gives one or two is refused by the form, with the first flag that lacks the one that it stands together with, and that one.
///
/// Scenario: `serve` is told to run its front with each flag alone, and with each two of the three, with `FIRSTORDER_DATABASE` naming a database.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`: the answer, whole, names a flag that was given and one that was not, says to give both or neither, has no `args`, offers `describe` alone, and holds no value anywhere.
#[test]
fn a_line_that_gives_some_of_an_issuers_flags_and_not_all_is_refused() {
    for (held, one, other) in [
        ([true, false, false], "--issuer", "--client"),
        ([true, false, true], "--issuer", "--client"),
        ([true, true, false], "--client", "--public-address"),
        ([false, true, false], "--client", "--public-address"),
        ([false, true, true], "--public-address", "--issuer"),
        ([false, false, true], "--public-address", "--issuer"),
    ] {
        let line = with(FRONT, held);
        let named = Some("postgresql://keeper@db.example/firstorder".into());
        let (exit, said, _) = said(&line, named);

        let refused = json!({
            "ok": false,
            "command": "firstorder serve",
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("This line gives `serve` `{one}` and no `{other}`, and it takes the two together or neither."),
                "retryable": false,
                "details": {"flags": [one, other]},
            },
            "fix": format!("Give `serve` both `{one}` and `{other}`, each with its value, or neither."),
            "next_actions": [describe_action()],
        });
        assert_eq!((exit, said), (2, refused), "{line}");
    }
}

/// The three flags of an issuer beside `--part engine` are refused, since the engine answers nobody, and so signs nobody in.
///
/// Scenario: `serve` is given `--part engine` and then the three, with `FIRSTORDER_DATABASE` naming a database.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`: the answer, whole, names `--issuer`, which the other two stand together with, and `--part`, has no `args`, offers `describe` alone, and holds no value anywhere.
#[test]
fn an_issuer_beside_the_engine_is_refused() {
    let line = with("serve --part engine", [true; 3]);
    let named = Some("postgresql://keeper@db.example/firstorder".into());
    let (exit, said, _) = said(&line, named);

    let refused = json!({
        "ok": false,
        "command": "firstorder serve",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "This line gives `serve` `--issuer` beside `--part engine`, and it takes no `--issuer` then.",
            "retryable": false,
            "details": {"flags": ["--issuer", "--part"]},
        },
        "fix": "Give `serve` `--part engine` with no `--issuer`, or `--issuer` with no `--part engine`.",
        "next_actions": [describe_action()],
    });
    assert_eq!((exit, said), (2, refused));
}

/// What a line gives to the three flags of an issuer is never said back, since each may be a database's address with its password, given to the wrong flag.
///
/// Scenario: `serve` is told to run its front with the three flags, and names no database, so that it is refused before the server is asked to serve.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, since no database is named, and not for the three;
/// - its arguments are its part and the address to listen on, and no more;
/// - the line printed holds none of the three values.
#[test]
fn what_an_issuers_flags_give_is_never_said_back() {
    let (exit, said, text) = said(&with(FRONT, [true; 3]), None);

    assert_eq!(exit, 2, "{text}");
    let message = said["error"]["message"].as_str().unwrap();
    assert!(message.starts_with("No database is named"), "{message}");
    assert_eq!(
        said["args"],
        json!({"part": "front", "listen": "127.0.0.1:7171"})
    );
    for (_, value) in FLAGS {
        assert!(!text.contains(value), "{text}");
    }
}
