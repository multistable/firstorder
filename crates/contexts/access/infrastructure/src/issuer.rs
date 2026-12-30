// SPDX-License-Identifier: Apache-2.0
//! An issuer that speaks `OpenID` Connect, asked over HTTPS: where a browser goes to be signed in, and what the code that it brings back is worth. Each question to it is the program's one call outward for it, never made a second time by itself, and a span of its own; nothing here writes a log line.
//!
//! What an issuer says of itself, its description and its keys, is asked once and kept in memory. The one clock that is read is the runtime's own, which says how long an answer has taken and how long ago the keys were asked for again, and never what the time is.

mod description;
mod keys;
mod token;

use std::fmt::{self, Display, Formatter};
use std::time::Duration;

use access_domain::sign_in::{self, Asked, Claims, Verifier};
use access_ports::{Away, Issuer, IssuerCode, NotExchanged, Refused, SignInAddress};
use form_urlencoded::Serializer;
use http::header::{ACCEPT, CONTENT_TYPE};
use http::uri::Scheme;
use http::{HeaderValue, Method, Request, StatusCode, Uri};
use http_body_util::{BodyExt as _, LengthLimitError, Limited};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use rustls::crypto::CryptoProvider;
use serde::Deserialize;
use tokio::sync::{Mutex, OnceCell};
use tokio::time::{Instant, timeout_at};
use tracing::{Instrument as _, Span};

use description::{Description, well_known};
use keys::Keys;
use token::Token;

/// How long an issuer has to answer what the port asks of it, however many questions that comes to and whatever another asking waits for: a person waits for it, with nothing on their screen.
const LONGEST: Duration = Duration::from_secs(10);

/// How long after the keys were asked for again they are not asked for once more, whatever key a token names: an issuer whose tokens name a key that it does not publish is not asked for it at each sign-in.
const AGAIN: Duration = Duration::from_secs(60);

/// How many bytes of an answer are read. A description, a set of keys and one person's tokens are each a few thousand; past this an answer is no issuer's, and the program's memory is not its sender's to fill.
const MOST: usize = 256 * 1024;

/// What a sign-in asks the issuer to say: who the person is, and their address.
const SCOPE: &str = "openid email";

/// This program, as an issuer knows it: a client with no secret, which proves by a verifier that it began what it ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Its id at the issuer.
    pub client: String,
    /// The address that the issuer sends a browser back to, character by character as the issuer was given it.
    pub back: String,
}

/// An issuer that speaks `OpenID` Connect.
#[derive(Debug)]
pub struct OpenIdIssuer {
    /// Its name, which its description must give, character by character.
    name: sign_in::Issuer,
    /// This program, as it knows it.
    program: Program,
    /// The address at which it describes itself.
    well_known: Uri,
    /// The client of HTTP, which follows no redirect, keeps no connection and asks nothing a second time.
    client: Client<HttpsConnector<HttpConnector>, String>,
    /// Its description, once it gave one. A failure is not kept, so the next asking asks for it again.
    description: OnceCell<Description>,
    /// Its keys, once it gave them. Whoever asks for them holds the lock until the answer has come, so that all who wait take the one answer.
    keys: Mutex<Option<Held>>,
}

/// The keys that the program holds of an issuer.
#[derive(Debug)]
struct Held {
    /// The keys, as they were last read.
    keys: Keys,
    /// When they were last asked for again, after the first time; none where they were not.
    again: Option<Again>,
}

/// An asking for the keys again.
#[derive(Clone, Copy, Debug)]
struct Again {
    /// When it began.
    at: Instant,
    /// How it went: a key that the program does not hold is unknown where the issuer answered, and nobody can say where it did not.
    went: Result<(), Away>,
}

/// Why an issuer cannot be asked at all, as the program is set up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbuilt {
    /// The issuer's name is no address of `https`, or of `http` on this machine itself, so that what is sent there could be read or changed on the way.
    Address,
    /// The machine has no roots of trust that can be read, as the sentence of the library's error says.
    Roots(String),
}

impl Display for Unbuilt {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address => formatter.write_str(
                "The issuer's name is no address of https, nor of http on this machine itself",
            ),
            Self::Roots(said) => {
                write!(
                    formatter,
                    "The machine's roots of trust are not read: {said}"
                )
            }
        }
    }
}

/// What an issuer answered one question.
struct Answer {
    /// The status.
    status: StatusCode,
    /// The body, whole.
    body: Vec<u8>,
}

impl OpenIdIssuer {
    /// Returns the issuer whose name is `name`, asked as `program`. It is asked nothing yet.
    ///
    /// # Errors
    ///
    /// The case of [`Unbuilt`] that holds.
    pub fn new(name: sign_in::Issuer, program: Program) -> Result<Self, Unbuilt> {
        let well_known = well_known(&name).ok_or(Unbuilt::Address)?;
        let connector = HttpsConnectorBuilder::new()
            .with_provider_and_native_roots(crypto())
            .map_err(|error| Unbuilt::Roots(error.to_string()))?
            .https_or_http()
            .enable_http1()
            .build();
        let client = Client::builder(TokioExecutor::new())
            .retry_canceled_requests(false)
            .pool_max_idle_per_host(0)
            .build(connector);
        Ok(Self {
            name,
            program,
            well_known,
            client,
            description: OnceCell::new(),
            keys: Mutex::new(None),
        })
    }

