// SPDX-License-Identifier: Apache-2.0
//! What `org create` takes beside an id and an admin: the first token's file with its server's address, which go together, and the policy's folder; and what it answers where it is refused `answer_lost`. The making itself, and a folder that is read, are held by the built program's tests, in `crates/hosts/firstorder/`, which may read the disk.

use std::cell::RefCell;

use firstorder_cli::testing::{
    Named, NoOperate, answered_json, describe_action, next_lines, program, words,
};
use firstorder_cli::{
    AddressRead, Asked, DatabaseGiven, FirstToken, Granted, Inviting, KeptWith, Operate, Program,
    Refused, Uncreated, takes,
};
use serde_json::{Value, json};
use wire::access::{Migrated, OrgCreated, OrgInvited, OrganisationId, Organisations};
use wire::{Code, Sample};

/// The words that every line here opens with.
const ACME: &str = "org create acme --admin ada@example.com";

/// What the part answers a making.
#[derive(Clone, Copy)]
enum Answers {
    /// That it made `acme`.
    Made,
    /// That it does not know whether it did.
    Unknown,
}

/// A part that notes what `org create` is to keep with the organisation, and answers as `answers` says; `migrate`, `org invite` and `org list`, which no line here runs, it refuses.
struct Notes {
    /// What each making was to keep with the organisation, in order.
    with: RefCell<Vec<KeptWith>>,
    /// What it answers.
    answers: Answers,
}

impl Operate for Notes {
    fn migrate(
        &self,
        database: &DatabaseGiven,
        granted: Granted<'_>,
        asked: &[Asked],
    ) -> Result<Migrated, Box<Refused>> {
        NoOperate.migrate(database, granted, asked)
    }

    fn create(
        &self,
        _: &DatabaseGiven,
        _: &Asked,
        with: &KeptWith,
    ) -> Result<OrgCreated, Uncreated> {
        self.with.borrow_mut().push(with.clone());
        match self.answers {
            Answers::Made => Ok(OrgCreated::sample()),
            Answers::Unknown => Err(Uncreated::Unknown(Refused::new(
                Code::AnswerLost,
                "It is not known.",
                "Look for it.",
            ))),
        }
    }

    fn invite(
        &self,
        database: &DatabaseGiven,
        inviting: &Inviting,
    ) -> Result<OrgInvited, Box<Refused>> {
        NoOperate.invite(database, inviting)
    }

    fn list(
        &self,
        database: &DatabaseGiven,
        after: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>> {
        NoOperate.list(database, after)
    }
}

/// Runs the words of `line`, parted by a space, on a database that the environment names, with a part that answers as `answers` says, and returns the exit status, the one line printed, read as JSON, and what the part was given to keep.
fn answered(line: &str, answers: Answers) -> (u8, Value, Vec<KeptWith>) {
    let database = Named {
        variable: Some("postgresql://db.example/firstorder".into()),
        reading: AddressRead::Address,
    };
    let notes = Notes {
        with: RefCell::default(),
        answers,
    };
    let program = Program {
        database: &database,
        operate: &notes,
        ..program()
    };
    let (exit, said) = answered_json(&program, &words(line), std::io::empty()).unwrap();
    (exit, said, notes.with.into_inner())
}

/// `org create` hands the part the first token's file with its server's address, and nothing where the line gives neither.
///
/// Scenario: `org create acme` is run with `--first-token` and the file `token.toml`, and `--server` with an address that ends in `/`; then with neither.
///
/// Expected behavior:
/// - each exits 0; the first's arguments give the file and the address as they were typed;
/// - the part was given the file, and the address with no `/` after it, with no policy; and then nothing to keep.
#[test]
fn org_create_hands_on_where_the_first_token_goes() {
    let line = format!("{ACME} --first-token token.toml --server http://127.0.0.1:7171/");

    let (exit, said, with) = answered(&line, Answers::Made);
    let (bare_exit, bare, bare_with) = answered(ACME, Answers::Made);

    assert_eq!((exit, bare_exit), (0, 0), "{said} {bare}");
    assert_eq!(
        said["args"],
        json!({
            "id": "acme",
            "admin": "ada@example.com",
            "first_token": "token.toml",
            "server": "http://127.0.0.1:7171/",
        })
    );
    let all = KeptWith {
        policy: None,
        first_token: Some(FirstToken {
            file: "token.toml".into(),
            server: "http://127.0.0.1:7171".to_owned(),
        }),
    };
    assert_eq!(with, [all]);
    assert_eq!(bare_with, [KeptWith::default()]);
}

/// A first token's file and its server's address are given together, or neither is: one alone is refused by the form, before the part is asked, with what to give.
///
/// Scenario: `org create acme` is run with `--first-token` and no `--server`, and with `--server` and no `--first-token`; and the program is asked whether it takes each, and the two together.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with a sentence that names the flag given and then the one that is not, both under `flags`, a fix that says to give both or neither, and `describe` alone to run next;
/// - the program takes neither, and takes the two together;
/// - the part is asked nothing.
#[test]
fn a_first_token_and_its_server_are_given_together_or_not_at_all() {
    let token = "--first-token token.toml";
    let server = "--server http://127.0.0.1:7171";

    for (flag, given, lacking) in [
        (token, "--first-token", "--server"),
        (server, "--server", "--first-token"),
    ] {
        let line = format!("{ACME} {flag}");
        let (exit, said, with) = answered(&line, Answers::Made);

        let refused = json!({
            "ok": false,
            "command": "firstorder org create",
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("This line gives `org create` `{given}` and no `{lacking}`, and it takes the two together or neither."),
                "retryable": false,
                "details": {"flags": [given, lacking]},
            },
            "fix": format!("Give `org create` both `{given}` and `{lacking}`, each with its value, or neither."),
            "next_actions": [describe_action()],
        });
        assert_eq!((exit, said), (2, refused), "{line}");
        assert!(!takes(&words(&line)), "{line}");
        assert_eq!(with, [], "{line}");
    }
    assert!(takes(&words(&format!("{ACME} {token} {server}"))));
}

