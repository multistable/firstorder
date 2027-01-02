// SPDX-License-Identifier: Apache-2.0
//! `dev guards` as the program composes it, from its line to its line, over a stand-in for the forge in memory: a test reaches the client through the host here, and never the real forge, whatever it gets wrong.

use std::ffi::OsString;

use outward::{Does, Outward, TestServer};
use serde_json::{Value, json};
use tokio::runtime::Runtime;

use crate::read::OnGitHub;
use crate::read::tests::{GITHUB, schema};

/// The made-up token that the program's environment gives.
const TOKEN: &str = "made-up-token-0000";

/// Returns what the stand-in answers with `status` and `body`.
fn says(status: &str, body: &Value) -> Does {
    let body = body.to_string();
    let length = body.len();
    let answer = format!("HTTP/1.1 {status}\r\ncontent-length: {length}\r\n\r\n{body}");
    Does::Answers(answer.into())
}

/// Returns a stand-in in memory for GitHub that does each of `does`, in order, with the runtime that it runs on, so that the test has none around it, and what asks it.
fn stand_in(does: Vec<Does>) -> (Runtime, TestServer, Outward) {
    let runtime = Runtime::new().unwrap();
    let started = runtime.block_on(async { TestServer::start(does, None) });
    let (server, outward) = started.unwrap();
    (runtime, server, outward)
}

