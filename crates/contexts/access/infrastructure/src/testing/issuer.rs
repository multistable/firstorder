// SPDX-License-Identifier: Apache-2.0
//! The stand-in for an issuer: a small server on this machine that says of itself, publishes and gives what a test tells it to; the keys that sign its tokens, which each test makes anew; and the adapter that asks it, built as a cell's configuration would build it. The adapter's own tests take it, and those of the parts above that sign a person in.

use std::sync::{Arc, Mutex, PoisonError};

use access_domain::sign_in::{Client, Expected, Issuer};
use access_ports::suite::{asked, at};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::Timestamp;
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair as _};
use serde_json::{Value, json};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use crate::OpenIdIssuer;

/// The id by which the stand-in knows this program.
pub const CLIENT: &str = "firstorder";

/// The address that the stand-in sends a browser back to.
pub const BACK: &str = "https://board.example.com/back";

/// The path at which the stand-in describes itself.
pub const DESCRIPTION: &str = "/.well-known/openid-configuration";

/// The path of the stand-in's keys.
pub const KEYS: &str = "/keys";

/// The path at which the stand-in exchanges a code.
pub const EXCHANGE: &str = "/exchange";

/// What one address of the stand-in answers, which a test changes as it goes.
#[derive(Clone)]
struct Says(Arc<Mutex<ResponseTemplate>>);

impl Respond for Says {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// A stand-in for an issuer, which lives as long as this value.
pub struct StandIn {
    /// The server.
    server: MockServer,
    /// What it answers at each of its three paths.
    says: Vec<(&'static str, Says)>,
}

#[expect(
    clippy::expect_used,
    reason = "a stand-in for tests, which fails the test that asks of it what it does not have"
)]
impl StandIn {
    /// Returns a stand-in that describes itself, publishes `keys`, and gives no token yet.
    pub async fn publishing(keys: &[Value]) -> Self {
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

    /// Returns a stand-in for the issuer of a cluster, which publishes the key of `signer` and describes itself as [`StandIn::vouches`] says.
    pub async fn of_a_cluster(signer: &Signer) -> Self {
        let stand_in = Self::publishing(&[signer.published()]).await;
        stand_in.vouches();
        stand_in
    }

    /// Has the stand-in answer `answer` at `at`, one of its three paths, from now on.
    ///
    /// # Panics
    ///
    /// Where `at` is none of the three.
    pub fn answers(&self, at: &str, answer: ResponseTemplate) {
        let found = self.says.iter().find(|(path, _)| *path == at);
        let (_, says) = found.expect("The stand-in answers at no such path.");
        *says.0.lock().unwrap_or_else(PoisonError::into_inner) = answer;
    }

    /// Has `answers` answer at `at` from now on, before whatever the stand-in would.
    pub async fn answers_first(&self, at: &str, answers: impl Respond + 'static) {
        Mock::given(path(at))
            .respond_with(answers)
            .with_priority(1)
            .mount(&self.server)
            .await;
    }

    /// Has the stand-in publish `keys` from now on, and no other.
    pub fn publishes(&self, keys: &[Value]) {
        self.answers(KEYS, answer(200, &json!({ "keys": keys })));
    }

    /// Has the stand-in give `token` for each code from now on, beside a token of access, as an issuer does.
    pub fn gives(&self, token: &str) {
        let given = json!({"id_token": token, "access_token": "not-read", "token_type": "Bearer"});
        self.answers(EXCHANGE, answer(200, &given));
    }

    /// Returns the address of the stand-in, which is its name.
    #[must_use]
    pub fn address(&self) -> String {
        self.server.uri()
    }

    /// Returns the port that the stand-in listens at.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.server.address().port()
    }

    /// Returns what the stand-in says of itself, for a test to change.
    #[must_use]
    pub fn described(&self) -> Value {
        let name = self.address();
        json!({
            "issuer": name,
            "authorization_endpoint": format!("{name}/sign-in"),
            "token_endpoint": format!("{name}{EXCHANGE}"),
            "jwks_uri": format!("{name}{KEYS}"),
            "response_types_supported": ["code"],
        })
    }

    /// Has the stand-in describe itself from now on with the addresses under the names `members` at the server whose address is `at`, and each other as it was.
    ///
    /// # Panics
    ///
    /// Where the stand-in says no text of itself under one of `members`.
    pub fn describes(&self, at: &str, members: &[&str]) {
        let mut described = self.described();
        for member in members {
            let own = described.get_mut(*member);
            let own = own.expect("The stand-in says no such thing of itself.");
            let text = own.as_str().expect("What it says is no text.");
            *own = json!(text.replace(&self.address(), at));
        }
        self.answers(DESCRIPTION, answer(200, &described));
    }

    /// Has the stand-in describe itself from now on as a cluster does, which vouches for the programs that it runs and signs nobody in: it says where its keys are, and of signing in a text that is no address, and nothing of a code.
    pub fn vouches(&self) {
        let name = self.address();
        let described = json!({
            "issuer": name,
            "authorization_endpoint": "urn:kubernetes:programmatic_authorization",
            "jwks_uri": format!("{name}{KEYS}"),
            "response_types_supported": ["id_token"],
        });
        self.answers(DESCRIPTION, answer(200, &described));
    }

