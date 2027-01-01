// SPDX-License-Identifier: Apache-2.0
//! `serve`'s start with the forge that its engine reads standing where the test chooses: what the built program, whose forge is the real one, cannot show.

use cli::Serve;
use outward::{Does, TestServer};
use wire::{Code, Saying};

use super::super::Server;
use super::super::signing::tests::Folder;
use super::{QUICK, engine, fresh, parts};
use crate::database::tests::opener;
use crate::read::OnGitHub;

/// With no token, `serve` builds the forge that its engine reads and asks it nothing, as it starts: a served program with no token, on a database with no organisation, is an install that starts.
///
/// Scenario: the server, as the program composes it, with no `FIRSTORDER_FORGE_TOKEN` and a stand-in in memory for its forge, which answers nothing, runs its engine on a test database that holds no organisation; the line that says that the engine beats does not go out, so that it ends there, once its start is done.
///
/// Expected behavior:
/// - it says, once, that its engine beats, and ends refused `bug`, since that line did not go out;
/// - the forge was asked nothing.
#[test]
fn with_no_token_serve_starts_and_asks_no_forge() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let test = runtime.block_on(fresh());
    let (mut forge, outward) = runtime
        .block_on(async { TestServer::start(vec![Does::KeepsSilent], None) })
        .unwrap();
    let server = Server {
        forge: OnGitHub {
            address: "http://127.0.0.1",
            token: None,
            outward: &|| Ok(outward.clone()),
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
    assert_eq!(forge.heard(), Vec::<String>::new());
}
