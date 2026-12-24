// SPDX-License-Identifier: Apache-2.0
//! The forge that the program composes for `dev read`, asked as the program asks it, at a stand-in's address: a test reaches the client through the host here, and never the real forge, whatever it gets wrong.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use cli::DevRead;
use serde_json::json;
use wire::landing::{Account, ForgeFailure, PullFound, PullRef, PullState};

use super::OnGitHub;

/// The pull that the stand-in holds: the first of its repository, open.
const HELD: &str = "/repos/multistable/firstorder/pulls/1";

/// A stand-in for GitHub's REST API, served on a thread of its own: it holds [`HELD`], answers 404 for any other pull, and keeps the path of each question, in order.
struct StandIn {
    /// Its address.
    address: String,
    /// The path of each question that it was asked.
    asked: Arc<Mutex<Vec<String>>>,
}

impl StandIn {
    /// Starts the stand-in on a port of the loopback that the system chooses.
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&asked);
        std::thread::spawn(move || {
            for connection in listener.incoming() {
                answer(connection.unwrap(), &kept);
            }
        });
        Self { address, asked }
    }

    /// Returns the paths that it was asked, in order.
    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

/// Answers each question of `connection` until its client closes it, and keeps each path in `asked`.
fn answer(mut connection: TcpStream, asked: &Mutex<Vec<String>>) {
    let mut taken = Vec::new();
    let mut part = [0_u8; 4096];
    loop {
        let Some(end) = taken.windows(4).position(|four| four == b"\r\n\r\n") else {
            match connection.read(&mut part) {
                Ok(0) | Err(_) => return,
                Ok(read) => taken.extend_from_slice(part.get(..read).unwrap()),
            }
            continue;
        };
        let question = String::from_utf8_lossy(taken.get(..end).unwrap()).into_owned();
        taken.drain(..end + 4);
        let path = question.split(' ').nth(1).unwrap_or_default().to_owned();
        let (status, body) = if path == HELD {
            ("200 OK", held().to_string())
        } else {
            ("404 Not Found", json!({"message": "Not Found"}).to_string())
        };
        asked.lock().unwrap().push(path);
        let written = format!(
            "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        );
        if connection.write_all(written.as_bytes()).is_err() {
            return;
        }
    }
}

/// GitHub's answer for [`HELD`]: an open pull, no draft, from a branch of its own repository, by a person, with a line of text.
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
/// Scenario: a plain test, with no runtime around it, asks the composed forge, by no account, at the stand-in's address, for `multistable/firstorder#1`, which it holds, and `multistable/firstorder#2`, which it does not.
///
/// Expected behavior:
/// - the first is found, open, as the stand-in wrote it, and the second is missing;
/// - the stand-in was asked once for each, in the order named.
#[test]
fn the_composed_forge_answers_a_caller_with_no_runtime_of_its_own() {
    let stand_in = StandIn::start();
    let forge = OnGitHub {
        address: &stand_in.address,
        token: None,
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
    assert_eq!(
        stand_in.asked(),
        [HELD, "/repos/multistable/firstorder/pulls/2"]
    );
}

/// Returns the code and the message of the refusal with which the composed forge, at a fresh stand-in's address, refuses to ask for a pull as the account whose token is `token`, and the questions that the stand-in was asked.
fn refused(token: OsString) -> (String, String, Vec<String>) {
    let stand_in = StandIn::start();
    let forge = OnGitHub {
        address: &stand_in.address,
        token: Some(token),
    };

    let unasked = forge.read(&[pull("multistable/firstorder#1")]).unwrap_err();

    let refusal = serde_json::to_value(&unasked.refusal).unwrap();
    (
        refusal["code"].as_str().unwrap().to_owned(),
        refusal["message"].as_str().unwrap().to_owned(),
        stand_in.asked(),
    )
}

/// A token that is no UTF-8 text is refused `usage`, and the forge is not asked.
///
/// Scenario: the composed forge, at the stand-in's address, is given the token of the one byte `0xff`, and asked for a pull.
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
/// Scenario: the composed forge, at the stand-in's address, is given a made-up token followed by a carriage return, as a file saved with CR LF line ends gives it, and asked for a pull.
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
/// Scenario: the commands, composed as the program composes them, with the forge at the stand-in's address and the token of the one byte `0xff`, answer `dev read multistable/firstorder#1`.
///
/// Expected behavior:
/// - exit 2, refused `usage`, with the pull under `args`, as `pulls`;
/// - the committed schema of `dev read` admits the line;
/// - the stand-in was asked nothing.
#[test]
fn a_refusal_that_carries_its_pulls_is_one_that_the_contract_admits() {
    use std::os::unix::ffi::OsStringExt;

    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../contracts/dev-read.json")).unwrap();
    let stand_in = StandIn::start();
    let server = crate::serve::Server {
        variable: None,
        forge: OnGitHub {
            address: &stand_in.address,
            token: Some(OsString::from_vec(vec![0xff])),
        },
        settings: crate::serve::SETTINGS,
        errors: |_| {},
    };
    let program = cli::Program {
        version: "1.2.3",
        rules: &crate::cases::Recorded,
        judgements: &crate::policy::Contexts,
        serve: &server,
        dev_read: &server.forge,
        doctor_replay: &crate::doctor::Doctor {
            timeouts: crate::serve::SETTINGS.timeouts,
        },
        transport: &client::Http::new(
            client::found(None, None, || client::Filed::Missing(None)),
            client::CALL,
        ),
        keys: &crate::card::Fresh,
    };
    let words = ["dev", "read", "multistable/firstorder#1"].map(OsString::from);
    let mut output = Vec::new();

    let exit = cli::run(&program, &words, std::io::empty(), &mut output).unwrap();

    let answer: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!((exit, &answer["error"]["code"]), (2, &json!("usage")));
    assert_eq!(
        answer["args"],
        json!({"pulls": ["multistable/firstorder#1"]})
    );
    let shared: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../contracts/refusal.json")).unwrap();
    let registry = jsonschema::Registry::new()
        .add(
            "json-schema:///refusal.json",
            jsonschema::Resource::from_contents(shared),
        )
        .unwrap()
        .prepare()
        .unwrap();
    let validator = jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .unwrap();
    assert!(validator.is_valid(&answer), "{answer}");
    assert_eq!(stand_in.asked(), Vec::<String>::new());
}
