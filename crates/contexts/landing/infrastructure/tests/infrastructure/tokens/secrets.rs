// SPDX-License-Identifier: Apache-2.0
//! A token and a proof are secrets: neither is in a line of the log, in a span or in what a call answers, as law 30 of `docs/spec/landing.md` says, and nor is any of the forge's own words.

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use landing_domain::ForgeRights;
use landing_ports::ForgeTokens as _;
use serde_json::json;
use tracing::Level;
use tracing::subscriber::set_default;
use tracing_subscriber::fmt::format::FmtSpan;

use super::{answers, asked_of, body, key, made_up, mint, reading, token, writing};

/// What the forge says in each planted refusal, which no answer of the program's repeats.
const FORGES: &str = "the forge's own planted sentence";

/// What a logger wrote.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// No line of the log, no span and no answer's `Debug` holds a token, a proof or the forge's own words, whatever the forge answers.
///
/// Scenario: a logger like the program's writes each line of every crate at every level, and each span as it closes. Five tokens are asked for, and the forge gives the first; gives the second with other rights; refuses the third with a sentence of its own; answers the fourth with a body that holds a token and is cut; and gives the fifth with no end. Then a made-up token is revoked, which the forge answers with 204, and again, which it refuses with 403 and that sentence.
///
/// Expected behavior:
/// - the logger wrote the span of each of the seven questions;
/// - nothing that it wrote, and no answer's `Debug`, holds the forge's sentence, or a part of the made-up token or of a proof that the forge heard, each of which has two parts after its first full stop.
#[tokio::test]
async fn nothing_writes_a_token_or_a_proof() {
    let kept = Kept::default();
    let writer = kept.clone();
    let logger = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(Level::TRACE)
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(move || writer.clone())
        .finish();
    let refused = json!({"message": FORGES}).to_string();
    let given = body(&made_up(), &reading());
    let mut endless = given.clone();
    endless["expires_at"] = json!(FORGES);
    let given = given.to_string();
    let (mut server, tokens) = asked_of(
        vec![
            answers("201 Created", "", &given),
            answers("201 Created", "", &body(&made_up(), &writing()).to_string()),
            answers("401 Unauthorized", "", &refused),
            answers("201 Created", "", given.strip_suffix('}').unwrap()),
            answers("201 Created", "", &endless.to_string()),
            answers("204 No Content", "", ""),
            answers("403 Forbidden", "", &refused),
        ],
        Some(key()),
    );
    let guard = set_default(logger);

    let mut written = Vec::new();
    for _ in 1..=5 {
        let minted = mint(&tokens, ForgeRights::Reading).await;
        written.push(format!("{minted:?}"));
    }
    for _ in 1..=2 {
        let revoked = tokens.revoke(&token(&made_up())).await;
        written.push(format!("{revoked:?}"));
    }

    drop(guard);
    let lines = String::from_utf8(kept.0.lock().unwrap().clone()).unwrap();
    let asked = "/app/installations/{installation_id}/access_tokens";
    let spans = |path: &str| {
        let closed = lines.lines().filter(|line| line.contains("close"));
        closed.filter(|line| line.contains(path)).count()
    };
    assert_eq!(spans(asked), 5);
    assert_eq!(spans("/installation/token"), 2);
    written.push(lines);
    let heard = server.heard();
    assert_eq!(heard.len(), 7);
    let mut secrets = vec![("the forge's sentence", FORGES)];
    for question in &heard {
        let bearer = question
            .lines()
            .find_map(|line| line.strip_prefix("authorization: Bearer "));
        let name = if question.starts_with("DELETE ") {
            "a token"
        } else {
            "a proof"
        };
        // A proof's first part says how it is signed, and is no secret.
        let parts = bearer.unwrap().split('.').skip(1);
        secrets.extend(parts.map(|part| (name, part)));
    }
    let found: BTreeSet<&str> = secrets
        .into_iter()
        .filter(|(_, secret)| written.iter().any(|text| text.contains(secret)))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(found, BTreeSet::new(), "was written");
}
