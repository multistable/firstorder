// SPDX-License-Identifier: Apache-2.0
//! The stand-in server that `doctor` asks, in each state that the tests of its checks need, and the run of a line against it.

use client::testing::{Answering, response};
use client::{LATE, NO_CONNECTION, Response, Stop};
use firstorder_cli::Program;
use firstorder_cli::testing::{answered_json, program, words};
use serde::Serialize;
use serde_json::{Value, json};
use wire::{Code, Envelope, Refusal};

/// The address of a server on this machine.
pub(super) const HERE: &str = "http://127.0.0.1:7171";

/// What a server answers a call, or why nothing did.
pub(super) type Answer = Result<Response, Box<Stop>>;

/// Runs the words of `line` against `server`, and returns the exit status and the one line printed, parsed.
pub(super) fn answered(line: &str, server: &Answering) -> (u8, Value) {
    let program = Program {
        transport: server,
        ..program()
    };
    answered_json(&program, &words(line), std::io::empty()).unwrap()
}

/// Returns what a server of `status` answers of its readiness, 200 where it reaches its database and 503 where it does not.
pub(super) fn readiness(status: u16) -> Response {
    let build = json!({"version": "1.2.4", "build": "unreleased", "newer": true});
    Response {
        status,
        ..response(build.to_string().into_bytes())
    }
}

/// Returns what a server answers that takes its caller for `caller`.
pub(super) fn takes_for(caller: &impl Serialize) -> Response {
    let answered = Envelope::answered("caller", caller, Vec::new());
    response(serde_json::to_vec(&answered).unwrap())
}

/// Returns what a server answers that refuses its caller with `code`, whatever they asked.
pub(super) fn refuses(code: Code) -> Response {
    let refusal = Refusal::new(code, "The server's sentence.");
    let refused = Envelope::<()>::refused("caller", refusal, "The server's fix.", Vec::new());
    response(serde_json::to_vec(&refused).unwrap())
}

/// Returns the one line of the check `credential`, the one check that `said` tells, under `place`: its result, or the details of its error.
pub(super) fn of_the_credential(said: &Value, place: &str) -> Value {
    let checks = said.pointer(&format!("{place}/checks")).unwrap();
    let lines = &checks[0]["lines"];
    assert_eq!(
        (&checks[0]["name"], lines.as_array().map(Vec::len)),
        (&json!("credential"), Some(1)),
        "{said}"
    );
    lines[0].clone()
}

/// Returns what a call fails with that nothing took.
pub(super) fn silence() -> Answer {
    away(NO_CONNECTION)
}

/// Returns what a call fails with that was not answered in its time.
pub(super) fn late() -> Answer {
    away(LATE)
}

/// Returns what a call fails with that nothing answered, for `reason`.
fn away(reason: &str) -> Answer {
    let refusal = Refusal::new(Code::Away, "The server did not answer.").with_reason(reason);
    Err(Box::new(Stop::of(refusal, "Ask again once it answers.")))
}
