// SPDX-License-Identifier: Apache-2.0
//! What the program's logger is told of an issuer: a span for each question to it, named and with its fields named as OpenTelemetry's semantic conventions name those of a client of HTTP, and no word of a code, of a token or of what a token says.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use access_ports::suite::{asked, code};
use access_ports::{Away, Issuer as _, NotExchanged, Refused, Untrusted};
use firstorder_access_infrastructure::testing::issuer::{
    DESCRIPTION, EXCHANGE, KEYS, Signer, StandIn, answer, issuer, part,
};
use serde_json::{Value, json};
use tracing::subscriber::{DefaultGuard, set_default};
use tracing::{Instrument as _, Level, debug_span};
use tracing_subscriber::fmt::format::FmtSpan;
use wiremock::ResponseTemplate;

use super::gate::{Gate, exchange};
use super::long;

/// The adapter's own target: its spans, and no dependency's.
const OURS: &str = "firstorder_access_infrastructure::issuer";

/// What a logger wrote, line by line.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Lines {
    /// Returns all that was written.
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    /// Returns each span of the adapter's that was closed, in that order: its name, its level and its fields.
    fn spans(&self) -> Vec<Value> {
        self.text()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .filter(|line| line["target"] == OURS && line["fields"]["message"] == "close")
            .map(|line| {
                let mut span = line["span"].clone();
                span["level"] = line["level"].clone();
                span
            })
            .collect()
    }
}

/// Returns what a logger at the loudest level writes of this thread from now on, every span's steps among it, and the guard while which it writes.
fn loudest() -> (Lines, DefaultGuard) {
    let lines = Lines::default();
    let writer = lines.clone();
    let logger = tracing_subscriber::fmt()
        .json()
        .with_max_level(Level::TRACE)
        .with_span_events(FmtSpan::FULL)
        .with_writer(move || writer.clone())
        .finish();
    (lines, set_default(logger))
}

/// Returns the span of a question by `method` to the path `at` of the server at `port`, with the fields `more`.
fn called(method: &str, port: u16, at: &str, more: &Value) -> Value {
    let mut span = json!({
        "name": method,
        "level": "DEBUG",
        "http.request.method": method,
        "server.address": "127.0.0.1",
        "server.port": port,
        "url.template": at,
    });
    let fields = more.as_object().unwrap().clone();
    span.as_object_mut().unwrap().extend(fields);
    span
}

/// Each question to an issuer is one span, which says what was asked and what came of it, and holds no address whole.
///
/// Scenario: a stand-in is asked to exchange a code, which it does; then it refuses one by 400, and answers one by 503 and one by 404, each with a page longer than what is read; then one is asked for where nothing listens.
///
/// Expected behavior:
/// - the first opens three spans at `debug`, of the description, of the exchange and of the keys, each named by its method, with the server's name and port, the path and the status 200;
/// - each of the three refused opens one, with its status, which is the failure's type too, whatever the page beside it;
/// - the last opens one, with no status, and `unreachable` as the failure's type.
#[tokio::test]
async fn each_question_to_an_issuer_is_one_span_named_by_the_conventions() {
    let (lines, _guard) = loudest();
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let asked = stand_in.issuer();
    stand_in.gives(&signer.token(&stand_in.claims()));

    exchange(&asked).await.unwrap();
    stand_in.answers(EXCHANGE, answer(400, &json!({"error": "invalid_grant"})));
    let mut told = vec![exchange(&asked).await];
    for status in [503, 404] {
        stand_in.answers(EXCHANGE, long(status));
        told.push(exchange(&asked).await);
    }
    told.push(exchange(&issuer("http://127.0.0.1:1")).await);

    let away = |why| Err(NotExchanged::Away(why));
    assert_eq!(
        told,
        [
            Err(NotExchanged::Refused(Refused::Code)),
            away(Away::Unreachable),
            away(Away::Unreadable),
            away(Away::Unreachable),
        ]
    );
    let port = stand_in.port();
    let whole = json!({"http.response.status_code": 200});
    let failed = |status: u16| {
        let fields = json!({"http.response.status_code": status, "error.type": status.to_string()});
        called("POST", port, EXCHANGE, &fields)
    };
    assert_eq!(
        lines.spans(),
        [
            called("GET", port, DESCRIPTION, &whole),
            called("POST", port, EXCHANGE, &whole),
            called("GET", port, KEYS, &whole),
            failed(400),
            failed(503),
            failed(404),
            called("GET", 1, DESCRIPTION, &json!({"error.type": "unreachable"})),
        ]
    );
}

