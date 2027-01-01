// SPDX-License-Identifier: Apache-2.0
//! What asks: one client of HTTP over TLS, which keeps no connection and asks nothing a second time, with one bound around the whole of a call and one count of the bytes of its answer.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;

use bytes::Bytes;
use http::{Method, Response};
use http_body_util::{BodyExt, Full};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::connect::{Connect, HttpConnector};
use hyper_util::client::legacy::{self, ResponseFuture};
use hyper_util::rt::TokioExecutor;
use rustls::crypto::CryptoProvider;
use tokio::time::timeout;
use tracing::Instrument as _;

use crate::address::{may_be_asked, port};
use crate::answer::{Answer, Unanswered};
use crate::question::Question;
#[cfg(feature = "test-server")]
use crate::test_server::Pipes;

/// How much memory is reserved for a body at the most before any of it has come: 64 KiB. A head may state any length, and is not believed for more.
const RESERVED: usize = 64 * 1024;

/// What makes the program's calls outward. A clone is another handle on the same one.
///
/// It goes where an address leads, for systems that whoever runs the program chose, and does not ask whether that is inside a network of theirs: an address that a stranger gave is not for it. It reads no address of a proxy from the environment, and keeps no cookie.
#[derive(Clone, Debug)]
pub struct Outward(Way);

/// The way that a question goes.
#[derive(Clone, Debug)]
enum Way {
    /// To the outside, over the machine's network, where its own roots of trust say who is believed.
    Network(Client<HttpConnector>),
    /// To a test's stand-in, over a pipe in memory.
    #[cfg(feature = "test-server")]
    Memory(Client<Pipes>),
}

/// The client of HTTP, whose connections `C` opens.
type Client<C> = legacy::Client<HttpsConnector<C>, Full<Bytes>>;

/// The machine has no roots of trust that can be read, so nobody who answers over TLS could be believed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoRoots;

impl Display for NoRoots {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("this machine has no roots of trust that can be read")
    }
}

impl Error for NoRoots {}

impl Outward {
    /// Returns what makes calls outward, with the machine's own roots of trust, which are read here and not again.
    ///
    /// # Errors
    ///
    /// [`NoRoots`] where the machine has none that can be read.
    pub fn new() -> Result<Self, NoRoots> {
        let connector = HttpsConnectorBuilder::new()
            .with_provider_and_native_roots(crypto())
            .map_err(|_| NoRoots)?
            .https_or_http()
            .enable_http1()
            .build();
        Ok(Self(Way::Network(client(connector))))
    }

    /// Returns what makes calls by `connector` to a stand-in in memory, by the client that [`Outward::new`] makes them by.
    #[cfg(feature = "test-server")]
    pub(crate) fn in_memory(connector: HttpsConnector<Pipes>) -> Self {
        Self(Way::Memory(client(connector)))
    }

    /// Asks `question`, once, and returns its answer, whatever its status.
    ///
    /// The call's span records the server's name and port, the answer's status, and as the failure's type the status where it is no success, and else `address`, `timeout`, `unconnected`, `unreachable`, `unbelieved` or `too_long`, for the cases of [`Unanswered`] in their order. It records nothing else: not the address, nor a header, nor any of a body, nor a word of a library's.
    ///
    /// # Errors
    ///
    /// The case of [`Unanswered`] that holds.
    pub async fn ask(&self, question: Question) -> Result<Answer, Unanswered> {
        let span = question.called.span.clone();
        span.record("server.address", question.address.host());
        span.record("server.port", port(&question.address));
        // A question by `CONNECT` asks for a way through a server, and the library writes the path and the query of its address into a log line.
        let asks_a_way = question.called.method == Method::CONNECT;
        let answer = if may_be_asked(&question.address) && !asks_a_way {
            timeout(question.longest, self.answer(&question))
                .instrument(span.clone())
                .await
                .unwrap_or(Err(Unanswered::Late))
        } else {
            Err(Unanswered::Address)
        };
        if let Some(failed) = failed(&answer) {
            span.record("error.type", failed);
        }
        answer
    }

