// SPDX-License-Identifier: Apache-2.0
//! The forge that the program composes for `dev read`, asked as the program asks it, by what asks a stand-in in memory: a test reaches the client through the host here, and never the real forge, whatever it gets wrong.

use std::ffi::OsString;

use cli::DevRead;
use outward::{Does, NoRoots, Outward, TestServer};
use serde_json::json;
use tokio::runtime::Runtime;
use wire::Code;
use wire::landing::{Account, ForgeFailure, PullFound, PullRef, PullState};

use super::OnGitHub;
use crate::refused::parts;

/// The one check of an answer against its committed schema, which the built program's tests make: one file, which both reach.
#[path = "../../tests/shared/schema.rs"]
pub(super) mod schema;

/// The address of the stand-in, which answers whatever the address.
pub(super) const GITHUB: &str = "http://127.0.0.1";

/// Returns a stand-in in memory for GitHub, which answers the first question with the pull that it [`held`] and a second 404, with the runtime that it runs on, so that the test has none around it, and what asks it.
fn stand_in() -> (Runtime, TestServer, Outward) {
    let missing = json!({"message": "Not Found"});
    let does = [("200 OK", held()), ("404 Not Found", missing)].map(|(status, body)| {
        let body = body.to_string();
        let length = body.len();
        let answer = format!("HTTP/1.1 {status}\r\ncontent-length: {length}\r\n\r\n{body}");
        Does::Answers(answer.into())
    });
    let runtime = Runtime::new().unwrap();
    let started = runtime.block_on(async { TestServer::start(does.into(), None) });
    let (server, outward) = started.unwrap();
    (runtime, server, outward)
}

/// GitHub's answer for the first pull of `multistable/firstorder`: an open pull, no draft, from a branch of its own repository, by a person, with a line of text.
fn held() -> serde_json::Value {
    json!({
        "state": "open",
        "merged": false,
        "merge_commit_sha": null,
        "draft": false,
        "head": {"ref": "mend-reminder", "sha": "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391", "repo": {"id": 7}},
        "base": {"repo": {"id": 7}},
        "user": {"login": "octo", "type": "User"},
        "body": "Card: FO-21"
    })
}

/// Returns the pull `text` names.
fn pull(text: &str) -> PullRef {
    text.parse().unwrap()
}

/// The forge that the program composes is made and asked within the runtime that it starts itself, so that a caller with no runtime of its own gets each pull's answer.
///
/// Scenario: a plain test, with no runtime around it, asks the composed forge, by no account, for `multistable/firstorder#1`, which the stand-in answers with the open pull, and `multistable/firstorder#2`, which it answers 404.
///
/// Expected behavior:
/// - the first is found, open, as the stand-in wrote it, and the second is missing;
/// - the stand-in was asked once for each, in the order named.
#[test]
fn the_composed_forge_answers_a_caller_with_no_runtime_of_its_own() {
    let (_runtime, mut server, outward) = stand_in();
    let forge = OnGitHub {
        address: GITHUB,
        token: None,
        outward: &|| Ok(outward.clone()),
    };
    let pulls = [
        pull("multistable/firstorder#1"),
        pull("multistable/firstorder#2"),
    ];

    let answers = forge.read(&pulls).unwrap();

    let found = PullFound {
        pull: pulls[0].clone(),
        state: PullState::Open,
        draft: false,
        latest: "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".parse().unwrap(),
        branch: "mend-reminder".parse().unwrap(),
        fork: false,
        author: Account::Person("octo".parse().unwrap()),
        text: "Card: FO-21".to_owned(),
    };
    assert_eq!(answers, [Ok(found), Err(ForgeFailure::Missing)]);
    let asked: Vec<String> = server
        .heard()
        .iter()
        .map(|question| question.split(' ').nth(1).unwrap().to_owned())
        .collect();
    assert_eq!(
        asked,
        [
            "/repos/multistable/firstorder/pulls/1",
            "/repos/multistable/firstorder/pulls/2"
        ]
    );
}

/// A machine with no roots of trust, and an address that may not be asked, are each a `bug` that says which of the two it is, and the forge is not asked.
///
/// Scenario: the composed forge is asked for a pull where no client can be made, since the machine has no roots of trust; and then where one can, at a name that is asked in the clear.
///
/// Expected behavior:
/// - the first is refused `bug`, says that the machine has no roots of trust, and its fix is to give it those that its system keeps;
/// - the second is refused `bug`, and says which addresses may be asked;
/// - the stand-in was asked nothing.
#[test]
fn a_forge_that_cannot_be_made_is_refused_by_why() {
    let (_runtime, mut server, outward) = stand_in();
    let refused = |address: &str, outward: &dyn Fn() -> Result<Outward, NoRoots>| {
        let forge = OnGitHub {
            address,
            token: None,
            outward,
        };
        let unasked = forge.read(&[pull("multistable/firstorder#1")]);
        parts(&unasked.unwrap_err())
    };

    let (code, message, fix, _) = refused(GITHUB, &|| Err(NoRoots));
    let in_the_clear = refused("http://forge.example", &|| Ok(outward.clone()));

    assert_eq!(code, Code::Bug);
    assert_eq!(
        message,
        "GitHub's client could not be made: this machine has no roots of trust that can be read."
    );
    assert_eq!(
        fix,
        "Give the machine the roots of trust that its system keeps, and run it again."
    );
    assert_eq!(in_the_clear.0, Code::Bug);
    assert_eq!(
        in_the_clear.1,
        "GitHub's client could not be made: its address is none of https, nor of http at a loopback address, written as an address, or it names a user."
    );
    assert_eq!(server.heard(), Vec::<String>::new());
}