    /// Returns the claims of a token that the stand-in gives the workload `subject` for `audience`, as a cluster writes them: issued at `issued`, a number of seconds since the Unix epoch, taken from then on, and ending an hour later.
    #[must_use]
    pub fn workload(&self, subject: &str, audience: &str, issued: i64) -> Value {
        json!({
            "iss": self.address(),
            "sub": subject,
            "aud": [audience],
            "iat": issued,
            "nbf": issued,
            "exp": issued + 3600,
        })
    }

    /// Returns what a cell that trusts the stand-in expects of its tokens, as [`expected`] says.
    #[must_use]
    pub fn expected(&self) -> Expected {
        expected(&self.address())
    }

    /// Returns the adapter that asks the stand-in, which has asked it nothing yet.
    #[must_use]
    pub fn issuer(&self) -> OpenIdIssuer {
        issuer(&self.address())
    }

    /// Returns each request that the stand-in was sent at `at`, in the order sent.
    ///
    /// # Panics
    ///
    /// Never: the server keeps what it is sent, unless it is told not to.
    pub async fn sent(&self, at: &str) -> Vec<Request> {
        let sent = self.server.received_requests().await;
        let mut sent = sent.expect("The server keeps what it is sent.");
        sent.retain(|request| request.url.path() == at);
        sent
    }

    /// Returns how many times the stand-in was asked at `at`.
    pub async fn times(&self, at: &str) -> usize {
        self.sent(at).await.len()
    }

    /// Returns the claims of a token for `grace` that the stand-in gives for the suite's request, whole and within its time, for a test to change.
    #[must_use]
    pub fn claims(&self) -> Value {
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

/// A key of the stand-in, on the curve P-256, with its private half.
pub struct Signer {
    /// Its id.
    id: String,
    /// Both halves.
    pair: EcdsaKeyPair,
}

#[expect(
    clippy::expect_used,
    reason = "a key for tests, which fails the test where the machine gives no random bytes"
)]
impl Signer {
    /// Returns a new key whose id is `id`.
    ///
    /// # Panics
    ///
    /// Where the machine gives no random bytes.
    #[must_use]
    pub fn new(id: &str) -> Self {
        let random = SystemRandom::new();
        let method = &ECDSA_P256_SHA256_FIXED_SIGNING;
        let made = EcdsaKeyPair::generate_pkcs8(method, &random).expect("A key was not made.");
        let pair = EcdsaKeyPair::from_pkcs8(method, made.as_ref(), &random);
        Self {
            id: id.to_owned(),
            pair: pair.expect("The key that was made does not read."),
        }
    }

    /// Returns its public half, as the stand-in publishes it, for a test to change.
    ///
    /// # Panics
    ///
    /// Never: the public half is one byte that says its form, and two coordinates of 32 bytes.
    #[must_use]
    pub fn published(&self) -> Value {
        let public = self.pair.public_key().as_ref();
        let (_, point) = public.split_first().expect("The public half is empty.");
        let (x, y) = point.split_at(32);
        json!({
            "kty": "EC", "crv": "P-256", "kid": self.id, "use": "sig", "alg": "ES256",
            "x": part(x), "y": part(y),
        })
    }

    /// Returns the token of `claims` that names this key and that it signs.
    ///
    /// # Panics
    ///
    /// As [`Signer::signs`] does.
    #[must_use]
    pub fn token(&self, claims: &Value) -> String {
        let header = json!({"alg": "ES256", "kid": self.id});
        self.signs(&header.to_string(), &claims.to_string())
    }

    /// Returns the token of the texts `header` and `claims`, whatever they say, that this key signs by its own method.
    ///
    /// # Panics
    ///
    /// Where the machine gives no random bytes.
    #[must_use]
    pub fn signs(&self, header: &str, claims: &str) -> String {
        let signed = format!("{}.{}", part(header), part(claims));
        let signature = self.pair.sign(&SystemRandom::new(), signed.as_bytes());
        let signature = signature.expect("The key signed nothing.");
        format!("{signed}.{}", part(signature))
    }
}

/// Returns an answer of `status` whose body is `body`.
#[must_use]
pub fn answer(status: u16, body: &Value) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_raw(body.to_string(), "application/json")
}

/// Returns `text` as a part of a token.
#[must_use]
pub fn part(text: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(text)
}

/// Returns the instant `seconds` after the suite's start, as a token writes it.
#[must_use]
pub fn seconds(seconds: i64) -> i64 {
    Timestamp::from(at(seconds, 0)).as_second()
}

/// Returns what a cell that trusts the issuer whose name is `name` expects of its tokens: that they are from it, for this program as the stand-in knows it, with nothing required beside.
///
/// # Panics
///
/// Where `name` is empty.
#[must_use]
#[expect(
    clippy::expect_used,
    reason = "a helper of tests, whose names are written to read"
)]
pub fn expected(name: &str) -> Expected {
    Expected {
        issuer: Issuer::read(name).expect("The issuer's name does not read."),
        client: Client::read(CLIENT).expect("The program's id does not read."),
        required: Vec::new(),
    }
}

/// Returns the adapter that asks the issuer whose name is `name`, as this program, by what [`expected`] says of it.
///
/// # Panics
///
/// Where `name` is no address that an issuer is asked at.
#[must_use]
#[expect(
    clippy::expect_used,
    reason = "a helper of tests, whose names are written to read"
)]
pub fn issuer(name: &str) -> OpenIdIssuer {
    OpenIdIssuer::new(&expected(name), BACK.to_owned()).expect("The issuer is not built.")
}