    /// Returns the issuer's description, read by the instant `by` where the program does not hold it yet.
    async fn description(&self, by: Instant) -> Result<&Description, Away> {
        self.description
            .get_or_try_init(|| async {
                let body = self.read(&self.well_known, by).await?;
                Description::read(&body, &self.name).ok_or(Away::Unreadable)
            })
            .await
    }

    /// Returns the identity token that the issuer gives for `code` and `verifier`, as it is written.
    async fn token(
        &self,
        description: &Description,
        code: &IssuerCode,
        verifier: &Verifier,
        by: Instant,
    ) -> Result<String, NotExchanged> {
        let form = Serializer::new(String::new())
            .extend_pairs([
                ("grant_type", "authorization_code"),
                ("code", code.written()),
                ("redirect_uri", &self.program.back),
                ("client_id", &self.program.client),
                ("code_verifier", verifier.written()),
            ])
            .finish();
        let mut request = Request::new(form);
        *request.method_mut() = Method::POST;
        *request.uri_mut() = description.exchange.clone();
        request.headers_mut().insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
        let answer = self.asked(request, by).await?;
        if !answer.status.is_success() {
            return Err(refused(&answer.body));
        }
        let given: Given = serde_json::from_slice(&answer.body).map_err(|_| Away::Unreadable)?;
        Ok(given.id_token)
    }

    /// Returns what `token` says, where one of the issuer's keys signed it. The keys are read by `by` where the program does not hold them yet, and again where the token names one that it does not hold.
    async fn claims(
        &self,
        description: &Description,
        token: &Token<'_>,
        by: Instant,
    ) -> Result<Claims, NotExchanged> {
        let mut kept = self.keys.lock().await;
        let held = match kept.as_mut() {
            Some(held) => held,
            None => kept.insert(Held {
                keys: self.published(description, by).await?,
                again: None,
            }),
        };
        let named = token.key.as_deref();
        if named.is_some_and(|id| !held.keys.holds(id)) {
            self.read_again(held, description, by).await?;
        }
        let key = held.keys.of(named, token.method)?;
        Ok(token.claims(key)?)
    }

    /// Reads the issuer's keys into `held` again, by `by`, but where they were asked for again within [`AGAIN`]: what came of that asking is what comes of this one.
    async fn read_again(
        &self,
        held: &mut Held,
        description: &Description,
        by: Instant,
    ) -> Result<(), Away> {
        let at = Instant::now();
        if let Some(again) = held.again
            && at.duration_since(again.at) < AGAIN
        {
            return again.went;
        }
        // Kept before the answer, so that an asking whose answer never comes counts too.
        held.again = Some(Again {
            at,
            went: Err(Away::Unreachable),
        });
        let read = self.published(description, by).await;
        held.again = Some(Again {
            at,
            went: read.as_ref().map(|_| ()).map_err(|away| *away),
        });
        held.keys = read?;
        Ok(())
    }

    /// Returns the keys that the issuer publishes now.
    async fn published(&self, description: &Description, by: Instant) -> Result<Keys, Away> {
        let body = self.read(&description.keys, by).await?;
        Keys::read(&body).ok_or(Away::Unreadable)
    }

    /// Returns what the issuer holds at `address`.
    async fn read(&self, address: &Uri, by: Instant) -> Result<Vec<u8>, Away> {
        let mut request = Request::new(String::new());
        *request.uri_mut() = address.clone();
        let answer = self.asked(request, by).await?;
        if answer.status.is_success() {
            Ok(answer.body)
        } else {
            Err(Away::Unreadable)
        }
    }

    /// Returns the issuer's answer to `request`, asked once and in a span of its own, and records on the span the type of the failure where the request failed: the status where it is no success, and `unreachable` where no whole answer came by `by`. An answer whose body the adapter cannot read is no failure of the request, so the span records none for it, as OpenTelemetry's semantic conventions ask.
    ///
    /// An issuer that says that it cannot answer now, by a status of 500 or above, 408 or 429, is as unreachable as one that says nothing.
    async fn asked(&self, mut request: Request<String>, by: Instant) -> Result<Answer, Away> {
        request
            .headers_mut()
            .insert(ACCEPT, HeaderValue::from_static("application/json"));
        let span = span(&request);
        let answer = within(by, self.answer(request))
            .instrument(span.clone())
            .await;
        match &answer {
            Ok(answer) if !answer.status.is_success() => {
                span.record("error.type", answer.status.as_str());
            }
            Err(Away::Unreachable) => {
                span.record("error.type", "unreachable");
            }
            Ok(_) | Err(Away::Unreadable) => {}
        }
        answer.and_then(|answer| {
            let not_now = answer.status.is_server_error()
                || answer.status == StatusCode::REQUEST_TIMEOUT
                || answer.status == StatusCode::TOO_MANY_REQUESTS;
            if not_now {
                Err(Away::Unreachable)
            } else {
                Ok(answer)
            }
        })
    }

