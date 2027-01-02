// SPDX-License-Identifier: Apache-2.0
//! `serve` as the command line reads its words and its database's address, refused before anything connects; the lines that the chart gives it are in `charted`, the two flags of the forge's app in `app`, the three of the issuer that people sign in at in `issuer`, and that of the issuers of pools in `pool_issuers`. What it serves is held by the built program's tests, in `crates/hosts/firstorder/`, which may reach a database.

mod app;
mod charted;
mod issuer;
mod pool_issuers;

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use firstorder_cli::{AddressRead, COMMANDS, DATABASE_VARIABLE, Program};
use serde_json::{Value, json};
use wire::Effect;

use firstorder_cli::testing::{self, Named, program};

/// A line that runs the front, and names no database.
const FRONT: &str = "serve --part front --signing-key key.pem";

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
/// Scenario: `serve` is given an address of a database whose user's part holds a password; then one whose parameter `password` holds one, `xxxx`, a placeholder that the scan for secrets passes over; the reader finds a password in each.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`;
/// - its message says that the address holds a password, and its fix names `FIRSTORDER_DATABASE`;
/// - the line printed holds neither the password nor the user, and its arguments are the part and the address to listen on alone.
#[test]
fn an_address_in_an_argument_that_holds_a_password_is_refused() {
    let lines = [
        (
            "serve --part front --signing-key key.pem --database postgresql://keeper:s3cret@db.example/firstorder",
            "s3cret",
        ),
        (
            "serve --part front --signing-key key.pem --database postgres://keeper@db.example/firstorder?password=xxxx",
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
            json!({"part": "front", "listen": "127.0.0.1:7171"})
        );
        for secret in [password, "keeper"] {
            assert!(!text.contains(secret), "{text}");
        }
    }
}

