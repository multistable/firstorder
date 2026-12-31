// SPDX-License-Identifier: Apache-2.0
//! An issuer that speaks `OpenID` Connect, asked over HTTPS: where a browser goes to be signed in, and what the code that it brings back is worth. Each question to it is the program's one call outward for it, never made a second time by itself, and a span of its own; nothing here writes a log line.
//!
//! What an issuer says of itself, its description and its keys, is read once for all who ask and kept in memory, by readings that are the program's own and no asker's. The one clock that is read is the runtime's own, which says how long an answer has taken and how long ago the keys were read again, and never what the time is.

mod description;
mod keys;
mod reading;
mod token;

use std::fmt::{self, Display, Formatter};
use std::sync::Arc;
use std::time::Duration;

use access_domain::sign_in::{self, Asked, Claims, Expected, Verifier};
use access_ports::{Away, Issuer, IssuerCode, NotExchanged, Refused, SignInAddress};
use form_urlencoded::Serializer;
use http::header::{ACCEPT, CONTENT_TYPE};
use http::uri::Scheme;
use http::{HeaderValue, Method, Request, StatusCode, Uri};
use http_body_util::{BodyExt as _, LengthLimitError, Limited};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use rustls::crypto::CryptoProvider;
use serde::Deserialize;
use tokio::time::{Instant, timeout_at};
use tracing::{Instrument as _, Span};

pub use description::safe_address;
use description::{Description, well_known};
use keys::Keys;
use reading::Kept;
use token::Token;

/// How long a person waits for the issuer at the most, however many questions what they ask comes to and whatever reading they wait for, with nothing on their screen; and how long a reading has to its end, whoever waits for it.
const LONGEST: Duration = Duration::from_secs(10);

/// How many bytes of an answer are read. A description, a set of keys and one person's tokens are each a few thousand; past this an answer is no issuer's, and the program's memory is not its sender's to fill.
const MOST: usize = 256 * 1024;

/// What a sign-in asks the issuer to say: who the person is, and their address.
const SCOPE: &str = "openid email";

/// An issuer that speaks `OpenID` Connect, which knows this program as a client with no secret, one that proves by a verifier that it began what it ends.
#[derive(Debug)]
pub struct OpenIdIssuer {
    /// Its name, which its description must give, character by character.
    name: sign_in::Issuer,
    /// This program, by the id that it knows it by.
    client: sign_in::Client,
    /// The address that it sends a browser back to, character by character as it was given it.
    back: String,
    /// The address at which it describes itself.
    well_known: Uri,
    /// What asks it.
    asker: Asker,
    /// Its description.
    description: Kept<Description>,
    /// Its keys.
    keys: Kept<Keys>,
}

/// What asks an issuer over HTTP: a client that follows no redirect, keeps no connection and asks nothing a second time. A clone is another handle on the same one.
#[derive(Clone, Debug)]
struct Asker(legacy::Client<HttpsConnector<HttpConnector>, String>);

/// Why an issuer cannot be asked at all, as the program is set up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbuilt {
    /// The issuer's name is no address of `https`, or of `http` at a loopback address, written as an address, so that what is sent there could be read or changed on the way; or it has a query or a fragment, which no issuer's name has, so that what is asked would not be the address that it describes itself at.
    Address,
    /// The machine has no roots of trust that can be read, as the sentence of the library's error says.
    Roots(String),
}

impl Display for Unbuilt {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address => formatter.write_str(
                "The issuer's name is no address of https, nor of http at a loopback address, written as an address, or it has a query or a fragment",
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
    /// The body, whole; or why the issuer is away though it answered, where its status says that it cannot answer now, or its body did not come whole or is past what is read.
    body: Result<Vec<u8>, Away>,
}

impl OpenIdIssuer {
    /// Returns the issuer that `expected` names, asked as the client that `expected` names, which sends a browser back to `back`. It is asked nothing yet. Its tokens are judged by `expected` too, so that whom the program asks, and as whom, is what it then takes a token from and for.
    ///
    /// # Errors
    ///
    /// The case of [`Unbuilt`] that holds.
    pub fn new(expected: &Expected, back: String) -> Result<Self, Unbuilt> {
        let well_known = well_known(&expected.issuer).ok_or(Unbuilt::Address)?;
        let connector = HttpsConnectorBuilder::new()
            .with_provider_and_native_roots(crypto())
            .map_err(|error| Unbuilt::Roots(error.to_string()))?
            .https_or_http()
            .enable_http1()
            .build();
        let asking = legacy::Client::builder(TokioExecutor::new())
            .retry_canceled_requests(false)
            .pool_max_idle_per_host(0)
            .build(connector);
        Ok(Self {
            name: expected.issuer.clone(),
            client: expected.client.clone(),
            back,
            well_known,
            asker: Asker(asking),
            description: Kept::nothing(),
            keys: Kept::nothing(),
        })
    }