/// A reading of what an issuer says of itself keeps no span of whoever began it open, since it may outlast them.
///
/// Scenario: a code is exchanged in a span of its asker's, who goes away while the stand-in is asked for its keys, before they come.
///
/// Expected behavior:
/// - the asker's span is closed, though the keys are still asked for.
#[tokio::test]
async fn a_reading_keeps_no_askers_span_open() {
    let (lines, _guard) = loudest();
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let gate = Gate::before(&stand_in).await;
    stand_in.describes(&gate.address(), &["jwks_uri"]);
    stand_in.gives(&signer.token(&stand_in.claims()));
    let issuer = stand_in.issuer();

    let _held = tokio::select! {
        told = exchange(&issuer).instrument(debug_span!("asker")) => panic!("{told:?}"),
        question = gate.asked() => question,
    };

    let closed = lines.text().lines().any(|line| {
        let line: Value = serde_json::from_str(line).unwrap();
        line["span"]["name"] == "asker" && line["fields"]["message"] == "close"
    });
    assert!(closed, "{}", lines.text());
}

/// No line, no span, no failure and no `Debug` of the adapter's holds a code, a verifier, a token or a claim's value, whatever comes of an exchange.
///
/// Scenario: a logger at the loudest level hears a browser sent to a stand-in, and codes exchanged there for a whole token, for one that another key signed, for one whose claims are no object, for a refusal that repeats the code and for no answer; what each comes to is written by its `Debug`, the claims of the whole token among it.
///
/// Expected behavior:
/// - the whole token gives its claims, and each other exchange its failure, and the logger heard the adapter's spans;
/// - neither its lines nor what was written holds the code, the verifier, the state, the nonce, a token or a part of one, the subject or the address of the person.
#[tokio::test]
async fn nothing_that_is_written_holds_a_code_a_token_or_a_claim() {
    let (lines, _guard) = loudest();
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let issuer = stand_in.issuer();
    let request = asked();
    let tokens = [
        signer.token(&stand_in.claims()),
        Signer::new("one").token(&stand_in.claims()),
        signer.signs(r#"{"alg":"ES256","kid":"one"}"#, r#"["grace"]"#),
    ];
    let mut written = Vec::new();

    written.push(format!("{:?}", issuer.begin(&request).await.unwrap()));
    for token in &tokens {
        stand_in.gives(token);
        written.push(format!("{:?}", exchange(&issuer).await));
    }
    let refusal = json!({"error": "invalid_grant", "error_description": "a-code has ended"});
    for given in [answer(400, &refusal), ResponseTemplate::new(503)] {
        stand_in.answers(EXCHANGE, given);
        written.push(format!("{:?}", exchange(&issuer).await));
    }
    written.push(format!("{:?} {issuer:?}", code("a-code")));

    let untrusted = |why: Untrusted| format!("Err(Untrusted({why:?}))");
    let failed = [
        untrusted(Untrusted::Signature),
        untrusted(Untrusted::Unread),
        "Err(Refused(Code))".to_owned(),
        "Err(Away(Unreachable))".to_owned(),
    ];
    assert_eq!(written[0], "SignInAddress(…)");
    assert!(written[1].starts_with("Ok(Claims {"), "{}", written[1]);
    assert_eq!(written[2..6], failed);
    assert_eq!(lines.spans().len(), 7);
    written.push(lines.text());
    let mut kept = vec![
        "a-code".to_owned(),
        request.request.verifier.written().to_owned(),
        request.state.written().to_owned(),
        request.nonce.written().to_owned(),
        "grace".to_owned(),
        part("grace"),
    ];
    kept.extend(
        tokens
            .iter()
            .flat_map(|token| token.split('.'))
            .map(str::to_owned),
    );
    for text in &written {
        for secret in &kept {
            assert!(!text.contains(secret), "{secret} is written in {text}");
        }
    }
}
