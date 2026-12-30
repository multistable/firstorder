// SPDX-License-Identifier: Apache-2.0
//! The stand-in for an issuer: a small server on this machine that says of itself, publishes and gives what a test tells it to; the keys that sign its tokens, which each test makes anew; and what the tests ask of it.

use std::sync::{Arc, Mutex};

use access_domain::sign_in::{Asked, Claims, Issuer};
use access_ports::suite::{asked, at, code};
use access_ports::{Issuer as _, NotExchanged};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use firstorder_access_infrastructure::{OpenIdIssuer, Program};
use jiff::Timestamp;
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair as _};
use serde_json::{Value, json};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

/// The id by which the stand-in knows this program.
pub(crate) const CLIENT: &str = "firstorder";

/// The address that the stand-in sends a browser back to.
pub(crate) const BACK: &str = "https://board.example.com/back";

/// The path at which the stand-in describes itself.
pub(crate) const DESCRIPTION: &str = "/.well-known/openid-configuration";

/// The path of the stand-in's keys.
pub(crate) const KEYS: &str = "/keys";

/// The path at which the stand-in exchanges a code.
pub(crate) const EXCHANGE: &str = "/exchange";

/// What one address of the stand-in answers, which a test changes as it goes.
#[derive(Clone)]
struct Says(Arc<Mutex<ResponseTemplate>>);

impl Respond for Says {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        self.0.lock().unwrap().clone()
    }
}

/// A stand-in for an issuer, which lives as long as this value.
pub(crate) struct StandIn {
    /// The server.
    server: MockServer,
    /// What it answers at each of its three paths.
    says: Vec<(&'static str, Says)>,
}

impl StandIn {
    /// Returns a stand-in that describes itself, publishes `keys`, and gives no token yet.
    pub(crate) async fn publishing(keys: &[Value]) -> Self {
        let server = MockServer::start().await;
        let mut says = Vec::new();
        for at in [DESCRIPTION, KEYS, EXCHANGE] {
            let answer = Says(Arc::new(Mutex::new(ResponseTemplate::new(503))));
            Mock::given(path(at))
                .respond_with(answer.clone())
                .mount(&server)
                .await;
            says.push((at, answer));
        }
        let stand_in = Self { server, says };
        stand_in.answers(DESCRIPTION, answer(200, &stand_in.described()));
        stand_in.publishes(keys);
        stand_in
    }

    /// Has the stand-in answer `answer` at `at` from now on.
    pub(crate) fn answers(&self, at: &str, answer: ResponseTemplate) {
        let (_, says) = self.says.iter().find(|(path, _)| *path == at).unwrap();
        *says.0.lock().unwrap() = answer;
    }

    /// Has `answers` answer at `at` from now on, before whatever the stand-in would.
    pub(crate) async fn answers_first(&self, at: &str, answers: impl Respond + 'static) {
        Mock::given(path(at))
            .respond_with(answers)
            .with_priority(1)
            .mount(&self.server)
            .await;
    }

    /// Has the stand-in publish `keys` from now on, and no other.
    pub(crate) fn publishes(&self, keys: &[Value]) {
        self.answers(KEYS, answer(200, &json!({ "keys": keys })));
    }

    /// Has the stand-in give `token` for each code from now on, beside a token of access, as an issuer does.
    pub(crate) fn gives(&self, token: &str) {
        let given = json!({"id_token": token, "access_token": "not-read", "token_type": "Bearer"});
        self.answers(EXCHANGE, answer(200, &given));
    }

    /// Returns the address of the stand-in, which is its name.
    pub(crate) fn address(&self) -> String {
        self.server.uri()
    }

    /// Returns the port that the stand-in listens at.
    pub(crate) fn port(&self) -> u16 {
        self.server.address().port()
    }

    /// Returns what the stand-in says of itself, for a test to change.
    pub(crate) fn described(&self) -> Value {
        let name = self.address();
        json!({
            "issuer": name,
            "authorization_endpoint": format!("{name}/sign-in"),
            "token_endpoint": format!("{name}{EXCHANGE}"),
            "jwks_uri": format!("{name}{KEYS}"),
            "response_types_supported": ["code"],
        })
    }

