// SPDX-License-Identifier: Apache-2.0
//! How a command logs in to its database, as the command line reads `--database-login`: which commands take it, that each declares that it reaches outside, what each hands its part, and that a password beside it is refused. The login itself is held by the program's own tests, in `crates/hosts/firstorder/`.

use std::cell::RefCell;
use std::ffi::OsString;

use firstorder_cli::testing::{answered_json, describe_action, next_lines, program, words};
use firstorder_cli::{
    AddressRead, Addresses, Asked, Automating, COMMANDS, DatabaseGiven, DatabaseLogin, DevReplay,
    Granted, Inviting, KeptWith, Operate, Program, Refused, Serve, Serving, Uncreated,
};
use serde_json::{Value, json};
use wire::Saying;
use wire::access::{
    AutomationMade, Migrated, OrgCreated, OrgInvited, OrganisationId, Organisations,
};
use wire::board::{CardId, Replayed};
use wire::{Code, Served};

/// The address that the variable names each database by.
const ADDRESS: &str = "postgresql://keeper@db.example/firstorder";

/// A line of each command that opens the database that it is given, `serve`'s once for each of its parts.
const LINES: [&str; 8] = [
    "serve --part front --signing-key key.pem",
    "serve --part engine --order-signing-key key.pem",
    "migrate --callers-role front --platform-role engine",
    "org create acme --admin ada@example.com",
    "org invite acme --code code",
    "org list",
    "automation create acme deploys --first-token token --server http://127.0.0.1:7171",
    "dev replay",
];

/// The parts of the commands that open a database, which note each database that they are given and how to log in there, and refuse `away`.
#[derive(Default)]
struct Notes {
    /// What they were given, in order.
    given: RefCell<Vec<(String, DatabaseLogin)>>,
}

impl Notes {
    /// Notes `database`, and returns the refusal of what was asked there.
    fn noted(&self, database: &DatabaseGiven) -> Box<Refused> {
        let given = (database.address.clone(), database.login);
        self.given.borrow_mut().push(given);
        Refused::new(Code::Away, "It is away.", "Start it.")
    }
}

impl Serve for Notes {
    fn serve(
        &self,
        serving: Serving,
        _: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Refused>> {
        Err(self.noted(&serving.database))
    }
}

impl DevReplay for Notes {
    fn replay(&self, database: &DatabaseGiven) -> Result<(Replayed, Vec<CardId>), Box<Refused>> {
        Err(self.noted(database))
    }
}

impl Operate for Notes {
    fn migrate(
        &self,
        database: &DatabaseGiven,
        _: Granted<'_>,
        _: &[Asked],
    ) -> Result<Migrated, Box<Refused>> {
        Err(self.noted(database))
    }

    fn create(
        &self,
        database: &DatabaseGiven,
        _: &Asked,
        _: &KeptWith,
    ) -> Result<OrgCreated, Uncreated> {
        Err(self.noted(database).into())
    }

    fn invite(&self, database: &DatabaseGiven, _: &Inviting) -> Result<OrgInvited, Box<Refused>> {
        Err(self.noted(database))
    }

    fn automate(
        &self,
        database: &DatabaseGiven,
        _: &Automating,
    ) -> Result<AutomationMade, Box<Refused>> {
        Err(self.noted(database))
    }

    fn list(
        &self,
        database: &DatabaseGiven,
        _: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>> {
        Err(self.noted(database))
    }
}

/// An environment whose `FIRSTORDER_DATABASE` holds [`ADDRESS`].
struct Environment {
    /// What the program's reader finds in the address.
    reading: AddressRead,
    /// Whether `PGPASSWORD` gives a password.
    password: bool,
}

impl Addresses for Environment {
    fn variable(&self) -> Option<OsString> {
        Some(ADDRESS.into())
    }

    fn gives_password(&self) -> bool {
        self.password
    }

