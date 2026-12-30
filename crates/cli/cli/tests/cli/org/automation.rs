// SPDX-License-Identifier: Apache-2.0
//! `automation create` as the command line reads its words: what it hands the part that makes the automation, the lines that it refuses before that part is asked, and what it offers where the part refuses. The making itself is held by the built program's tests, in `crates/hosts/firstorder/`, which reach a database.

use std::cell::RefCell;

use firstorder_cli::testing::{
    NoOperate, answered_json, describe_action, next_lines, program, words,
};
use firstorder_cli::{
    Asked, Automating, DatabaseGiven, FirstToken, Granted, Inviting, KeptWith, Operate, Program,
    Refused, Uncreated,
};
use serde_json::{Value, json};
use wire::access::{
    AutomationMade, Migrated, OrgCreated, OrgInvited, OrganisationId, Organisations,
};
use wire::{Code, Sample};

/// The words that make the automation `deploys` of `acme`, with its first token to the file `token` and its server's address.
const DEPLOYS: &str =
    "automation create acme deploys --first-token token --server http://127.0.0.1:7171/";

/// A part that notes which automations it was asked to make, on which database, and answers that it made one, or, where `refuses` gives a code, refuses with it.
#[derive(Default)]
struct Notes {
    /// What it was asked, in order.
    asked: RefCell<Vec<(String, Automating)>>,
    /// The code that it refuses with, where it does.
    refuses: Option<Code>,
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
        database: &DatabaseGiven,
        asked: &Asked,
        with: &KeptWith,
    ) -> Result<OrgCreated, Uncreated> {
        NoOperate.create(database, asked, with)
    }

    fn invite(
        &self,
        database: &DatabaseGiven,
        inviting: &Inviting,
    ) -> Result<OrgInvited, Box<Refused>> {
        NoOperate.invite(database, inviting)
    }

    fn automate(
        &self,
        database: &DatabaseGiven,
        automating: &Automating,
    ) -> Result<AutomationMade, Box<Refused>> {
        let asked = (database.address.clone(), automating.clone());
        self.asked.borrow_mut().push(asked);
        match self.refuses {
            Some(code) => Err(Refused::new(code, "It is not made.", "Look at it.")),
            None => Ok(AutomationMade::sample()),
        }
    }

    fn list(
        &self,
        database: &DatabaseGiven,
        after: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>> {
        NoOperate.list(database, after)
    }
}

/// Runs the words of `line`, parted by a space, with `--database` and its address after them and `notes` as the part that works, and returns the exit status and the one line printed, read as JSON.
fn answered(line: &str, notes: &Notes) -> (u8, Value) {
    let program = Program {
        operate: notes,
        ..program()
    };
    let line = format!("{line} --database postgresql://db.example/firstorder");
    answered_json(&program, &words(&line), std::io::empty()).unwrap()
}

/// `automation create` hands the part the organisation, the automation's id, the new file of its token and the server's address, and answers the automation that the part made.
///
/// Scenario: `automation create` is run for `deploys` of `acme`, with a file, and with an address of the server that ends in `/`.
///
/// Expected behavior:
/// - it exits 0, and answers the organisation, the id and the actor that the part gave, and nothing else, with nothing to run next;
/// - its arguments give all but the database, as they were typed;
/// - the part was asked once, on that database, with the address with no `/` after it.
#[test]
fn automation_create_hands_on_what_its_line_asks() {
    let notes = Notes::default();

    let (exit, said) = answered(DEPLOYS, &notes);

    assert_eq!(
        (exit, &said),
        (
            0,
            &json!({
                "ok": true,
                "command": "firstorder automation create",
                "args": {
                    "org": "acme",
                    "id": "deploys",
                    "first_token": "token",
                    "server": "http://127.0.0.1:7171/",
                },
                "result": {
                    "organisation": "acme",
                    "id": "deploys",
                    "actor": "00000000-0000-0000-0000-000000000003",
                },
                "next_actions": [],
            })
        )
    );
    let automating = Automating {
        organisation: "acme".parse().unwrap(),
        id: "deploys".parse().unwrap(),
        first_token: FirstToken {
            file: "token".into(),
            server: "http://127.0.0.1:7171".to_owned(),
        },
    };
    let database = "postgresql://db.example/firstorder".to_owned();
    assert_eq!(notes.asked.into_inner(), [(database, automating)]);
}

/// A line whose organisation, automation or server is not written as one, or that names no file for the token, no server or no automation, is refused before the part is asked.
///
/// Scenario: `automation create` is run with the organisation `Acme`; with the id `deploys-`; with a server's address of plain HTTP whose host is a name; with no `--first-token`; with no `--server`; and with one word by place.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with the fact of what is wrong, and offers `describe` alone;
/// - the part is asked nothing.
#[test]
fn a_line_that_is_not_written_as_it_must_be_makes_no_automation() {
    let notes = Notes::default();
    let (token, server) = ("--first-token token", "--server http://127.0.0.1:7171");
    let named = "http://db.example:7171";

    for (line, key, what) in [
        (
            format!("Acme deploys {token} {server}"),
            "argument",
            json!("org"),
        ),
        (
            format!("acme deploys- {token} {server}"),
            "argument",
            json!("id"),
        ),
        (
            format!("acme deploys {token} --server {named}"),
            "argument",
            json!("--server"),
        ),
        (
            format!("acme deploys {server}"),
            "flag",
            json!("--first-token"),
        ),
        (format!("acme deploys {token}"), "flag", json!("--server")),
        (format!("acme {token} {server}"), "places", json!(1)),
    ] {
        let (exit, said) = answered(&format!("automation create {line}"), &notes);

        assert_eq!(
            (exit, &said["error"]["code"], &said["error"]["details"][key]),
            (2, &json!("usage"), &what),
            "{line}: {said}"
        );
        assert_eq!(said["next_actions"], json!([describe_action()]), "{line}");
    }
    assert!(notes.asked.borrow().is_empty());
}

/// Where the part refuses, the same line is offered again only where running it as it is may make the automation, and so not where the answer was lost, whose fix alone says what the same line then tells.
///
/// Scenario: `automation create` is run where the part refuses with `busy`, with `away`, with `answer_lost`, with `already_exists` and with `no_organisation`.
///
/// Expected behavior:
/// - the first two offer the same line, with a placeholder for the database, and then `describe`; each other offers `describe` alone;
/// - each gives the part's own fix.
#[test]
fn the_same_line_is_offered_again_only_where_it_may_make_the_automation() {
    let again = "firstorder automation create acme deploys --first-token token --server http://127.0.0.1:7171/ --database <database>";
    let describe = "firstorder describe";

    for (code, offered) in [
        (Code::Busy, vec![again, describe]),
        (Code::Away, vec![again, describe]),
        (Code::AnswerLost, vec![describe]),
        (Code::AlreadyExists, vec![describe]),
        (Code::NoOrganisation, vec![describe]),
    ] {
        let notes = Notes {
            refuses: Some(code),
            ..Notes::default()
        };
        let (_, said) = answered(DEPLOYS, &notes);

        assert_eq!(said["error"]["code"], json!(code), "{said}");
        assert_eq!(next_lines(&said), offered, "{said}");
        assert_eq!(said["fix"], "Look at it.", "{said}");
    }
}
