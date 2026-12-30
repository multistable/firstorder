// SPDX-License-Identifier: Apache-2.0
//! How the chain reads the SDK's reasons for giving no credentials, and what its span says of an ask that is never answered: held here since no caller can show them, as a chain that a test may use gives its credentials or finds none, at once, and never fails.

use std::future::pending;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use aws_credential_types::credential_fn::provide_credentials_fn;
use aws_credential_types::provider::SharedCredentialsProvider;
use aws_credential_types::provider::error::CredentialsError;
use serde_json::{Value, json};
use tokio::time::timeout;
use tracing::Level;
use tracing::subscriber::set_default;
use tracing_subscriber::fmt::format::FmtSpan;

use super::{Chain, NoCredentials};

/// A chain that looked everywhere and found no identity is told apart from one whose identity could not give its credentials, since a workload mends the first and waits out the second.
///
/// Scenario: each kind of the SDK's own reasons is read: that nothing is set up, that what was asked ran out of its time, that what is set up is wrong, that what was asked refused, and one that the SDK does not name.
///
/// Expected behavior:
/// - the first is read as credentials that are missing;
/// - each of the others is read as credentials that were asked for and not given.
#[test]
fn an_identity_that_fails_is_told_apart_from_none() {
    let read = [
        CredentialsError::not_loaded_no_source(),
        CredentialsError::provider_timed_out(Duration::from_secs(5)),
        CredentialsError::invalid_configuration("made up"),
        CredentialsError::provider_error("made up"),
        CredentialsError::unhandled("made up"),
    ]
    .map(|error| NoCredentials::of(&error));

    assert_eq!(
        read,
        [
            NoCredentials::Missing,
            NoCredentials::Failed,
            NoCredentials::Failed,
            NoCredentials::Failed,
            NoCredentials::Failed,
        ]
    );
}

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

/// An ask that its caller gives up before it is answered closes its span as one that failed, and not as one that gave credentials: a place that takes the ask and never answers is what a caller's bound is for.
///
/// Scenario: a chain whose one place never answers is asked for its credentials by a caller that waits ten seconds, on a clock that jumps, under a logger that writes a line for each span as it closes.
///
/// Expected behavior:
/// - the caller waits in vain;
/// - one line is written, the close of the span `credentials`, at `debug`, whose one field is `error.type`, `failed`.
#[tokio::test(start_paused = true)]
async fn an_ask_that_is_given_up_before_its_answer_is_one_that_failed() {
    let silent = Chain {
        provider: SharedCredentialsProvider::new(provide_credentials_fn(pending)),
    };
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
    let answered = timeout(Duration::from_secs(10), silent.credentials()).await;
    drop(guard);

    assert!(answered.is_err(), "the chain answered");
    let written = String::from_utf8(kept.0.lock().unwrap().clone()).unwrap();
    let closed: Value = serde_json::from_str(&written).unwrap();
    let span = json!({"name": "credentials", "error.type": "failed"});
    assert_eq!(
        closed,
        json!({"level": "DEBUG", "message": "close", "span": span})
    );
}
