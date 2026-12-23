// SPDX-License-Identifier: Apache-2.0
//! `serve`'s start with the forge that its engine reads standing where the test chooses: what the built program, whose forge is the real one, cannot show.

use std::io::ErrorKind;
use std::net::TcpListener;

use cli::Serve;
use wire::Code;

use super::super::Server;
use super::{LOOPBACK, QUICK, fresh, heard, refused, serving};
use crate::read::OnGitHub;

/// With no token, `serve` builds the forge that its engine reads and asks it nothing, as it starts: a served program with no token, on a board with no pull, is an install that starts.
///
/// Scenario: the server, as the program composes it, with no `FIRSTORDER_FORGE_TOKEN` and its forge at the address of a listener of the test's own, which accepts nothing, serves an empty test database under a policy of one board; the line that says where it listens does not go out, so that it ends there, once its start is done.
///
/// Expected behavior:
/// - it says, once, where it listens, and ends refused `bug`, since that line did not go out;
/// - no connection came to the forge's address.
#[test]
fn with_no_token_serve_starts_and_asks_no_forge() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let test = runtime.block_on(fresh());
    let forge = TcpListener::bind(LOOPBACK).unwrap();
    let at = format!("http://{}", forge.local_addr().unwrap());
    let server = Server {
        variable: None,
        forge: OnGitHub {
            address: &at,
            token: None,
        },
        settings: QUICK,
        errors: |_| {},
    };
    let mut said = Vec::new();

    let ended = server.serve(serving(&test, LOOPBACK.parse().unwrap()), &mut |saying| {
        said.push(heard(saying));
        false
    });
    runtime.block_on(test.remove()).unwrap();

    assert_eq!(said.len(), 1, "{said:?}");
    let unserved = ended.err().unwrap();
    let (code, message, _) = refused(&unserved);
    assert_eq!(code, Code::Bug, "{message}");
    assert!(message.contains("did not go out"), "{message}");
    forge.set_nonblocking(true).unwrap();
    let asked = forge.accept().map(|(_, from)| from);
    assert!(
        asked
            .as_ref()
            .is_err_and(|error| error.kind() == ErrorKind::WouldBlock),
        "{asked:?}"
    );
}