    /// Returns the answer to `question`, however long it takes: the one that its address gives, or the one that this leads on to.
    async fn answer(&self, question: &Question) -> Result<Answer, Unanswered> {
        let mut answer = self
            .sent(question, question.address.clone())
            .await
            .map_err(|error| unanswered(&error))?;
        if let Some(address) = question.led_on(answer.status(), answer.headers()) {
            answer = self
                .sent(question, address)
                .await
                .map_err(|error| unanswered(&error))?;
        }
        let status = answer.status().as_u16();
        question
            .called
            .span
            .record("http.response.status_code", status);
        read(answer, question.greatest).await
    }

    /// Sends `question` to `address`, once, and returns what waits for the head of its answer.
    fn sent(&self, question: &Question, address: http::Uri) -> ResponseFuture {
        let request = question.sent_to(address);
        match &self.0 {
            Way::Network(client) => client.request(request),
            #[cfg(feature = "test-server")]
            Way::Memory(client) => client.request(request),
        }
    }
}

/// Returns the client that opens a connection by `connector` for each question, closes it after the answer, and sends no question a second time by itself.
fn client<C: Connect + Clone>(connector: C) -> legacy::Client<C, Full<Bytes>> {
    legacy::Client::builder(TokioExecutor::new())
        .retry_canceled_requests(false)
        .pool_max_idle_per_host(0)
        .build(connector)
}

/// Reads `answer` whole, where its body holds `greatest` bytes at the most. Its bytes are copied into one buffer as they are counted, since each part as the client hands it over keeps the whole buffer that it was read into, however few bytes of it are the part's.
async fn read(
    answer: Response<impl BodyExt<Data = Bytes> + Unpin>,
    greatest: usize,
) -> Result<Answer, Unanswered> {
    let (head, mut body) = answer.into_parts();
    let (status, headers) = (head.status, head.headers);
    let stated = usize::try_from(body.size_hint().lower()).unwrap_or(usize::MAX);
    if stated > greatest {
        return Err(Unanswered::TooLong { status, headers });
    }
    let mut whole = Vec::with_capacity(stated.min(RESERVED));
    while let Some(part) = body.frame().await {
        let part = part.map_err(|_| Unanswered::Unreachable)?;
        // What is no data is a header that came after the body, which nobody asked for.
        let Some(part) = part.data_ref() else {
            continue;
        };
        if part.len() > greatest.saturating_sub(whole.len()) {
            return Err(Unanswered::TooLong { status, headers });
        }
        whole.extend_from_slice(part);
    }
    Ok(Answer {
        status,
        headers,
        body: whole.into(),
    })
}

/// Returns why a question that ended in `error` has no answer: what answered was not believed, no connection was made, or one was and broke. The library's error in connecting is one that came before the connection was whole, with TLS agreed on over it where the address asks for that, so that nothing of the question was sent.
fn unanswered(error: &legacy::Error) -> Unanswered {
    let mut under: Option<&(dyn Error + 'static)> = Some(error);
    while let Some(error) = under {
        if let Some(rustls::Error::InvalidCertificate(_)) = error.downcast_ref() {
            return Unanswered::Unbelieved;
        }
        // An error of the machine's that holds another gives that one here alone, and not as its source.
        let held = error
            .downcast_ref::<io::Error>()
            .and_then(io::Error::get_ref);
        under = match held {
            Some(held) => Some(held),
            None => error.source(),
        };
    }
    if error.is_connect() {
        Unanswered::Unconnected
    } else {
        Unanswered::Unreachable
    }
}

/// Returns the failure's type that the span of a call answered `answer` records, or none where the call did not fail.
fn failed(answer: &Result<Answer, Unanswered>) -> Option<&str> {
    let (status, why) = match answer {
        Ok(answer) => (&answer.status, None),
        Err(Unanswered::TooLong { status, headers: _ }) => (status, Some("too_long")),
        Err(Unanswered::Address) => return Some("address"),
        Err(Unanswered::Late) => return Some("timeout"),
        Err(Unanswered::Unconnected) => return Some("unconnected"),
        Err(Unanswered::Unreachable) => return Some("unreachable"),
        Err(Unanswered::Unbelieved) => return Some("unbelieved"),
    };
    if status.is_success() {
        why
    } else {
        Some(status.as_str())
    }
}

/// Returns the crypto library that TLS is spoken with.
#[expect(
    deprecated,
    reason = "the library calls its `ring` provider deprecated for having no post-quantum key exchange; `ring` is the build's one crypto library, and the change that gives the build another gives it here too"
)]
pub(crate) fn crypto() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}
