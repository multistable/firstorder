// SPDX-License-Identifier: Apache-2.0
//! The commands of organisations as the command line reads their words, the file of `migrate`'s organisations and the database's address, and what they answer. The work itself is held by the built program's tests, in `crates/hosts/firstorder/`, which reach a database. `org show`, which a server answers, has a file of its own.

mod automation;
mod invite;
mod state {
    mod show;
}

use std::cell::RefCell;

use firstorder_cli::{
    Asked, DatabaseGiven, Granted, Inviting, KeptWith, Operate, Program, Refused, Uncreated, takes,
};
use serde_json::{Value, json};
use wire::Sample;
use wire::access::{Migrated, OrgCreated, OrgInvited, OrganisationId, Organisations};

use firstorder_cli::testing::{
    answered_json, describe_action, next_lines, program, shell_words, words,
};

/// The address that every line names its database by.
const ADDRESS: &str = "postgresql://keeper@db.example/firstorder";

/// The two roles of a line of `migrate`.
const ROLES: &str = "--callers-role front --platform-role engine";

/// A part that notes what it was asked, a line each, and answers a value made up: `migrate`, that it made each organisation; `org create`, that it made `acme`; `org invite`, that it invited Ada there, by a code in the file `code`; and `org list`, one organisation, `acme`, that others follow.
#[derive(Default)]
struct Notes {
    /// What it was asked, in order.
    asked: RefCell<Vec<String>>,
}

impl Notes {
    /// Notes `what` was asked on `database`.
    fn note(&self, database: &DatabaseGiven, what: &str) {
        let note = format!("{}: {what}", database.address);
        self.asked.borrow_mut().push(note);
    }
}

impl Operate for Notes {
    fn migrate(
        &self,
        database: &DatabaseGiven,
        granted: Granted<'_>,
        asked: &[Asked],
    ) -> Result<Migrated, Box<Refused>> {
        let Granted { callers, platform } = granted;
        let listed: Vec<String> = asked
            .iter()
            .map(|asked| format!("{} {}", asked.id, asked.admin))
            .collect();
        self.note(database, &format!("{callers} {platform} {listed:?}"));
        Ok(Migrated {
            made: asked.iter().map(|asked| asked.id.clone()).collect(),
            kept: Vec::new(),
        })
    }

    fn create(
        &self,
        database: &DatabaseGiven,
        asked: &Asked,
        _: &KeptWith,
    ) -> Result<OrgCreated, Uncreated> {
        self.note(database, &format!("{} {}", asked.id, asked.admin));
        Ok(OrgCreated::sample())
    }

    fn invite(
        &self,
        database: &DatabaseGiven,
        inviting: &Inviting,
    ) -> Result<OrgInvited, Box<Refused>> {
        let Inviting {
            organisation,
            member,
            file,
        } = inviting;
        let member = member.as_ref().map(ToString::to_string);
        self.note(
            database,
            &format!("{organisation} {member:?} {}", file.display()),
        );
        Ok(OrgInvited::sample())
    }