    fn read(&self, _: &str) -> AddressRead {
        self.reading.clone()
    }
}

/// The environment of a login by a token: an address that holds no password, and no other password given.
const NO_PASSWORD: Environment = Environment {
    reading: AddressRead::Address,
    password: false,
};

/// Runs the words of `line`, parted by a space, in `environment`, and returns the exit status, the one line printed, read as JSON, and what the parts were given.
fn answered(line: &str, environment: &Environment) -> (u8, Value, Vec<(String, DatabaseLogin)>) {
    let notes = Notes::default();
    let program = Program {
        database: environment,
        serve: &notes,
        dev_replay: &notes,
        operate: &notes,
        ..program()
    };
    let (exit, said) = answered_json(&program, &words(line), std::io::empty()).unwrap();
    (exit, said, notes.given.into_inner())
}

/// Every command that opens the database that it is given takes `--database-login`, whose one value is `token`, and says in its sentence what that does; and no other command takes it, `up` among them, which logs in to its database as three roles.
///
/// Scenario: each command of the list is described.
///
/// Expected behavior:
/// - the commands that take `--database-login` are those that take `--database`, but `up`;
/// - each takes it as a flag that may be left out, with the one valid value `token`;
/// - the sentence of each names `--database-login token` and the workload that signs, and that of no other does.
#[test]
fn every_command_that_opens_the_database_that_it_is_given_takes_a_login() {
    let mut taking = Vec::new();

    for command in COMMANDS {
        let (_, said, _) = answered(&format!("describe {}", command.words), &NO_PASSWORD);
        let flags = said["result"]["command"]["flags"].as_array().unwrap();
        let flag = |name: &str| flags.iter().find(|flag| flag["name"] == name);
        let login = flag("--database-login");

        let opens = flag("--database").is_some() && command.words != "up";
        assert_eq!(login.is_some(), opens, "{}", command.words);
        assert_eq!(
            command
                .says
                .contains("With `--database-login token` it logs in ")
                && command
                    .says
                    .contains("the identity that the cloud gives its workload"),
            opens,
            "{}: {}",
            command.words,
            command.says
        );
        if let Some(login) = login {
            assert_eq!(login["valid"], json!(["token"]), "{login}");
            assert_eq!(login["required"], json!(false), "{login}");
            taking.push(command.words);
        }
    }
    assert_eq!(
        taking,
        [
            "dev replay",
            "migrate",
            "org create",
            "org invite",
            "org list",
            "automation create",
            "serve"
        ]
    );
}

/// Each command that takes `--database-login` declares that it reaches outside the program's own: a login by a token asks the cloud for the workload's credentials, and what a command declares is said of the most that it can do.
///
/// Scenario: each command of the list is described, and those whose flags hold `--database-login` are kept.
///
/// Expected behavior:
/// - `dev replay` is among them;
/// - none of them is described as one that does not reach outside.
#[test]
fn each_command_that_takes_a_login_declares_that_it_reaches_outside() {
    let mut taking = Vec::new();
    let mut undeclared = Vec::new();

    for command in COMMANDS {
        let (_, said, _) = answered(&format!("describe {}", command.words), &NO_PASSWORD);
        let described = &said["result"]["command"];
        let flags = described["flags"].as_array().unwrap();
        if flags.iter().any(|flag| flag["name"] == "--database-login") {
            taking.push(command.words);
            if described["external"] != json!(true) {
                undeclared.push(command.words);
            }
        }
    }

    assert!(taking.contains(&"dev replay"), "{taking:?}");
    assert_eq!(undeclared, [""; 0]);
}

/// Each command hands its part the login that its line names, and one by a password where the line names none; and a line that is offered again holds the login as it was given, since it is no secret.
///
/// Scenario: a line of each command that opens a database is run with no `--database-login`, and then with `--database-login token`, in an environment whose variable names the database and that gives no password; each part refuses `away`.
///
/// Expected behavior:
/// - each is refused `away`, exit 7, and its part was given the variable's address once, with a login by a password, and then by a token;
/// - of the second, the arguments that are printed hold the login, `token`, and the line that is offered first ends with `--database-login token`.
#[test]
fn each_command_hands_on_the_login_that_its_line_names() {
    for line in LINES {
        let by_token = format!("{line} --database-login token");

        let (password_exit, _, by_password) = answered(line, &NO_PASSWORD);
        let (token_exit, said, given) = answered(&by_token, &NO_PASSWORD);

        let address = ADDRESS.to_owned();
        assert_eq!((password_exit, token_exit), (7, 7), "{line}: {said}");
        assert_eq!(
            by_password,
            [(address.clone(), DatabaseLogin::Password)],
            "{line}"
        );
        assert_eq!(given, [(address, DatabaseLogin::Token)], "{line}");
        assert_eq!(said["args"]["database_login"], "token", "{said}");
        let next = next_lines(&said);
        assert!(next[0].ends_with(" --database-login token"), "{next:?}");
    }
}

/// A login by a token beside a password is refused before the database is asked for, since which of the two is meant is not known, and says where the password is and nothing of it.
///
/// Scenario: a line of each command that opens a database is run with `--database-login token`: where the address that the variable holds has a password, where `PGPASSWORD` gives one, and where both do; and then with no `--database-login`, where both do.
///
/// Expected behavior:
/// - each of the first three is refused `usage`, exit 2, with `--database-login` under `argument`, and its part is given nothing;
/// - the message and the fix name the variable that holds the password, `FIRSTORDER_DATABASE` where both do; the fix says to leave `--database-login` out for that password;
/// - the last is not refused for it: its part is given the database, with a login by a password.
#[test]
fn a_password_beside_a_login_by_a_token_is_refused_before_anything_is_opened() {
    let holding = AddressRead::Password;
    let in_an = |reading: &AddressRead, password| Environment {
        reading: reading.clone(),
        password,
    };
    let of_the_address = (
        "This line logs in to its database by a token, as `--database-login token` says, and the address that `FIRSTORDER_DATABASE` holds gives a password beside it.",
        "Take the password out of the address in `FIRSTORDER_DATABASE`, or leave `--database-login` out to log in by that password.",
    );
    let of_the_variable = (
        "This line logs in to its database by a token, as `--database-login token` says, and `PGPASSWORD` gives a password beside it.",
        "Unset `PGPASSWORD`, or leave `--database-login` out to log in by that password.",
    );

    for line in LINES {
        for (environment, (message, fix)) in [
            (in_an(&holding, false), of_the_address),
            (in_an(&AddressRead::Address, true), of_the_variable),
            (in_an(&holding, true), of_the_address),
        ] {
            let by_token = format!("{line} --database-login token");
            let (exit, said, given) = answered(&by_token, &environment);

            assert_eq!(
                (exit, &said["error"]["code"]),
                (2, &json!("usage")),
                "{line}: {said}"
            );
            assert_eq!(said["error"]["message"], message, "{line}");
            assert_eq!(said["fix"], fix, "{line}");
            assert_eq!(
                said["error"]["details"],
                json!({"argument": "--database-login"}),
                "{line}"
            );
            assert_eq!(given, [], "{line}");
        }
        let (exit, _, given) = answered(line, &in_an(&holding, true));
        assert_eq!(exit, 7, "{line}");
        assert_eq!(given, [(ADDRESS.to_owned(), DatabaseLogin::Password)]);
    }
}

/// A login that is none is refused by the form, with the one that there is, and is never said back; and `up` takes no login.
///
/// Scenario: `dev replay` is given `--database-login password`, and `up` is given `--database-login token`, each in an environment whose variable names a database.
///
/// Expected behavior:
/// - the first is refused `usage`, exit 2, with `--database-login` under `argument` and `token` alone under `valid`, and the answer, whole, holds `password` nowhere and offers `describe` alone;
/// - the second is refused `usage`, exit 2, as each word that opens with a flag of the form's, here `--database`, and is none of them;
/// - no part is given a database.
#[test]
fn a_login_that_is_none_is_refused_and_up_takes_no_login() {
    let (exit, said, given) = answered("dev replay --database-login password", &NO_PASSWORD);
    let (up_exit, up, _) = answered("up --database-login token", &NO_PASSWORD);

    assert_eq!(
        (exit, said),
        (
            2,
            json!({
                "ok": false,
                "command": "firstorder dev replay",
                "error": {
                    "code": "usage",
                    "class": "usage",
                    "message": "This line gives `--database-login` a value that `dev replay` does not take for it.",
                    "retryable": false,
                    "details": {"argument": "--database-login", "valid": ["token"]},
                },
                "fix": "Give `dev replay` one of the values of `--database-login` that the refusal's details list under `valid`.",
                "next_actions": [describe_action()],
            })
        )
    );
    assert_eq!(given, []);
    assert_eq!((up_exit, &up["error"]["code"]), (2, &json!("usage")));
    assert_eq!(up["error"]["details"], json!({"flag": "--database"}));
}
