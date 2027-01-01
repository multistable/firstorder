// SPDX-License-Identifier: Apache-2.0
//! `org create`, run through the command line, where its unit ends otherwise than kept, or is given files that the command line would have refused: held here since no caller can show it, as the program cannot be handed a store whose unit's end the test chooses.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use access_application::{Bearer, Store as _, Token};
use access_ports::Found;
use board_infrastructure::PostgresStore;
use board_ports::{KeptPolicy, Store as _};
use cli::testing::{Named, answered_json, next_lines, program};
use cli::{
    AddressRead, Asked, DatabaseGiven, Granted, Inviting, KeptWith, ORG_CREATE, Operate, Program,
    Refused, Uncreated,
};
use pg::{Address, DatabaseRoles, TestDatabase};
use serde_json::{Value, json};
use wire::Credentials;
use wire::access::{Migrated, OrgCreated, OrgInvited, OrganisationId, Organisations};

use super::{created, made};
use crate::database::tests::opener;
use crate::handed::address;
use crate::lossy::{Ends, Lossy};
use crate::tables;

/// The address of the server that each line names.
const SERVER: &str = "http://127.0.0.1:7171";

/// The program's part of `org create` on a board's store whose unit ends as the test chooses, and with policy files of the test's own.
struct Ending {
    /// How the store ends the unit.
    ends: Ends,
    /// The policy files that the making is given, in the place of a folder's.
    files: Option<BTreeMap<String, String>>,
}

impl Operate for Ending {
    fn migrate(
        &self,
        _: &DatabaseGiven,
        _: Granted<'_>,
        _: &[Asked],
    ) -> Result<Migrated, Box<Refused>> {
        Err(Refused::bug("No test here migrates by the command."))
    }

    fn create(
        &self,
        database: &DatabaseGiven,
        asked: &Asked,
        with: &KeptWith,
    ) -> Result<OrgCreated, Uncreated> {
        let with = KeptWith {
            policy: self.files.clone(),
            first_token: with.first_token.clone(),
        };
        opener().on(database, ORG_CREATE.words, async |database, address| {
            let ends = self.ends;
            created(&database, address, asked, &with, |bound| Lossy {
                store: PostgresStore::new(bound),
                ends,
            })
            .await
        })
    }

    fn invite(&self, _: &DatabaseGiven, _: &Inviting) -> Result<OrgInvited, Box<Refused>> {
        Err(Refused::bug("No test here invites by the command."))
    }

    fn list(
        &self,
        _: &DatabaseGiven,
        _: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>> {
        Err(Refused::bug("No test here lists by the command."))
    }
}

/// What a test found once `org create acme` was run.
struct Ran {
    /// The status that it exits with.
    exit: u8,
    /// Its one line.
    said: Value,
    /// Where the first token was to go.
    path: String,
    /// The file's credentials, where it is left.
    file: Option<Credentials>,
    /// What the store finds of the file's token, where the file is left.
    found: Option<Found>,
    /// What the database keeps of `acme`.
    kept: Kept,
}

/// What a database keeps of `acme`, whole: an organisation that is not made leaves it as [`Kept::default`] is.
#[derive(Debug, Default, PartialEq)]
struct Kept {
    /// The id of each organisation that it lists.
    organisations: Vec<String>,
    /// How many lines `acme`'s log holds.
    lines: usize,
    /// Its last policy.
    policy: Option<KeptPolicy>,
}

/// What a line asks for beside the organisation and its first admin.
#[derive(Clone, Copy)]
enum Asks {
    /// A first token to a new file, with [`SERVER`].
    FirstToken,
    /// Nothing.
    Nothing,
}

/// Makes a database of the program's tables, which keeps no organisation, and returns it, with the address that a refusal shows of it.
async fn tabled() -> (TestDatabase, Address) {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[callers, platform])
        .await
        .unwrap();
    let shown = Address::read("postgresql://firstorder@localhost/firstorder").unwrap();
    tables::migrated(test.database(), TestDatabase::ROLES, &shown, "migrate")
        .await
        .ok()
        .unwrap();
    (test, shown)
}

