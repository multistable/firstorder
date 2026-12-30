// SPDX-License-Identifier: Apache-2.0
//! `serve`'s start with the forge that its engine reads standing where the test chooses: what the built program, whose forge is the real one, cannot show.

use std::io::ErrorKind;
use std::net::TcpListener;

use cli::Serve;
use wire::{Code, Saying};

use super::super::Server;
use super::super::signing::tests::Folder;
use super::{LOOPBACK, QUICK, engine, fresh, parts};
use crate::database::tests::opener;
use crate::read::OnGitHub;

/// With no token, `serve` builds the forge that its engine reads and asks it nothing, as it starts: a served program with no token, on a database with no organisation, is an install that starts.
///
/// Scenario: the server, as the program composes it, with no `FIRSTORDER_FORGE_TOKEN` and its forge at the address of a listener of the test's own, which accepts nothing, runs its engine on a test database that holds no organisation; the line that says that the engine beats does not go out, so that it ends there, once its start is done.
///
/// Expected behavior:
/// - it says, once, that its engine beats, and ends refused `bug`, since that line did not go out;
/// - no connection came to the forge's address.
#[test]
fn with_no_token_serve_starts_and_asks_no_forge() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let test = runtime.block_on(fresh());
    let forge = TcpListener::bind(LOOPBACK).unwrap();
    let at = format!("http://{}", forge.local_addr().unwrap());
    let server = Server {
        forge: OnGitHub {
            address: &at,
            token: None,
        },
        opener: opener(),
        settings: QUICK,
    };
    let folder = Folder::new("forge");
    let mut said = Vec::new();

    let ended = server.serve(engine(&test, &folder), &mut |saying| {
        said.push(saying.clone());
        false
    });
    runtime.block_on(test.remove()).unwrap();

    assert_eq!(said, [Saying::Beating]);
    let refused = ended.err().unwrap();
    let (code, message, _, _) = parts(&refused);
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