    fn list(
        &self,
        database: &DatabaseGiven,
        after: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>> {
        self.note(database, &format!("{after:?}"));
        Ok(Organisations::samples().pop().unwrap())
    }
}

/// Runs the words of `line`, parted by a space, with `--database` and its address after them and `notes` as the part that works, and returns the exit status and the one line printed, read as JSON.
fn answered(line: &str, notes: &Notes) -> (u8, Value) {
    let program = Program {
        operate: notes,
        ..program()
    };
    let line = format!("{line} --database {ADDRESS}");
    let (exit, said) = answered_json(&program, &words(&line), std::io::empty()).unwrap();
    assert!(!said.to_string().contains("keeper"), "{said}");
    (exit, said)
}

/// Runs `migrate` with the file `name` of the folder `org/`, beside this one, named from the crate's folder, where its tests run, and returns its exit, its answer and what the part was asked.
fn migrated(name: &str) -> (u8, Value, Vec<String>) {
    let notes = Notes::default();
    let line = format!("migrate {ROLES} --organisations tests/cli/org/{name}");
    let (exit, said) = answered(&line, &notes);
    (exit, said, notes.asked.into_inner())
}

/// `migrate` hands the part the two roles and each organisation of its file, in the file's order, and answers what the part did; with no file, it hands it none.
///
/// Scenario: `migrate` is run with a file that lists `beta` and then `acme`, each with an admin; and then with no file.
///
/// Expected behavior:
/// - each exits 0; the first answers both made, in the file's order, and the second none;
/// - the part was asked on the line's database with the roles `front` and `engine`, and with the two organisations and then with none.
#[test]
fn migrate_hands_on_the_roles_and_the_organisations_of_its_file() {
    let (exit, said, asked) = migrated("two.json");
    let notes = Notes::default();
    let (alone_exit, alone) = answered(&format!("migrate {ROLES}"), &notes);

    assert_eq!((exit, alone_exit), (0, 0), "{said} {alone}");
    assert_eq!(said["command"], "firstorder migrate");
    assert_eq!(
        said["result"],
        json!({"made": ["beta", "acme"], "kept": []})
    );
    assert_eq!(alone["result"], json!({"made": [], "kept": []}));
    let on = |what: &str| format!("{ADDRESS}: {what}");
    assert_eq!(
        asked,
        [on(
            r#"front engine ["beta ada@example.com", "acme Alan@Example.com"]"#
        )]
    );
    assert_eq!(*notes.asked.borrow(), [on("front engine []")]);
}

/// A file of organisations that does not read is refused whole, with each problem where it is, before anything connects.
///
/// Scenario: `migrate` is run with a file whose five entries are a good one, one whose id is `Acme`, one whose admin is no address, one with a field that no organisation has, and one of the first's id.
///
/// Expected behavior:
/// - it is refused `invalid`, exit 6, with a problem at each of the four, by its place in the list;
/// - the admin's problem says what an email address is, as a policy's does;
/// - the part is asked nothing.
#[test]
fn a_file_of_organisations_that_does_not_read_is_refused_with_each_problem() {
    let (exit, said, asked) = migrated("wrong.json");

    assert_eq!((exit, &said["error"]["code"]), (6, &json!("invalid")));
    let problems = said["error"]["details"]["problems"].as_array().unwrap();
    let pointers: Vec<&str> = problems
        .iter()
        .map(|problem| problem["pointer"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(pointers, ["/1/id", "/2/admin", "/3", "/4/id"], "{said}");
    assert_eq!(
        problems[1]["message"],
        "A person's email address is a name, one `@` and a place, with no white space and no control character, as `name@example.com`."
    );
    assert_eq!(asked, [""; 0]);
}

/// A file that is no list of JSON is refused whole, and one that is not there is a wrong line; neither connects.
///
/// Scenario: `migrate` is run with a file that holds one organisation in no list; and then with a file that nobody wrote.
///
/// Expected behavior:
/// - the first is refused `invalid`, exit 6, with one problem of the whole file;
/// - the second is refused `usage`, exit 2, with a fix that names `--organisations`;
/// - the part is asked nothing.
#[test]
fn a_file_that_holds_no_list_or_is_not_there_is_refused() {
    let (exit, said, asked) = migrated("alone.json");
    let notes = Notes::default();
    let (missing_exit, missing) = answered(
        &format!("migrate {ROLES} --organisations no-such-file.json"),
        &notes,
    );

    assert_eq!((exit, &said["error"]["code"]), (6, &json!("invalid")));
    assert_eq!(
        said["error"]["details"]["problems"][0]["location"], "whole",
        "{said}"
    );
    assert_eq!(asked, [""; 0]);
    assert_eq!(
        (missing_exit, &missing["error"]["code"]),
        (2, &json!("usage"))
    );
    let fix = missing["fix"].as_str().unwrap();
    assert!(fix.contains("`--organisations`"), "{fix}");
    assert!(notes.asked.borrow().is_empty());
}

/// `org create` hands the part the id and the address of its line, and answers the organisation made with its first admin; a line whose id or address is not written as one is refused before the part is asked.
///
/// Scenario: `org create acme` is run with Ada's address; then with the id `Acme`; then with `--admin` of `ada`, of `a@b@c`, of `@example.com` and of `ada@`; and then with no `--admin`.
///
/// Expected behavior:
/// - the first exits 0 and answers `acme` with the actor's id that the part gave;
/// - every other is refused `usage`, exit 2, with the facts of what is wrong, and no value of the line in them;
/// - the part was asked once.
#[test]
fn org_create_hands_on_an_id_and_an_address_that_are_written_as_such() {
    let notes = Notes::default();

    let (exit, made) = answered("org create acme --admin ada@example.com", &notes);
    let wrong = [
        ("org create Acme --admin ada@example.com", "argument", "id"),
        ("org create acme --admin ada", "argument", "--admin"),
        ("org create acme --admin a@b@c", "argument", "--admin"),
        (
            "org create acme --admin @example.com",
            "argument",
            "--admin",
        ),
        ("org create acme --admin ada@", "argument", "--admin"),
        ("org create acme", "flag", "--admin"),
    ];

    assert_eq!(exit, 0, "{made}");
    assert_eq!(
        made["result"],
        json!({"organisation": "acme", "admin": "00000000-0000-0000-0000-000000000003"})
    );
    for (line, key, what) in wrong {
        let (exit, said) = answered(line, &notes);
        assert_eq!(
            (exit, &said["error"]["code"], &said["error"]["details"][key]),
            (2, &json!("usage"), &json!(what)),
            "{line}: {said}"
        );
    }
    assert_eq!(
        *notes.asked.borrow(),
        [format!("{ADDRESS}: acme ada@example.com")]
    );
}

/// A flag's value that is not written as its command's form holds it to be is refused by the form, and no part of what is printed holds it, since it may be a secret put in its place.
///
/// Scenario: `org create acme --admin 's3cret words'` and `org list --after 's3cret words'` are answered, each value one word of a shell; and the program is asked whether it takes each, and `org create acme --admin ada@example.com` and `org list --after acme`.
///
/// Expected behavior:
/// - each of the first two is refused `usage`, exit 2, with the flag under `argument` and how it is written under `written`; the answer, whole, has no `args`, offers `describe` alone, and holds the value nowhere;
/// - the program takes neither of the first two, and takes the other two;
/// - the part is asked nothing.
#[test]
fn a_flags_value_that_is_not_written_as_it_must_be_is_refused_and_printed_nowhere() {
    let notes = Notes::default();
    let program = Program {
        operate: &notes,
        ..program()
    };
    let lines = [
        (
            "org create acme",
            "org create",
            "--admin",
            "name@example.com",
        ),
        ("org list", "org list", "--after", "[a-z][a-z0-9-]{1,38}"),
    ];

    for (line, command, flag, written) in lines {
        let line = shell_words(&format!("{line} {flag} 's3cret words'")).unwrap();
        let (exit, said) = answered_json(&program, &line, std::io::empty()).unwrap();

        let refused = json!({
            "ok": false,
            "command": format!("firstorder {command}"),
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("This line gives `{flag}` a value that is not written `{written}`."),
                "retryable": false,
                "details": {"argument": flag, "written": written},
            },
            "fix": format!("Give `{command}` each `{flag}` written `{written}`."),
            "next_actions": [describe_action()],
        });
        assert_eq!((exit, said), (2, refused), "{line:?}");
        assert!(!takes(&line), "{line:?}");
    }
    assert!(takes(&words("org create acme --admin ada@example.com")));
    assert!(takes(&words("org list --after acme")));
    assert!(notes.asked.borrow().is_empty());
}

/// A line whose flag and whose words by place are both wrong is refused for the flag, as each flag is judged before the words by place are.
///
/// Scenario: `org create` is given `--admin ada` with the id `Acme`, and with no id; and `org list`, which takes no word by place, `more` and `--after Acme`.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with the flag under `argument`: `--admin`, `--admin` and `--after`;
/// - the part is asked nothing.
#[test]
fn a_line_whose_flag_and_id_are_both_wrong_is_refused_for_the_flag() {
    let notes = Notes::default();

    for (line, flag) in [
        ("org create Acme --admin ada", "--admin"),
        ("org create --admin ada", "--admin"),
        ("org list more --after Acme", "--after"),
    ] {
        let (exit, said) = answered(line, &notes);
        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}: {said}"
        );
        assert_eq!(said["error"]["details"]["argument"], flag, "{line}: {said}");
    }
    assert!(notes.asked.borrow().is_empty());
}

/// `org list` offers the line that lists the organisations after the last where more are left, which hands the part that id.
///
/// Scenario: `org list` is run, whose part answers one organisation, `acme`, that others follow; then `org list --after acme`.
///
/// Expected behavior:
/// - the first exits 0 and offers `org list --after acme`, with a placeholder for the database that its line gave;
/// - the part was asked for the organisations from the first, and then for those after `acme`.
#[test]
fn org_list_offers_the_line_that_lists_the_next() {
    let notes = Notes::default();

    let (exit, said) = answered("org list", &notes);
    let (after_exit, _) = answered("org list --after acme", &notes);

    assert_eq!((exit, after_exit), (0, 0), "{said}");
    assert_eq!(said["result"]["after"], "acme");
    assert_eq!(
        next_lines(&said),
        ["firstorder org list --after acme --database <database>"]
    );
    let after: OrganisationId = "acme".parse().unwrap();
    assert_eq!(
        *notes.asked.borrow(),
        [
            format!("{ADDRESS}: None"),
            format!("{ADDRESS}: {:?}", Some(after))
        ]
    );
}