/// Makes a database of the program's tables that keeps `acme`, whose first admin is Ada, and returns it, with the address that a refusal shows of it: what the tests of `org invite`'s unit and of `automation create`'s begin from.
pub(super) async fn acme_kept() -> (TestDatabase, Address) {
    let (test, shown) = tabled().await;
    let asked = Asked {
        id: "acme".parse().unwrap(),
        admin: "ada@example.com".parse().unwrap(),
    };
    let making = made(test.database(), &asked, &shown, "org create").await;
    making.ok().unwrap();
    (test, shown)
}

/// Runs `org create acme`, with Ada's address and what `asks` says, through the command line, on a database that is brought to the program's tables, named by the environment, where the board's store ends the unit as `ends` says and the making is given `files`; and returns what it found.
async fn ran(ends: Ends, asks: Asks, files: Option<BTreeMap<String, String>>) -> Ran {
    let (test, _) = tabled().await;
    let place = std::env::temp_dir().join(format!("firstorder-org-create-{}", test.name()));
    fs::create_dir_all(&place).unwrap();
    let path = place.join("credentials.toml");
    let database = Named {
        variable: Some(address(&test).into()),
        reading: AddressRead::Address,
    };
    let words = words(asks, &path);

    // The command starts a runtime of its own, which no thread of the test's may.
    let (exit, said) = tokio::task::spawn_blocking(move || {
        let ending = Ending { ends, files };
        let program = Program {
            database: &database,
            operate: &ending,
            ..program()
        };
        answered_json(&program, &words, std::io::empty()).unwrap()
    })
    .await
    .unwrap();

    let file = fs::read_to_string(&path)
        .ok()
        .map(|text| toml::from_str::<Credentials>(&text).unwrap());
    let bound = access_infrastructure::bound(test.database().clone(), &"acme".parse().unwrap());
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let found = match &file {
        Some(credentials) => {
            let token = Token::read(&credentials.token).unwrap();
            Some(access.token(&token.hash()).await.unwrap())
        }
        None => None,
    };
    let listed = access_infrastructure::organisations(test.database(), None, 10)
        .await
        .unwrap();
    let board = PostgresStore::new(bound);
    let (_, policy) = board.policy(board.begin().await.unwrap()).await.unwrap();
    let log = board.follow(None, 10.try_into().unwrap()).await.unwrap();
    fs::remove_dir_all(&place).unwrap();
    test.remove().await.unwrap();
    Ran {
        exit,
        said,
        path: path.to_str().unwrap().to_owned(),
        file,
        found,
        kept: Kept {
            organisations: listed.iter().map(|kept| kept.id.to_string()).collect(),
            lines: log.lines.len(),
            policy,
        },
    }
}

/// Returns the words of the line that [`ran`] runs, which asks for what `asks` says, a first token's file at `path`.
fn words(asks: Asks, path: &PathBuf) -> Vec<OsString> {
    let mut words: Vec<OsString> = ["org", "create", "acme", "--admin", "ada@example.com"]
        .map(OsString::from)
        .into();
    match asks {
        Asks::FirstToken => {
            words.extend(["--server", SERVER, "--first-token"].map(OsString::from));
            words.push(path.into());
        }
        Asks::Nothing => {}
    }
    words
}