/// A server's address that the command line could not call, or would call in the clear, is refused by the form, and nothing printed holds it; one of TLS is taken.
///
/// Scenario: `org create acme` is run with a first token and `--server` of an address of plain HTTP whose host is a name, of one of TLS with a path, and of one with no scheme; and the program is asked whether it takes one of TLS.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with `--server` under `argument` and how it is written, over TLS and at a loopback address, and no `args`;
/// - the part is asked nothing;
/// - the program takes the one of TLS.
#[test]
fn a_servers_address_that_no_call_could_take_is_refused() {
    let taken = format!("{ACME} --first-token token.toml --server https://db.example");
    assert!(takes(&words(&taken)));

    for server in [
        "http://db.example:7171",
        "https://db.example/acme",
        "db.example:7171",
    ] {
        let line = format!("{ACME} --first-token token.toml --server {server}");
        let (exit, said, with) = answered(&line, Answers::Made);

        assert_eq!(
            (exit, &said["error"]["details"]),
            (
                2,
                &json!({
                    "argument": "--server",
                    "written": "https://<host>[:<port>] or http://<loopback address>:<port>",
                })
            ),
            "{server}: {said}"
        );
        assert!(!said.to_string().contains("db.example"), "{said}");
        assert_eq!(with, [], "{server}");
    }
}

/// A folder that holds no policy is refused as `policy check` refuses it, before the part is asked, with the check of that folder to run next.
///
/// Scenario: `org create acme` is run with `--policy` and a folder that is not there.
///
/// Expected behavior:
/// - it is refused `bad_policy`, exit 6, and offers `policy check` of the folder alone;
/// - the part is asked nothing.
#[test]
fn a_folder_that_holds_no_policy_is_refused_before_anything_is_made() {
    let (exit, said, with) = answered(&format!("{ACME} --policy no-such-folder"), Answers::Made);

    assert_eq!(
        (exit, &said["error"]["code"]),
        (6, &json!("bad_policy")),
        "{said}"
    );
    assert_eq!(
        next_lines(&said),
        ["firstorder policy check no-such-folder"]
    );
    assert_eq!(with, []);
}

/// Where the line asks for a first token and it is not known whether the organisation was made, the first line offered is the one that says it, on the database that the line named, and never the same line again.
///
/// Scenario: `org create acme` is run with a first token, where the part answers that it does not know; once with the database that the environment names, once with `--database` too, and once with `--database-login token` after it.
///
/// Expected behavior:
/// - each is refused `answer_lost`, exits 4, and is not `retryable`;
/// - the first offers `org list` and then `describe`; the second offers `org list` with a placeholder for the database that its line gave, and then `describe`, and the third the same with its login too.
#[test]
fn a_making_that_is_not_known_offers_the_list_of_organisations_first() {
    let line = format!("{ACME} --first-token token.toml --server http://127.0.0.1:7171");

    for (more, list) in [
        ("", "firstorder org list"),
        (
            " --database postgresql://db.example/firstorder",
            "firstorder org list --database <database>",
        ),
        (
            " --database postgresql://db.example/firstorder --database-login token",
            "firstorder org list --database <database> --database-login token",
        ),
    ] {
        let (exit, said, _) = answered(&format!("{line}{more}"), Answers::Unknown);

        assert_eq!(
            (exit, &said["error"]["code"], &said["error"]["retryable"]),
            (4, &json!("answer_lost"), &json!(false)),
            "{said}"
        );
        assert_eq!(next_lines(&said), [list, "firstorder describe"]);
    }
}
