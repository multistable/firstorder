// SPDX-License-Identifier: Apache-2.0
//! `dev read` as the built program reads its words and its environment's token, refused before the forge is asked. What the forge answers is held by the adapter's tests, against a stand-in for GitHub.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::line;
use crate::running::Running;

/// The schema of `dev read`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/dev-read.json");

/// Runs `dev read` with `words` after its own and `token` as `FIRSTORDER_FORGE_TOKEN`, and returns the exit status and the one line printed.
fn answered(words: &[&str], token: OsString) -> (Option<i32>, Value) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command
        .args(["dev", "read"])
        .args(words)
        .env("FIRSTORDER_FORGE_TOKEN", token)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = Running::spawn(&mut command).output();
    (output.status.code(), line(&output).unwrap())
}

/// A word that names no pull, and a token that is no text, are each refused before the forge is asked, as the committed schema admits.
///
/// Scenario: the program runs `dev read` with the word `firstorder#12`; then with the pull `multistable/firstorder#12` and a token of the byte `0xff`, which is no UTF-8.
///
/// Expected behavior:
/// - each exits 2, with `usage`, in one line that the committed schema of `dev read` admits;
/// - the first's fix shows the form `owner/name#number`, and the second's message names `FIRSTORDER_FORGE_TOKEN`, with the pull under `args`.
#[test]
fn a_word_that_names_no_pull_and_a_token_that_is_no_text_are_refused() {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();

    let (exit, word) = answered(&["firstorder#12"], OsString::new());
    let (token_exit, token) = answered(
        &["multistable/firstorder#12"],
        OsString::from_vec(vec![0xff]),
    );

    assert_eq!(
        (exit, &word["error"]["code"]),
        (Some(2), &Value::from("usage"))
    );
    assert!(word["fix"].as_str().unwrap().contains("owner/name#number"));
    assert_eq!(
        (token_exit, &token["error"]["code"]),
        (Some(2), &Value::from("usage"))
    );
    assert!(
        token["error"]["message"]
            .as_str()
            .unwrap()
            .contains("FIRSTORDER_FORGE_TOKEN")
    );
    assert_eq!(token["args"]["pulls"][0], "multistable/firstorder#12");
    assert!(validator.is_valid(&word), "{word}");
    assert!(validator.is_valid(&token), "{token}");
}