/// A making whose answer was lost leaves the token's file, whether the database kept the organisation or not, since the program cannot tell; its refusal is not one to try again, says so, and offers first the line that tells which it was.
///
/// Scenario: `org create acme` is run through the command line with a first token, on a database that the environment names, where the board's store keeps the unit and then answers that the connection went; and again, on a database of its own, where the store drops the unit and answers the same.
///
/// Expected behavior:
/// - each exits 4, refused `answer_lost` and not `retryable`, saying that the making was sent and its answer lost, that the organisation and its token may both have been kept, or neither, that the file is left and that the same line is not worth running again, with the organisation and the file in its details;
/// - each fix says to run `org list` to its last page, and what each of its two answers means; and the first next action is `org list` on the same database, and `describe` the second;
/// - each file holds the server's address and a token, which the answer holds nowhere;
/// - the first database keeps the organisation with its two lines and its policy 1, and finds the token live, a laptop's; the second keeps nothing, and does not know the token.
#[tokio::test]
async fn a_making_whose_answer_was_lost_leaves_its_file_and_offers_the_list() {
    let (kept, dropped) = tokio::join!(
        ran(Ends::KeptThenLost, Asks::FirstToken, None),
        ran(Ends::DroppedThenLost, Asks::FirstToken, None)
    );

    for ran in [&kept, &dropped] {
        let (said, path) = (&ran.said, &ran.path);
        let error = &said["error"];
        assert_eq!(
            (ran.exit, &error["code"], &error["retryable"]),
            (4, &json!("answer_lost"), &json!(false)),
            "{said}"
        );
        let message = error["message"].as_str().unwrap();
        let sent = "The making of the organisation `acme` was sent to the database at `";
        assert!(message.starts_with(sent), "{message}");
        let told = format!(
            "`, and its answer was lost: the organisation and its first admin's token may both have been kept, or neither, and which it was is not known. The file `{path}`, which holds that token, is left. The same line is not worth running again as it is: that file exists now, and a first token goes to a new file alone."
        );
        assert!(message.ends_with(&told), "{message}");
        assert_eq!(
            [&error["details"]["organisation"], &error["details"]["file"]],
            [&json!("acme"), &json!(path)]
        );
        assert_eq!(
            said["fix"],
            format!(
                "Run `org list` on the same database, to its last page: where it lists `acme`, the organisation is made, and the token in `{path}` is its first admin's; where it does not, nothing was kept, so remove that file and run `org create` again."
            )
        );
        assert_eq!(
            next_lines(said),
            ["firstorder org list", "firstorder describe"]
        );
        let credentials = ran.file.as_ref().unwrap();
        assert_eq!(credentials.url, SERVER);
        assert!(
            !said.to_string().contains(&credentials.token),
            "the answer holds the token"
        );
    }
    assert_eq!(kept.kept.organisations, ["acme"]);
    let policy = kept.kept.policy.map(|policy| policy.number.get().get());
    assert_eq!((kept.kept.lines, policy), (2, Some(1)));
    assert!(matches!(kept.found, Some(Found::Live(Bearer::Laptop(_)))));
    assert_eq!(dropped.kept, Kept::default());
    assert_eq!(dropped.found, Some(Found::NotKept));
}

/// A making whose answer was lost, by a line that asked for no first token, is one to try again: no file stands in the way of the same line, which finds the organisation kept, or makes it.
///
/// Scenario: `org create acme` is run through the command line with no first token, on a database that the environment names, where the board's store keeps the unit and then answers that the connection went; and again, on a database of its own, where the store drops the unit and answers the same.
///
/// Expected behavior:
/// - each exits 7, refused `away` for the reason `making_lost` and `retryable`, saying that the making was sent and its answer lost, with the database and the organisation in its details;
/// - each fix says to run `org create` again, and what it then does; and each offers the same line first, and then `describe`;
/// - no file is left;
/// - the first database keeps the organisation, and the second keeps nothing.
#[tokio::test]
async fn a_lost_making_that_asked_for_no_token_is_away_and_offers_the_same_line() {
    let (kept, dropped) = tokio::join!(
        ran(Ends::KeptThenLost, Asks::Nothing, None),
        ran(Ends::DroppedThenLost, Asks::Nothing, None)
    );

    for ran in [&kept, &dropped] {
        let said = &ran.said;
        let error = &said["error"];
        assert_eq!(
            (ran.exit, &error["code"], &error["retryable"]),
            (7, &json!("away"), &json!(true)),
            "{said}"
        );
        let database = error["details"]["database"].as_str().unwrap();
        assert_eq!(
            (&error["reason"], &error["message"], &error["details"]),
            (
                &json!("making_lost"),
                &json!(format!(
                    "The making of the organisation `acme` was sent to the database at `{database}`, and its answer was lost, so it is not known whether it was kept."
                )),
                &json!({ "database": database, "organisation": "acme" })
            )
        );
        assert_eq!(
            said["fix"],
            "Run `org create` again once this machine reaches the database: it makes the organisation where nothing was kept, and else finds it there, which `org create` says as `already_exists`."
        );
        assert_eq!(
            next_lines(said),
            [
                "firstorder org create acme --admin ada@example.com",
                "firstorder describe"
            ]
        );
        assert_eq!(ran.file, None);
    }
    assert_eq!(kept.kept.organisations, ["acme"]);
    assert_eq!(dropped.kept, Kept::default());
}

