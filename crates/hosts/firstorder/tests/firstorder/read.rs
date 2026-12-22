// SPDX-License-Identifier: Apache-2.0
//! `dev read` as the built program answers a line that names no pull. A line that names one is never run here, since the built program asks the real forge: the host's forge is tested at a stand-in's address, in the program's own tests, and what the forge answers in the adapter's.

use std::process::{Command, Stdio};

use serde_json::Value;

use crate::line;
use crate::running::Running;

/// The schema of `dev read`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/dev-read.json");

/// A line that names no pull is refused by the command line itself, as the committed schema admits, and no pull is there for any forge to be asked of.
///
/// Scenario: the program runs `dev read` with no word after it, and no token in its environment.
///
/// Expected behavior:
/// - it exits 2 with `usage`, in one line that the committed schema of `dev read` admits;
/// - the fix shows the form `owner/name#number`.
#[test]
fn a_line_that_names_no_pull_is_refused_as_the_contract_says() {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command
        .args(["dev", "read"])
        .env_remove(cli::FORGE_TOKEN_VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let output = Running::spawn(&mut command).output();

    let answer = line(&output).unwrap();
    assert_eq!(
        (output.status.code(), &answer["error"]["code"]),
        (Some(2), &Value::from("usage"))
    );
    assert!(
        answer["fix"]
            .as_str()
            .unwrap()
            .contains("owner/name#number")
    );
    assert!(
        jsonschema::validator_for(&schema)
            .unwrap()
            .is_valid(&answer),
        "{answer}"
    );
}