/// Returns the code and the message of the refusal with which the composed forge, over a fresh stand-in, refuses to ask for a pull as the account whose token is `token`, and the questions that the stand-in was asked.
fn refused(token: OsString) -> (String, String, Vec<String>) {
    let (_runtime, mut server, outward) = stand_in();
    let forge = OnGitHub {
        address: GITHUB,
        token: Some(token),
        outward: &|| Ok(outward.clone()),
    };

    let unasked = forge.read(&[pull("multistable/firstorder#1")]).unwrap_err();

    let refusal = serde_json::to_value(&unasked.refusal).unwrap();
    (
        refusal["code"].as_str().unwrap().to_owned(),
        refusal["message"].as_str().unwrap().to_owned(),
        server.heard(),
    )
}

/// A token that is no UTF-8 text is refused `usage`, and the forge is not asked.
///
/// Scenario: the composed forge, over the stand-in, is given the token of the one byte `0xff`, and asked for a pull.
///
/// Expected behavior:
/// - it is refused `usage`, with a message that names `FIRSTORDER_FORGE_TOKEN`;
/// - the stand-in was asked nothing.
#[test]
fn a_token_that_is_no_text_is_refused_before_the_forge_is_asked() {
    use std::os::unix::ffi::OsStringExt;

    let (code, message, asked) = refused(OsString::from_vec(vec![0xff]));

    assert_eq!(code, "usage");
    assert!(message.contains("FIRSTORDER_FORGE_TOKEN"), "{message}");
    assert_eq!(asked, Vec::<String>::new());
}

/// A token that holds a character that no header may hold is refused `usage`, and the forge is not asked.
///
/// Scenario: the composed forge, over the stand-in, is given a made-up token followed by a carriage return, as a file saved with CR LF line ends gives it, and asked for a pull.
///
/// Expected behavior:
/// - it is refused `usage`, with a message that names `FIRSTORDER_FORGE_TOKEN` and holds nothing of the token;
/// - the stand-in was asked nothing.
#[test]
fn a_token_that_no_header_can_carry_is_refused_before_the_forge_is_asked() {
    let (code, message, asked) = refused(OsString::from("made-up-token-0000\r"));

    assert_eq!(code, "usage");
    assert!(message.contains("FIRSTORDER_FORGE_TOKEN"), "{message}");
    assert!(!message.contains("made-up"), "{message}");
    assert_eq!(asked, Vec::<String>::new());
}

/// The program's refusal of a pull that it could not ask for, with the pull under `args`, is one that the committed contract of `dev read` admits.
///
/// Scenario: the commands, composed as the program composes them, with the forge over the stand-in and the token of the one byte `0xff`, answer `dev read multistable/firstorder#1`.
///
/// Expected behavior:
/// - exit 2, refused `usage`, with the pull under `args`, as `pulls`;
/// - the committed schema of `dev read` admits the line;
/// - the stand-in was asked nothing.
#[test]
fn a_refusal_that_carries_its_pulls_is_one_that_the_contract_admits() {
    use std::os::unix::ffi::OsStringExt;

    let (_runtime, mut forge, outward) = stand_in();
    let server = crate::serve::Server {
        forge: OnGitHub {
            address: GITHUB,
            token: Some(OsString::from_vec(vec![0xff])),
            outward: &|| Ok(outward.clone()),
        },
        opener: crate::database::tests::opener(),
        settings: crate::serve::SETTINGS,
    };
    let transport = client::Http::new(
        client::found(None, None, || client::Filed::Missing(None)),
        client::CALL,
    );
    let database = crate::database::Reader {
        variable: None,
        beside: None,
    };
    let machine = crate::up::Machine {
        server: &server,
        folder: std::path::PathBuf::new(),
        users: [None, None],
        credentials: None,
        homes: crate::up::Homes::default(),
        starts: &crate::up::start,
        output: crate::up::Output::Elsewhere,
    };
    let pool = crate::pool::run::Pool {
        url: None,
        now: || jiff::Timestamp::UNIX_EPOCH.into(),
    };
    let program = crate::program(&database, &machine, &pool, &transport);
    let words = ["dev", "read", "multistable/firstorder#1"].map(OsString::from);
    let mut output = Vec::new();

    let exit = cli::run(&program, &words, std::io::empty(), &mut output).unwrap();

    let answer: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!((exit, &answer["error"]["code"]), (2, &json!("usage")));
    assert_eq!(
        answer["args"],
        json!({"pulls": ["multistable/firstorder#1"]})
    );
    assert!(
        schema::admitted(
            include_str!("../../../../../contracts/dev-read.json"),
            &answer
        ),
        "{answer}"
    );
    assert_eq!(forge.heard(), Vec::<String>::new());
}