/// A making that the database refused to keep leaves no file, since it is known that nothing was kept.
///
/// Scenario: `org create acme` is run through the command line with a first token, where the board's store drops the unit and answers that the database refused to keep it.
///
/// Expected behavior:
/// - it is refused `bug`, naming the organisation's making;
/// - no file is left, and the database keeps nothing of `acme`.
#[tokio::test]
async fn a_making_that_the_store_refused_to_keep_leaves_no_file() {
    let ran = ran(Ends::Refused, Asks::FirstToken, None).await;

    let error = &ran.said["error"];
    assert_eq!(error["code"], "bug", "{}", ran.said);
    let message = error["message"].as_str().unwrap();
    assert!(message.contains("The organisation's making"), "{message}");
    assert_eq!((ran.file, ran.kept), (None, Kept::default()));
}

/// Policy files that the board does not keep make no organisation: the unit that would make it keeps them too, or keeps nothing.
///
/// Scenario: `org create acme` is run through the command line with a first token, where the making is given, past the command line's own reading of a folder, a `board.toml` that is no TOML.
///
/// Expected behavior:
/// - it is refused `bug`, naming the organisation's making;
/// - no file is left, and the database keeps nothing of `acme`: no organisation, no line, and no policy, the default among them.
#[tokio::test]
async fn files_that_the_board_does_not_keep_make_no_organisation() {
    let files = BTreeMap::from([("board.toml".to_owned(), "[[board]\n".to_owned())]);
    let ran = ran(Ends::KeptThenLost, Asks::FirstToken, Some(files)).await;

    let error = &ran.said["error"];
    assert_eq!(error["code"], "bug", "{}", ran.said);
    let message = error["message"].as_str().unwrap();
    assert!(message.contains("The organisation's making"), "{message}");
    assert_eq!((ran.file, ran.kept), (None, Kept::default()));
}

/// Two first tokens drawn differ, since each is drawn from the system's randomness: a token of the same text for every program would sign in whoever read the code.
///
/// Scenario: `org create acme` is run twice through the command line with a first token, each on a database of its own, where the board's store keeps the unit and then answers that the connection went, so that each file is left.
///
/// Expected behavior:
/// - both files are left, each with a token of the type `laptop` and of the organisation `acme`;
/// - the two tokens differ.
#[tokio::test]
async fn two_first_tokens_drawn_differ() {
    let (first, second) = tokio::join!(
        ran(Ends::KeptThenLost, Asks::FirstToken, None),
        ran(Ends::KeptThenLost, Asks::FirstToken, None)
    );

    let tokens = [first, second].map(|ran| ran.file.unwrap().token);
    for token in &tokens {
        assert!(
            token.starts_with("fo_laptop_acme_"),
            "a laptop's token of the organisation that the line makes"
        );
    }
    let [first, second] = tokens;
    assert_ne!(first, second, "two tokens drawn are the same");
}