    /// Returns the issuer's description, by the reading that others wait for or by one of its own, where the program does not hold it yet.
    async fn description(&self) -> Result<Arc<Description>, Away> {
        self.description
            .first(|by| {
                let asker = self.asker.clone();
                let (at, name) = (self.well_known.clone(), self.name.clone());
                async move {
                    let body = asker.read(&at, by).await?;
                    Description::read(&body, &name).ok_or(Away::Unreadable)
                }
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
                ("redirect_uri", &self.back),
                ("client_id", self.client.as_str()),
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
        let answer = self.asker.asked(request, by).await?;
        let body = answer.body?;
        if !answer.status.is_success() {
            return Err(refused(&body));
        }
        let given: Given = serde_json::from_slice(&body).map_err(|_| Away::Unreadable)?;
        Ok(given.id_token)
    }

    /// Returns what `token` says, where one of the issuer's keys signed it. Where none of those that the program holds is known to be the token's, they are read again, or were within the minute, and the token is judged by what was read then, once more and no further.
    async fn claims(
        &self,
        description: &Description,
        token: &Token<'_>,
    ) -> Result<Claims, NotExchanged> {
        let keys = self
            .keys
            .first(|by| self.published(description, by))
            .await?;
        match token.claims(&keys) {
            Err(why) if token.may_be_of_a_later_key(why) => {
                let keys = self
                    .keys
                    .again(|by| self.published(description, by))
                    .await?;
                Ok(token.claims(&keys)?)
            }
            told => Ok(told?),
        }
    }

    /// Returns the reading, which ends by `by`, of the keys that the issuer publishes now. It holds nothing of this adapter's own, since it may outlast whoever asked for it.
    fn published(
        &self,
        description: &Description,
        by: Instant,
    ) -> impl Future<Output = Result<Keys, Away>> + Send + use<> {
        let (asker, at) = (self.asker.clone(), description.keys.clone());
        async move {
            let body = asker.read(&at, by).await?;
            Keys::read(&body).ok_or(Away::Unreadable)
        }
    }
}

impl Asker {
    /// Returns what the issuer holds at `address`.
    async fn read(&self, address: &Uri, by: Instant) -> Result<Vec<u8>, Away> {
        let mut request = Request::new(String::new());
        *request.uri_mut() = address.clone();
        let answer = self.asked(request, by).await?;
        let body = answer.body?;
        if answer.status.is_success() {
            Ok(body)
        } else {
            Err(Away::Unreadable)
        }
    }

    /// Returns the issuer's answer to `request`, asked once and in a span of its own, and records on the span the type of the failure where the request failed: the status where it is no success, whatever its body, and `unreachable` where no whole answer came by `by`. An answer whose body the adapter cannot read is no failure of the request, so the span records none for it, as OpenTelemetry's semantic conventions ask.
    async fn asked(&self, mut request: Request<String>, by: Instant) -> Result<Answer, Away> {
        request
            .headers_mut()
            .insert(ACCEPT, HeaderValue::from_static("application/json"));
        let span = span(&request);
        let answer = within(by, self.answer(request))
            .instrument(span.clone())
            .await;
        let failed = match &answer {
            Ok(answer) if !answer.status.is_success() => Some(answer.status.as_str()),
            Ok(answer) if answer.body == Err(Away::Unreachable) => Some("unreachable"),
            Err(Away::Unreachable) => Some("unreachable"),
            Ok(_) | Err(Away::Unreadable) => None,
        };
        if let Some(failed) = failed {
            span.record("error.type", failed);
        }
        answer
    }

    /// Returns the issuer's answer to `request`, and records its status on the span that the asking is in. The status is judged before the body: an issuer that says that it cannot answer now, by one of 500 or above, 408 or 429, is as unreachable as one that says nothing, and no byte of what it sends beside is read, whatever it is; of any other, the body is read whole, up to [`MOST`] bytes.
    async fn answer(&self, request: Request<String>) -> Result<Answer, Away> {
        let answer = self
            .0
            .request(request)
            .await
            .map_err(|_| Away::Unreachable)?;
        let (parts, body) = answer.into_parts();
        let status = parts.status;
        Span::current().record("http.response.status_code", status.as_u16());
        let not_now = status.is_server_error()
            || status == StatusCode::REQUEST_TIMEOUT
            || status == StatusCode::TOO_MANY_REQUESTS;
        let body = if not_now {
            Err(Away::Unreachable)
        } else {
            let read = Limited::new(body, MOST).collect().await;
            read.map(|body| body.to_bytes().to_vec()).map_err(|cut| {
                if cut.is::<LengthLimitError>() {
                    Away::Unreadable
                } else {
                    Away::Unreachable
                }
            })
        };
        Ok(Answer { status, body })
    }
}

impl Issuer for OpenIdIssuer {
    async fn begin(&self, asked: &Asked) -> Result<SignInAddress, Away> {
        let by = Instant::now() + LONGEST;
        let address = &within(by, self.description()).await?.sign_in;
        let query = Serializer::new(String::new())
            .extend_pairs([
                ("response_type", "code"),
                ("client_id", self.client.as_str()),
                ("redirect_uri", &self.back),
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
            let description = self.description().await?;
            let token = self.token(&description, code, verifier, by).await?;
            self.claims(&description, &Token::read(&token)?).await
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