/// Runs the program's line of `words`, its forge over `outward` and asked with `token`, and returns its exit status and the line that it printed.
fn run(words: &[&str], token: &str, outward: &Outward) -> (u8, String) {
    let server = crate::serve::Server {
        forge: OnGitHub {
            address: GITHUB,
            token: Some(OsString::from(token)),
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
    let words: Vec<OsString> = words.iter().map(OsString::from).collect();
    let mut output = Vec::new();
    let exit = cli::run(&program, &words, std::io::empty(), &mut output).unwrap();
    (exit, String::from_utf8(output).unwrap())
}

/// Returns the line `line` as JSON, which the committed contract of `dev guards` admits.
fn admitted(line: &str) -> Value {
    let answer = serde_json::from_str(line).unwrap();
    let contract = include_str!("../../../../../../contracts/dev-guards.json");
    assert!(schema::admitted(contract, &answer), "{answer}");
    answer
}

/// The program tells what guards each repository named, by the token of its environment, which it gives to the forge and writes in no line.
///
/// Scenario: a plain test, with no runtime around it, runs `dev guards acme/gone acme/core` with a made-up token. The stand-in answers that it has no `acme/gone`; and of `acme/core` a default branch that nothing protects, no rule, and no folder of workflows.
///
/// Expected behavior:
/// - exit 0, with a line that the committed contract admits: `acme/gone` at `not_known`, and `acme/core` by a warning of its branch and by an `ok` of its workflows;
/// - the stand-in was asked for the one and then for the four things of the other, each with the token;
/// - the line holds nothing of the token.
#[test]
fn the_program_tells_what_guards_each_repository_and_writes_no_token() {
    let commit = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let missing = json!({"message": "Not Found"});
    let (_runtime, mut server, outward) = stand_in(vec![
        says("404 Not Found", &missing),
        says("200 OK", &json!({"default_branch": "main"})),
        says(
            "200 OK",
            &json!({"commit": {"sha": commit}, "protected": false}),
        ),
        says("200 OK", &json!([])),
        says("404 Not Found", &missing),
    ]);

    let (exit, line) = run(
        &["dev", "guards", "acme/gone", "acme/core"],
        TOKEN,
        &outward,
    );

    assert_eq!(exit, 0, "{line}");
    assert!(!line.contains("made-up"), "{line}");
    let answer = admitted(&line);
    let told = answer["result"]["repositories"].as_array().unwrap();
    let levels: Vec<Vec<&str>> = told
        .iter()
        .map(|told| {
            let lines = told["lines"].as_array().unwrap();
            let levels = lines.iter().map(|line| line["level"].as_str().unwrap());
            levels.collect()
        })
        .collect();
    assert_eq!(levels, [vec!["not_known"], vec!["warn", "ok"]]);
    let heard = server.heard();
    let asked: Vec<&str> = heard
        .iter()
        .map(|question| question.split(' ').nth(1).unwrap())
        .collect();
    assert_eq!(
        asked,
        [
            "/repos/acme/gone",
            "/repos/acme/core",
            "/repos/acme/core/branches/main",
            "/repos/acme/core/rules/branches/main?per_page=100",
            "/repos/acme/core/contents/.github/workflows?ref=4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        ]
    );
    assert!(heard.iter().all(|question| question.contains(TOKEN)));
}

/// With no token the forge answers for no account, so that who may bypass the rules is told as not known, and never as well, with the variable to set.
///
/// Scenario: the program runs `dev guards acme/core` with an empty token, which is taken for none. The stand-in answers with a default branch that no older protection guards, one rule, which asks for an approval of an owner of the code and takes it back at a later push, an owners file that gives every path one, and no folder of workflows.
///
/// Expected behavior:
/// - exit 0, with a line that the committed contract admits: of the branch, the one line that who may bypass its rules is not known, whose mend names the variable that the program reads;
/// - the stand-in was asked with no token, and for no ruleset.
#[test]
fn with_no_token_the_program_does_not_tell_that_all_is_well() {
    let commit = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let asks = json!({
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": true,
        "require_last_push_approval": false,
        "required_approving_review_count": 1,
    });
    let rules = json!([{"type": "pull_request", "ruleset_id": 42, "parameters": asks}]);
    let owners = "* @acme/core";
    let length = owners.len();
    let owners = format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\n\r\n{owners}");
    let (_runtime, mut server, outward) = stand_in(vec![
        says("200 OK", &json!({"default_branch": "main"})),
        says(
            "200 OK",
            &json!({"commit": {"sha": commit}, "protected": false}),
        ),
        says("200 OK", &rules),
        Does::Answers(owners.into()),
        says("404 Not Found", &json!({"message": "Not Found"})),
    ]);

    let (exit, line) = run(&["dev", "guards", "acme/core"], "", &outward);

    assert_eq!(exit, 0, "{line}");
    let answer = admitted(&line);
    let told = answer["result"]["repositories"][0]["lines"]
        .as_array()
        .unwrap();
    assert_eq!(told.len(), 2, "{line}");
    assert_eq!(told[0]["level"], "not_known");
    let said = told[0]["says"].as_str().unwrap();
    assert!(said.starts_with("Who may bypass the rules"), "{said}");
    let mend = told[0]["mend"].as_str().unwrap();
    assert!(mend.contains(cli::FORGE_TOKEN_VARIABLE), "{mend}");
    let heard = server.heard();
    assert_eq!(heard.len(), 5, "{heard:?}");
    for question in &heard {
        let question = question.to_ascii_lowercase();
        assert!(!question.contains("authorization"), "{question}");
        assert!(!question.contains("/rulesets/"), "{question}");
    }
}

/// A line of which nothing was read is refused with what was not read of each repository, as the committed contract admits it; and so is one whose token no header can carry, before the forge is asked.
///
/// Scenario: the program runs `dev guards acme/one acme/two`, and the stand-in cannot answer the first, 500; and then the same with a token that ends in a carriage return.
///
/// Expected behavior:
/// - the first is refused `away`, exit 7, and its details hold both repositories, of which the stand-in was asked for the first alone;
/// - the second is refused `usage`, exit 2, with a message that names `FIRSTORDER_FORGE_TOKEN` and holds nothing of the token, and the stand-in was asked nothing more.
#[test]
fn a_refusal_of_guards_is_one_that_the_contract_admits() {
    let (_runtime, mut server, outward) =
        stand_in(vec![says("500 Internal Server Error", &json!({}))]);
    let words = ["dev", "guards", "acme/one", "acme/two"];

    let (exit, line) = run(&words, TOKEN, &outward);
    let (unasked_exit, unasked) = run(&words, "made-up-token-0000\r", &outward);

    let answer = admitted(&line);
    assert_eq!((exit, &answer["error"]["code"]), (7, &json!("away")));
    let told = &answer["error"]["details"]["repositories"];
    assert_eq!(told.as_array().unwrap().len(), 2, "{told}");
    let refused = admitted(&unasked);
    assert_eq!(
        (unasked_exit, &refused["error"]["code"]),
        (2, &json!("usage"))
    );
    let message = refused["error"]["message"].as_str().unwrap();
    assert!(message.contains("FIRSTORDER_FORGE_TOKEN"), "{message}");
    assert!(!unasked.contains("made-up"), "{unasked}");
    assert_eq!(server.heard().len(), 1);
}