    /// Returns the issuer under test, which asks the stand-in and has asked it nothing yet.
    pub(crate) fn issuer(&self) -> OpenIdIssuer {
        issuer(&self.address())
    }

    /// Returns each request that the stand-in was sent at `at`, in the order sent.
    pub(crate) async fn sent(&self, at: &str) -> Vec<Request> {
        let mut sent = self.server.received_requests().await.unwrap();
        sent.retain(|request| request.url.path() == at);
        sent
    }

    /// Returns how many times the stand-in was asked at `at`.
    pub(crate) async fn times(&self, at: &str) -> usize {
        self.sent(at).await.len()
    }

    /// Returns the claims of a token for `grace` that the stand-in gives for the suite's request, whole and within its time, for a test to change.
    pub(crate) fn claims(&self) -> Value {
        json!({
            "iss": self.address(),
            "sub": "grace",
            "aud": CLIENT,
            "iat": seconds(0),
            "exp": seconds(3600),
            "nonce": asked().nonce.written(),
            "email": "grace@example.com",
            "email_verified": true,
        })
    }
}

/// Returns an answer of `status` whose body is `body`.
pub(crate) fn answer(status: u16, body: &Value) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_raw(body.to_string(), "application/json")
}

/// Returns the instant `seconds` after the suite's start, as a token writes it.
pub(crate) fn seconds(seconds: i64) -> i64 {
    Timestamp::from(at(seconds, 0)).as_second()
}

/// Returns the issuer under test whose name is `name`.
pub(crate) fn issuer(name: &str) -> OpenIdIssuer {
    let program = Program {
        client: CLIENT.to_owned(),
        back: BACK.to_owned(),
    };
    OpenIdIssuer::new(Issuer::read(name).unwrap(), program).unwrap()
}

/// Returns what `issuer` says of the code `a-code`, by the verifier of the suite's request.
pub(crate) async fn exchange(issuer: &OpenIdIssuer) -> Result<Claims, NotExchanged> {
    let Asked { request, .. } = asked();
    issuer.exchange(&code("a-code"), &request.verifier).await
}

/// Returns `text` as a part of a token.
pub(crate) fn part(text: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(text)
}

/// A key of the stand-in, on the curve P-256, with its private half.
pub(crate) struct Signer {
    /// Its id.
    id: String,
    /// Both halves.
    pair: EcdsaKeyPair,
}

impl Signer {
    /// Returns a new key whose id is `id`.
    pub(crate) fn new(id: &str) -> Self {
        let random = SystemRandom::new();
        let method = &ECDSA_P256_SHA256_FIXED_SIGNING;
        let made = EcdsaKeyPair::generate_pkcs8(method, &random).unwrap();
        Self {
            id: id.to_owned(),
            pair: EcdsaKeyPair::from_pkcs8(method, made.as_ref(), &random).unwrap(),
        }
    }

    /// Returns its public half, as the stand-in publishes it, for a test to change.
    pub(crate) fn published(&self) -> Value {
        let (x, y) = self.pair.public_key().as_ref()[1..].split_at(32);
        json!({
            "kty": "EC", "crv": "P-256", "kid": self.id, "use": "sig", "alg": "ES256",
            "x": part(x), "y": part(y),
        })
    }

    /// Returns the token of `claims` that names this key and that it signs.
    pub(crate) fn token(&self, claims: &Value) -> String {
        let header = json!({"alg": "ES256", "kid": self.id});
        self.signs(&header.to_string(), &claims.to_string())
    }

    /// Returns the token of the texts `header` and `claims`, whatever they say, that this key signs by its own method.
    pub(crate) fn signs(&self, header: &str, claims: &str) -> String {
        let signed = format!("{}.{}", part(header), part(claims));
        let signature = self
            .pair
            .sign(&SystemRandom::new(), signed.as_bytes())
            .unwrap();
        format!("{signed}.{}", part(signature))
    }
}
