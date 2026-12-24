// SPDX-License-Identifier: Apache-2.0
//! `serve`, run by the built program with a token in `FIRSTORDER_FORGE_TOKEN` that it refuses as it starts, before it connects to anything, so that no forge is asked.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use serde_json::json;

use super::{LOOPBACK, SCHEMA, VARIABLE, on, serve};
use crate::policy::folder;
use crate::running::ended;
use crate::schema::admitted;
use crate::unreached::NOWHERE;

/// A token that no header may hold, or that is no UTF-8 text, is refused `usage` as `serve` starts, before it connects to anything, so that no forge is asked by it.
///
/// Scenario: the program serves a made-up policy that holds, its database named by an address that cannot be reached, once with `FIRSTORDER_FORGE_TOKEN` set to a made-up token followed by a line feed, as a file of one line gives it, and once to the one byte `0xff`.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits: the refusal `usage`, and not `away`, since it reads the token before it connects;
/// - each message names `FIRSTORDER_FORGE_TOKEN`, and holds nothing of the token;
/// - each fix is the forge's own, handed on as it came: it says to set `FIRSTORDER_FORGE_TOKEN`.
#[test]
fn a_token_that_no_header_may_hold_or_that_is_no_text_is_refused_as_serve_starts() {
    let policy = folder("served refused token", "OPS", "grace@example.com");
    let tokens = [
        OsString::from("made-up-token-0000\n"),
        OsString::from_vec(vec![0xff]),
    ];

    for token in tokens {
        let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
        command
            .env(VARIABLE, NOWHERE)
            .env(cli::FORGE_TOKEN_VARIABLE, &token);

        let (exit, answer) = ended(&mut command);

        assert_eq!(exit, Some(2), "{token:?} {answer}");
        assert!(admitted(SCHEMA, &answer), "{token:?} {answer}");
        assert_eq!(answer["error"]["code"], json!("usage"), "{token:?}");
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains("FIRSTORDER_FORGE_TOKEN"), "{message}");
        assert!(!message.contains("made-up"), "{message}");
        let fix = answer["fix"].as_str().unwrap_or_default();
        assert!(fix.starts_with("Set `FIRSTORDER_FORGE_TOKEN`"), "{fix}");
    }
}