/// An address that the program's reader does not read is refused, given as an argument or held by the variable, with the reader's sentence, the reader's fix where it gives one, and nothing of the text.
///
/// Scenario: `serve` is given an address as `--database`; then none, with `FIRSTORDER_DATABASE` holding one; the reader reads neither, and says so in a sentence of its own; then each again, where the reader gives a fix of its own too.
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

    let line = format!("serve --part front --signing-key key.pem --database {address}");
    let runs = [None, Some("The reader's fix.")].map(|fix| {
        [
            (answered(&line, None, unread(fix)), "`--database` gives"),
            (
                answered(FRONT, Some(address.into()), unread(fix)),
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
/// Scenario: `serve` is given no `--database`, with `FIRSTORDER_DATABASE` not set, then set empty, then set to bytes that are no text.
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
        let (exit, text) = answered(FRONT, variable, AddressRead::Address);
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

/// The published sentence of each command that opens a database names the flag that gives its address, `--database`, and beside it the variable that the program reads the address from, by its one constant, so that a caller who does as it says is read; and no other command's sentence names either.
///
/// Scenario: each command of the list is described, and is one that opens a database where its description has the flag `--database`.
///
/// Expected behavior:
/// - `serve` is one that opens a database;
/// - the sentence of each that does names `--database` and `DATABASE_VARIABLE`'s value, each between backticks, and that of each other names neither.
#[test]
fn each_sentence_that_names_the_database_names_the_variable_that_the_program_reads() {
    let mut opening = Vec::new();

    for command in COMMANDS {
        let line = format!("describe {}", command.words);
        let (_, text) = answered(&line, None, AddressRead::Address);
        let said: Value = serde_json::from_str(&text).unwrap();
        let flags = said["result"]["command"]["flags"].as_array().unwrap();
        let opens = flags.iter().any(|flag| flag["name"] == "--database");

        let named = ["--database", DATABASE_VARIABLE]
            .map(|name| command.says.contains(&format!("`{name}`")));
        assert_eq!(named, [opens; 2], "{}: {}", command.words, command.says);
        if opens {
            opening.push(command.words);
        }
    }
    assert!(opening.contains(&"serve"), "{opening:?}");
}

/// A line that gives `serve` words that it does not take is refused as a wrong command line: a policy's folder and a first token's file among them, which are `org create`'s to take.
///
/// Scenario: `serve` is given `--policy` with a folder; `--first-token` with a file; `--listen` twice; `--listen` with no value; and a word by place; each with `FIRSTORDER_DATABASE` naming a database.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`, naming `serve` as the command, with `describe` to run next;
/// - the message of each says what is wrong: of the first two, that `serve` takes no flag of that name.
#[test]
fn a_line_that_serve_does_not_take_is_refused() {
    let lines = [
        ("serve --policy policy", "`serve` takes no flag `--policy`."),
        (
            "serve --first-token token",
            "`serve` takes no flag `--first-token`.",
        ),
        (
            "serve --listen 127.0.0.1:0 --listen 127.0.0.1:1",
            "This line gives `--listen` twice, and `serve` takes it once.",
        ),
        (
            "serve --listen",
            "This line gives `--listen` no value, and `serve` takes one after it.",
        ),
        (
            "serve policy",
            "This line gives `serve` 1 words by place, a number that it does not take.",
        ),
    ];

    for (line, message) in lines {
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
        assert_eq!(said["error"]["message"], message, "{line}");
        assert_eq!(said["command"], "firstorder serve", "{line}");
        assert_eq!(
            said["next_actions"][0]["command"], "firstorder describe",
            "{line}"
        );
    }
}

/// A `--listen` or a `--metrics` that is no address to listen on is refused with how one is written, and is never said back, since it may be a database's address with its password, given to the wrong flag.
///
/// Scenario: `serve` is given to listen on a database's address whose user's part holds a password; on the name of a host with a port; and on an address with no port; and then, as `--metrics`, the name of a host with a port, and an address whose port is 0, in whose place the system would choose one that no line says.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with its flag under `argument` and, under `written`, `<IP address>:<port>`, or `<IP address>:<port from 1>` of `--metrics`; the answer, whole, has no `args`, offers `describe` alone, and holds the value nowhere.
#[test]
fn an_address_to_listen_on_that_is_none_is_refused_and_never_said_back() {
    let database = "postgresql://keeper:s3cret@db.example/firstorder";
    let [address, metrics] = ["<IP address>:<port>", "<IP address>:<port from 1>"];
    for (flag, written, value) in [
        ("--listen", address, database),
        ("--listen", address, "localhost:7171"),
        ("--listen", address, "127.0.0.1"),
        ("--metrics", metrics, "localhost:7172"),
        ("--metrics", metrics, "127.0.0.1:0"),
    ] {
        let line = format!("serve {flag} {value}");
        let (exit, text) = answered(&line, None, AddressRead::Address);
        let said: Value = serde_json::from_str(&text).unwrap();

        let refused = json!({
            "ok": false,
            "command": "firstorder serve",
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("This line gives `{flag}` a value that is not written `{written}`."),
                "retryable": false,
                "details": {"argument": flag, "written": written},
            },
            "fix": format!("Give `serve` each `{flag}` written `{written}`."),
            "next_actions": [testing::describe_action()],
        });
        assert_eq!((exit, said), (2, refused), "{flag} {value}");
    }
}

/// `serve` prints the part that it is given, the address to listen on where that part listens, and that of the metrics where the line gives one, since it has no default: the engine listens nowhere, so none is printed of it. What names the file of a key or of a secret is never printed, since it may be its own text, given in its file's place.
///
/// Scenario: `serve` is given `--part front` with a key to sign with, then that with `--listen`, `--metrics`, a second key to check by and the secret of the forge's app, and then `--part engine` with its own; each names no database, so that it is refused before the server is asked to serve.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, since no database is named;
/// - the front's arguments are its part and the default address, or the one that it was given, and that of the metrics where it was given one, and the engine's are its part alone;
/// - no answer holds what was given to either flag of a key, or to the secret's.
#[test]
fn an_address_to_listen_on_is_printed_of_a_part_that_listens_alone() {
    let lines = [
        (FRONT, json!({"part": "front", "listen": "127.0.0.1:7171"})),
        (
            "serve --part front --listen 127.0.0.1:0 --metrics 127.0.0.1:7172 --signing-key key.pem --checking-key last.pem --delivery-secret shared.txt",
            json!({"part": "front", "listen": "127.0.0.1:0", "metrics": "127.0.0.1:7172"}),
        ),
        (
            "serve --part engine --order-signing-key order.pem",
            json!({"part": "engine"}),
        ),
    ];

    for (line, args) in lines {
        let (exit, text) = answered(line, None, AddressRead::Address);
        let said: Value = serde_json::from_str(&text).unwrap();

        assert_eq!(exit, 2, "{line}");
        let message = said["error"]["message"].as_str().unwrap();
        assert!(message.starts_with("No database is named"), "{message}");
        assert_eq!(said["args"], args, "{line}");
        for given in ["key.pem", "last.pem", "shared.txt", "order.pem"] {
            assert!(!text.contains(given), "{text}");
        }
    }
}

/// Each part with no key to sign with is refused, by its own line, whatever its database: it draws none, since no other front would take what it signed, and no runner (of a pool) would know the engine's.
///
/// Scenario: `serve` is given `--part front` alone, then with a key to check by, and then `--part engine` alone, `FIRSTORDER_DATABASE` naming a database, and then none.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`, and before the want of a database is told: the answer, whole, gives the part's own flag under `argument`, `--signing-key` or `--order-signing-key`, prints the part, with the front's address to listen on, and offers `describe` alone; its fix gives the whole command that makes a key's file, which bears the name of that key, and names `up`, which draws a key.
#[test]
fn a_part_that_is_given_no_key_to_sign_with_is_refused() {
    let front = json!({"part": "front", "listen": "127.0.0.1:7171"});
    let engine = json!({"part": "engine"});
    for (part, more, key, args) in [
        ("front", "", "signing-key", &front),
        ("front", " --checking-key last.pem", "signing-key", &front),
        ("engine", "", "order-signing-key", &engine),
    ] {
        for named in [
            Some("postgresql://keeper@db.example/firstorder".into()),
            None,
        ] {
            let line = format!("serve --part {part}{more}");
            let (exit, text) = answered(&line, named, AddressRead::Address);
            let said: Value = serde_json::from_str(&text).unwrap();

            let refused = json!({
                "ok": false,
                "command": "firstorder serve",
                "args": args,
                "error": {
                    "code": "usage",
                    "class": "usage",
                    "message": format!("This line gives `serve` `--part {part}` and no `--{key}`, which the {part} always takes."),
                    "retryable": false,
                    "details": {"argument": format!("--{key}")},
                },
                "fix": format!("Give `serve` `--{key}` and the file of a private key of P-256 in PEM, as `(umask 077; set -C; openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve > {key}.pem)` makes one, or run `up`, which draws one and runs both parts on one machine."),
                "next_actions": [testing::describe_action()],
            });
            assert_eq!((exit, said), (2, refused), "{line}");
        }
    }
}

/// `--listen`, `--metrics`, each flag that names a key of the front's, and the one that names the secret of the forge's app, beside `--part engine` is refused, since the engine listens nowhere, signs no token and takes no delivery from the forge, and so is the engine's key beside `--part front`, which so holds none that signs a work order; and none is said back.
///
/// Scenario: `serve` is given `--part engine` and then one of the five with its value, and then the two the other way round; and then `--part front` and the engine's key, both ways round too; with `FIRSTORDER_DATABASE` naming a database.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`: the answer, whole, names both flags under `flags`, says how each is given, has no `args`, offers `describe` alone, and holds the value nowhere.
#[test]
fn what_one_part_alone_takes_is_refused_beside_the_other() {
    let each = [
        ("engine", "--listen", "127.0.0.1:7272"),
        ("engine", "--metrics", "127.0.0.1:7272"),
        ("engine", "--signing-key", "key.pem"),
        ("engine", "--checking-key", "last.pem"),
        ("engine", "--delivery-secret", "shared.txt"),
        ("front", "--order-signing-key", "order.pem"),
    ];
    let lines = each.iter().flat_map(|(part, flag, value)| {
        [
            format!("serve --part {part} {flag} {value}"),
            format!("serve {flag} {value} --part {part}"),
        ]
        .map(|line| (*part, *flag, line))
    });
    for (part, flag, line) in lines {
        let named = Some("postgresql://keeper@db.example/firstorder".into());
        let (exit, text) = answered(&line, named, AddressRead::Address);
        let said: Value = serde_json::from_str(&text).unwrap();

        let refused = json!({
            "ok": false,
            "command": "firstorder serve",
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("This line gives `serve` `{flag}` beside `--part {part}`, and it takes no `{flag}` then."),
                "retryable": false,
                "details": {"flags": [flag, "--part"]},
            },
            "fix": format!("Give `serve` `--part {part}` with no `{flag}`, or `{flag}` with no `--part {part}`."),
            "next_actions": [testing::describe_action()],
        });
        assert_eq!((exit, said), (2, refused), "{line}");
    }
}

/// `serve` with no `--part` is refused with the two parts that it may name, and with `up` for a caller who wants both: a line names one address, which logs in as one database role, and each part runs as its own.
///
/// Scenario: `serve` is given nothing, and then an address to listen on alone, with `FIRSTORDER_DATABASE` naming a database.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`: the answer, whole, gives `--part` under `argument` and `front` and `engine` under `valid`, its fix names `up`, and it offers `describe` alone.
#[test]
fn a_line_that_names_no_part_is_refused_with_the_two_and_with_up() {
    for line in ["serve", "serve --listen 127.0.0.1:0"] {
        let named = Some("postgresql://keeper@db.example/firstorder".into());
        let (exit, text) = answered(line, named, AddressRead::Address);
        let said: Value = serde_json::from_str(&text).unwrap();

        let refused = json!({
            "ok": false,
            "command": "firstorder serve",
            "error": {
                "code": "usage",
                "class": "usage",
                "message": "This line gives `serve` no `--part`, which it takes always.",
                "retryable": false,
                "details": {"argument": "--part", "valid": ["front", "engine"]},
            },
            "fix": "Give `serve` `--part` and one of the values that the refusal's details list under `valid`, or run `up`, which runs both parts on one machine.",
            "next_actions": [testing::describe_action()],
        });
        assert_eq!((exit, said), (2, refused), "{line}");
    }
}

/// A `--part` that is none of the two parts is refused with the words that it takes, and is never said back.
///
/// Scenario: `serve` is given a part named `worker`, with `FIRSTORDER_DATABASE` naming a database.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`: the answer, whole, gives `--part` under `argument` and `front` and `engine` under `valid`, has no `args`, offers `describe` alone, and holds `worker` nowhere.
#[test]
fn a_part_that_is_neither_of_the_two_is_refused_with_the_words_that_it_takes() {
    let named = Some("postgresql://keeper@db.example/firstorder".into());
    let (exit, text) = answered("serve --part worker", named, AddressRead::Address);
    let said: Value = serde_json::from_str(&text).unwrap();

    let refused = json!({
        "ok": false,
        "command": "firstorder serve",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "This line gives `--part` a value that `serve` does not take for it.",
            "retryable": false,
            "details": {"argument": "--part", "valid": ["front", "engine"]},
        },
        "fix": "Give `serve` one of the values of `--part` that the refusal's details list under `valid`.",
        "next_actions": [testing::describe_action()],
    });
    assert_eq!((exit, said), (2, refused));
}

/// `serve` declares that it writes: it serves the API, whose commands write, and its engine acts on the cards.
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