    /// Returns the issuer's answer to `request`, its body read whole up to [`MOST`] bytes, and records its status on the span that the asking is in.
    async fn answer(&self, request: Request<String>) -> Result<Answer, Away> {
        let answer = self
            .client
            .request(request)
            .await
            .map_err(|_| Away::Unreachable)?;
        let (parts, body) = answer.into_parts();
        Span::current().record("http.response.status_code", parts.status.as_u16());
        let body = Limited::new(body, MOST).collect().await.map_err(|cut| {
            if cut.is::<LengthLimitError>() {
                Away::Unreadable
            } else {
                Away::Unreachable
            }
        })?;
        Ok(Answer {
            status: parts.status,
            body: body.to_bytes().to_vec(),
        })
    }
}

impl Issuer for OpenIdIssuer {
    async fn begin(&self, asked: &Asked) -> Result<SignInAddress, Away> {
        let by = Instant::now() + LONGEST;
        let address = &within(by, self.description(by)).await?.sign_in;
        let query = Serializer::new(String::new())
            .extend_pairs([
                ("response_type", "code"),
                ("client_id", &self.program.client),
                ("redirect_uri", &self.program.back),
                ("scope", SCOPE),
                ("state", asked.state.written()),
                ("nonce", asked.nonce.written()),
                ("code_challenge", asked.challenge.written()),
                ("code_challenge_method", "S256"),
            ])
            .finish();
        let joined = if address.query().is_some() { '&' } else { '?' };
        Ok(SignInAddress::new(format!("{address}{joined}{query}")))
    }

    async fn exchange(
        &self,
        code: &IssuerCode,
        verifier: &Verifier,
    ) -> Result<Claims, NotExchanged> {
        let by = Instant::now() + LONGEST;
        within(by, async {
            let description = self.description(by).await?;
            let token = self.token(description, code, verifier, by).await?;
            self.claims(description, &Token::read(&token)?, by).await
        })
        .await
    }
}

/// What an issuer gives for a code. It gives further tokens too, which the program has no use for and does not read.
#[derive(Deserialize)]
struct Given {
    /// The identity token.
    id_token: String,
}

/// An issuer's refusal of an exchange.
#[derive(Deserialize)]
struct Refusal {
    /// Its code, one of the closed list of RFC 6749, section 5.2, <https://www.rfc-editor.org/rfc/rfc6749#section-5.2>.
    error: String,
}

/// Returns what `body`, the answer of an issuer that gave no token, says that it refused; where it is no refusal of the standard's, no issuer gave it.
fn refused(body: &[u8]) -> NotExchanged {
    let refusal: Option<Refusal> = serde_json::from_slice(body).ok();
    match refusal.as_ref().map(|refusal| refusal.error.as_str()) {
        Some("invalid_grant") => NotExchanged::Refused(Refused::Code),
        Some(
            "invalid_client"
            | "invalid_request"
            | "invalid_scope"
            | "unauthorized_client"
            | "unsupported_grant_type",
        ) => NotExchanged::Refused(Refused::Program),
        _ => NotExchanged::Away(Away::Unreadable),
    }
}

/// Returns what `asking` answers, or that the issuer is unreachable where it has not answered by the instant `by`.
async fn within<T, F: From<Away>>(
    by: Instant,
    asking: impl Future<Output = Result<T, F>>,
) -> Result<T, F> {
    timeout_at(by, asking)
        .await
        .unwrap_or_else(|_| Err(Away::Unreachable.into()))
}

/// Returns the span of one call to the issuer, whose fields are named as OpenTelemetry's semantic conventions name those of a client of HTTP. It is named by the method alone, since its path is the issuer's to choose; and in place of the address that was asked, `url.full`, it holds the path, `url.template`, which the issuer's configuration gives and which holds no value of a person. The answer's status and the failure's type are recorded on it once known.
///
/// It is opened at `debug`, since a call outward is detail that an operator asks for.
fn span(request: &Request<String>) -> Span {
    /// The span of a call by the method `$method`, its name and its field, whose two have to be one literal.
    macro_rules! called {
        ($method:literal, $address:expr) => {
            tracing::debug_span!(
                $method,
                "http.request.method" = $method,
                "server.address" = $address.host(),
                "server.port" = port($address),
                "url.template" = $address.path(),
                "http.response.status_code" = tracing::field::Empty,
                "error.type" = tracing::field::Empty,
            )
        };
    }
    let address = request.uri();
    if request.method() == Method::POST {
        called!("POST", address)
    } else {
        called!("GET", address)
    }
}

/// Returns the port that `address` names, or its scheme's where it names none.
fn port(address: &Uri) -> u16 {
    address
        .port_u16()
        .unwrap_or(if address.scheme() == Some(&Scheme::HTTP) {
            80
        } else {
            443
        })
}

/// Returns the crypto library that HTTPS is spoken with.
#[expect(
    deprecated,
    reason = "the library calls its `ring` provider deprecated for having no post-quantum key exchange; `ring` is the build's one crypto library, and a code or a token that is read off the wire years later opens nothing"
)]
fn crypto() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}
