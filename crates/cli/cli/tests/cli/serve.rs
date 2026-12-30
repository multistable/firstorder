// SPDX-License-Identifier: Apache-2.0
//! `serve` as the command line reads its words and its database's address, refused before anything connects, and as the chart gives them. What it serves is held by the built program's tests, in `crates/hosts/firstorder/`, which may reach a database.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use firstorder_cli::{AddressRead, COMMANDS, DATABASE_VARIABLE, Program, takes};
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
            "This line gives `--listen` twice, and `serve` takes each flag once.",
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

/// `serve` prints the part that it is given, the address to listen on where that part listens, and that of the metrics where the line gives one, since it has no default: the engine listens nowhere, so none is printed of it. What names the file of a key is never printed, since it may be the key's own text, given in its file's place.
///
/// Scenario: `serve` is given `--part front` with a key to sign with, then that with `--listen`, `--metrics` and a second key to check by, and then `--part engine`; each names no database, so that it is refused before the server is asked to serve.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, since no database is named;
/// - the front's arguments are its part and the default address, or the one that it was given, and that of the metrics where it was given one, and the engine's are its part alone;
/// - no answer holds what was given to either flag of a key.
#[test]
fn an_address_to_listen_on_is_printed_of_a_part_that_listens_alone() {
    let lines = [
        (FRONT, json!({"part": "front", "listen": "127.0.0.1:7171"})),
        (
            "serve --part front --listen 127.0.0.1:0 --metrics 127.0.0.1:7172 --signing-key key.pem --checking-key last.pem",
            json!({"part": "front", "listen": "127.0.0.1:0", "metrics": "127.0.0.1:7172"}),
        ),
        ("serve --part engine", json!({"part": "engine"})),
    ];

    for (line, args) in lines {
        let (exit, text) = answered(line, None, AddressRead::Address);
        let said: Value = serde_json::from_str(&text).unwrap();

        assert_eq!(exit, 2, "{line}");
        let message = said["error"]["message"].as_str().unwrap();
        assert!(message.starts_with("No database is named"), "{message}");
        assert_eq!(said["args"], args, "{line}");
        for given in ["key.pem", "last.pem"] {
            assert!(!text.contains(given), "{text}");
        }
    }
}

/// The front with no key to sign with is refused, by its own line, whatever its database: it draws none, since no other front would take what it signed.
///
/// Scenario: `serve` is given `--part front` alone, and then with a key to check by, `FIRSTORDER_DATABASE` naming a database, and then none.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`, and before the want of a database is told: the answer, whole, gives `--signing-key` under `argument`, prints the part and the address to listen on, and offers `describe` alone; its fix gives the whole command that makes a key's file, and names `up`, which draws a key.
#[test]
fn a_front_that_is_given_no_key_to_sign_with_is_refused() {
    for more in ["", " --checking-key last.pem"] {
        for named in [
            Some("postgresql://keeper@db.example/firstorder".into()),
            None,
        ] {
            let line = format!("serve --part front{more}");
            let (exit, text) = answered(&line, named, AddressRead::Address);
            let said: Value = serde_json::from_str(&text).unwrap();

            let refused = json!({
                "ok": false,
                "command": "firstorder serve",
                "args": {"part": "front", "listen": "127.0.0.1:7171"},
                "error": {
                    "code": "usage",
                    "class": "usage",
                    "message": "This line gives `serve` `--part front` and no `--signing-key`, which the front always takes.",
                    "retryable": false,
                    "details": {"argument": "--signing-key"},
                },
                "fix": "Give `serve` `--signing-key` and the file of a private key of P-256 in PEM, as `(umask 077; set -C; openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve > signing-key.pem)` makes one, or run `up`, which draws one and runs both parts on one machine.",
                "next_actions": [testing::describe_action()],
            });
            assert_eq!((exit, said), (2, refused), "{line}");
        }
    }
}

/// `--listen`, `--metrics`, and each flag that names a key, beside `--part engine` is refused, since the engine listens nowhere and signs nothing, and is never said back.
///
/// Scenario: `serve` is given `--part engine` and then one of the four with its value, and then the two the other way round, with `FIRSTORDER_DATABASE` naming a database.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, before the server is asked to serve, which would refuse `bug`: the answer, whole, names both flags under `flags`, says how each is given, has no `args`, offers `describe` alone, and holds the value nowhere.
#[test]
fn what_the_front_alone_takes_is_refused_beside_the_engine() {
    let flags = [
        ("--listen", "127.0.0.1:7272"),
        ("--metrics", "127.0.0.1:7272"),
        ("--signing-key", "key.pem"),
        ("--checking-key", "last.pem"),
    ];
    for (flag, line) in flags.into_iter().flat_map(|(flag, value)| {
        let after = format!("serve --part engine {flag} {value}");
        let before = format!("serve {flag} {value} --part engine");
        [(flag, after), (flag, before)]
    }) {
        let named = Some("postgresql://keeper@db.example/firstorder".into());
        let (exit, text) = answered(&line, named, AddressRead::Address);
        let said: Value = serde_json::from_str(&text).unwrap();

        let refused = json!({
            "ok": false,
            "command": "firstorder serve",
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("This line gives `serve` `{flag}` beside `--part engine`, and it takes no `{flag}` then."),
                "retryable": false,
                "details": {"flags": [flag, "--part"]},
            },
            "fix": format!("Give `serve` `--part engine` with no `{flag}`, or `{flag}` with no `--part engine`."),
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

/// What the chart renders from its own `values.yaml`, whose database roles log in by password and which gives no secret of the forge's app, as the repository keeps it beside the chart.
const RENDERED: &str = include_str!("../../../../../charts/firstorder/ci/rendered/values.yaml");

/// Returns the words of each list of `args` that `rendered` gives a container, in their order, and each word with no quotes around it.
fn passed(rendered: &str) -> Vec<Vec<OsString>> {
    let word = |line: &str| Some(line.trim().strip_prefix("- ")?.trim_matches('"').into());
    let words = |list: &str| list.lines().map_while(word).collect();
    rendered.split(" args:\n").skip(1).map(words).collect()
}

/// The program takes each line that its chart passes it, as the chart renders it from its own `values.yaml`; and a chart that passed a flag that the program does not take would be told. A front whose line it takes may be refused all the same: the chart gives it no `--signing-key` yet, which the command asks and the reading of a line does not.
///
/// Scenario: the `args` of each container are read from what the chart renders, and the program's own reader is asked whether it takes them; then the same, where what the chart renders writes `--measures` for `--metrics`.
///
/// Expected behavior:
/// - there are three lines: the engine's, the front's, which gives `--metrics`, and that of the job that migrates; and the program takes each;
/// - with the flag renamed, it takes the other two, and not the front's.
#[test]
fn the_program_takes_each_line_that_its_chart_passes_it() {
    let lines = passed(RENDERED);
    let renamed = passed(&RENDERED.replace("--metrics", "--measures"));
    let taken = |lines: &[Vec<OsString>]| lines.iter().map(|line| takes(line)).collect::<Vec<_>>();
    let words = ["engine", "front", "--metrics", "migrate"];
    let holding = |word: &str| {
        let holds = |line: &usize| lines[*line].contains(&word.into());
        (0..lines.len()).filter(holds).collect::<Vec<_>>()
    };

    assert_eq!(taken(&lines), [true; 3], "{lines:?}");
    assert_eq!(words.map(holding), [[0], [1], [1], [2]]);
    assert_eq!(taken(&renamed), [true, false, true], "{renamed:?}");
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
