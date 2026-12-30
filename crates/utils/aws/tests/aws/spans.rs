// SPDX-License-Identifier: Apache-2.0
//! The ask for a workload's credentials, a call outward, is one span that says how it went and nothing of what was asked or found: read as the lines that a logger like the program's writes.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use firstorder_aws::{Chain, Credentials};
use serde_json::{Value, json};
use tracing::Level;
use tracing::subscriber::set_default;
use tracing_subscriber::fmt::format::FmtSpan;

/// What a logger wrote.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Asks `chain` for its credentials, and returns whether it gave some, and each line that was written meanwhile, at every level: one for each span as it closes, without its times.
async fn asked(chain: &Chain) -> (bool, Vec<Value>) {
    let kept = Kept::default();
    let writer = kept.clone();
    let logger = tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .without_time()
        .with_target(false)
        .with_max_level(Level::TRACE)
        .with_span_events(FmtSpan::CLOSE)
        .with_span_list(false)
        .with_writer(move || writer.clone())
        .finish();
    let guard = set_default(logger);
    let given = chain.credentials().await.is_ok();
    drop(guard);
    let written = String::from_utf8(kept.0.lock().unwrap().clone()).unwrap();
    let lines = written.lines().map(serde_json::from_str);
    (given, lines.collect::<Result<_, _>>().unwrap())
}

/// Each ask of a chain for its credentials is one span, at `debug`, that says why none came by a word of the crate's own, and holds nothing else.
///
/// Scenario: a chain that is given made-up temporary credentials, and one that finds none, are each asked for them once, under a logger that writes every level.
///
/// Expected behavior:
/// - each ask is one line, the close of the span `credentials`, at `debug`;
/// - the first's holds the span's name and no field, so nothing of the credentials;
/// - the second's holds `error.type`, `missing`, and no other field.
#[tokio::test]
async fn an_ask_for_credentials_is_one_span_that_says_how_it_went_and_nothing_else() {
    let given = Credentials::new("MADE-UP-KEY-ID".to_owned(), "made-up-secret".to_owned())
        .temporary("made-up-session-token".to_owned());
    let closed = |span: Value| json!({"level": "DEBUG", "message": "close", "span": span});

    let found = asked(&Chain::given(&given)).await;
    let missing = asked(&Chain::empty()).await;

    assert_eq!(found, (true, vec![closed(json!({"name": "credentials"}))]));
    assert_eq!(
        missing,
        (
            false,
            vec![closed(
                json!({"name": "credentials", "error.type": "missing"})
            )]
        )
    );
}
