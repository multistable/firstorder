// SPDX-License-Identifier: Apache-2.0
//! An issuer that speaks `OpenID` Connect, held to its port's suite and to laws 41 to 47 of `docs/spec/access.md`, against a stand-in for an issuer on this machine, which signs with keys of its own; and, in `clusters`, the issuers of workloads, held to theirs.

#[cfg(test)]
mod addresses;
#[cfg(test)]
mod clusters;
#[cfg(test)]
mod gate;
#[cfg(test)]
mod read;
#[cfg(test)]
mod reading;
#[cfg(test)]
mod told;

use std::sync::Arc;
use std::time::Duration;

use access_domain::sign_in::{Asked, Claims, NotProven, Proven, Return, Use, Verifier, judge};
use access_ports::suite::{self, Issuers, Scripts, asked, at, email};
use access_ports::{Away, Issuer, IssuerCode, NotExchanged, Refused, SignInAddress, Untrusted};
use firstorder_access_infrastructure::testing::issuer::{
    self as stand_in, BACK, CLIENT, DESCRIPTION, EXCHANGE, KEYS, Signer, StandIn, answer, part,
    seconds,
};
use firstorder_access_infrastructure::{OpenIdIssuer, Unbuilt};
use ring::hmac;
use serde_json::json;
use tokio::sync::Notify;
use tokio::time::Instant;
use wiremock::{Request, Respond, ResponseTemplate};

use gate::{Gate, exchange, later};

/// How many bytes of an answer the adapter reads.
const MOST: usize = 256 * 1024;

/// The issuer under test, with the stand-in that it asks, which lives as long as it.
struct Served {
    /// The stand-in.
    stand_in: StandIn,
    /// The issuer.
    issuer: OpenIdIssuer,
}

impl Issuer for Served {
    async fn begin(&self, asked: &Asked) -> Result<SignInAddress, Away> {
        self.issuer.begin(asked).await
    }

    async fn exchange(
        &self,
        code: &IssuerCode,
        verifier: &Verifier,
    ) -> Result<Claims, NotExchanged> {
        self.issuer.exchange(code, verifier).await
    }
}

/// What the adapter's tests hand the suite: a stand-in that does what a clause scripts, and says what it was sent.
struct OnTheStandIn;

impl Issuers for OnTheStandIn {
    type Issuer = Served;

    async fn scripted(&self, script: Scripts) -> Served {
        let signer = Signer::new("one");
        let stand_in = StandIn::publishing(&[signer.published()]).await;
        let refuses = |code: &str| {
            stand_in.answers(EXCHANGE, answer(400, &json!({ "error": code })));
        };
        let mut issuer = stand_in.issuer();
        match script {
            Scripts::Says { subject, nonce } => {
                let mut claims = stand_in.claims();
                claims["sub"] = json!(subject);
                claims["nonce"] = json!(nonce.written());
                stand_in.gives(&signer.token(&claims));
            }
            Scripts::Forges => {
                stand_in.gives(&Signer::new("one").token(&stand_in.claims()));
            }
            Scripts::Refuses(Refused::Code) => refuses("invalid_grant"),
            Scripts::Refuses(Refused::Program) => refuses("invalid_client"),
            // Nothing listens at this port.
            Scripts::Away => issuer = stand_in::issuer("http://127.0.0.1:1"),
        }
        Served { stand_in, issuer }
    }

    async fn exchanged(&self, issuer: &Served) -> Vec<(String, String)> {
        let sent = issuer.stand_in.sent(EXCHANGE).await;
        let named = |form: &[(String, String)], name: &str| {
            let (_, value) = form.iter().find(|(named, _)| named == name).unwrap();
            value.clone()
        };
        sent.iter()
            .map(form)
            .map(|form| (named(&form, "code"), named(&form, "code_verifier")))
            .collect()
    }
}

/// Returns the form that `request` holds, each name with its value.
fn form(request: &Request) -> Vec<(String, String)> {
    form_urlencoded::parse(&request.body).into_owned().collect()
}

/// Returns `pairs`, each a name and a value, as a form or a query holds them.
fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

/// A browser is sent to the issuer with what the issuer is to have of the request, and with nothing that it is not to have.
///
/// Scenario: the suite's clause of that name, on the stand-in.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_browser_is_sent_with_what_the_issuer_is_to_have_alone() {
    suite::a_browser_is_sent_with_what_the_issuer_is_to_have_alone(&OnTheStandIn).await;
}

/// A code is exchanged once, with its verifier, for what the token of the issuer says.
///
/// Scenario: the suite's clause of that name, on the stand-in, which signs the token with the one key that it publishes.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_code_is_exchanged_once_with_its_verifier() {
    suite::a_code_is_exchanged_once_with_its_verifier(&OnTheStandIn).await;
}

/// An issuer that refuses, one that is away and one whose token is not believed are three failures.
///
/// Scenario: the suite's clause of that name, on the stand-in, which answers `invalid_grant` and `invalid_client`, gives a token that another key signed under the id of its own, and listens at no port.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_refusal_an_absence_and_a_token_not_believed_are_told_apart() {
    suite::a_refusal_an_absence_and_a_token_not_believed_are_told_apart(&OnTheStandIn).await;
}

/// What the issuer is sent is what the code flow with a proof key asks, and no more: no secret of the program goes with it, since it has none.
///
/// Scenario: a browser is sent to a stand-in whose address for that holds a query of its own, and a code is exchanged there.
///
/// Expected behavior:
/// - the browser goes to that address, its own query kept, with the eight parameters of the request, the method of its challenge `S256`;
/// - the exchange is one form of five fields, the verifier among them, with no header that names the program.
#[tokio::test]
async fn an_issuer_is_sent_what_the_code_flow_asks_and_no_secret() {
    let stand_in = StandIn::publishing(&[]).await;
    let mut described = stand_in.described();
    let own = format!("{}/sign-in?pool=one", stand_in.address());
    described["authorization_endpoint"] = json!(own);
    stand_in.answers(DESCRIPTION, answer(200, &described));
    let issuer = stand_in.issuer();
    let asked = asked();

    let address = issuer.begin(&asked).await.unwrap();
    exchange(&issuer).await.unwrap_err();

    let (at, query) = address.written().split_once('?').unwrap();
    let query: Vec<_> = form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .collect();
    assert_eq!(at, format!("{}/sign-in", stand_in.address()));
    let expected = owned(&[
        ("pool", "one"),
        ("response_type", "code"),
        ("client_id", CLIENT),
        ("redirect_uri", BACK),
        ("scope", "openid email"),
        ("state", asked.state.written()),
        ("nonce", asked.nonce.written()),
        ("code_challenge", asked.challenge.written()),
        ("code_challenge_method", "S256"),
    ]);
    assert_eq!(query, expected);
    let sent = stand_in.sent(EXCHANGE).await;
    let expected = owned(&[
        ("grant_type", "authorization_code"),
        ("code", "a-code"),
        ("redirect_uri", BACK),
        ("client_id", CLIENT),
        ("code_verifier", asked.request.verifier.written()),
    ]);
    assert_eq!(sent.iter().map(form).collect::<Vec<_>>(), [expected]);
    assert_eq!(sent[0].method.as_str(), "POST");
    assert!(!sent[0].headers.contains_key("authorization"));
}

/// Why a token does not say who a person is: the adapter does not believe it, or the domain takes its claims for no proof.
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    /// It gives no claims.
    NotExchanged(NotExchanged),
    /// Its claims prove nothing for this request.
    NotProven(NotProven),
}

/// Returns what the token that `stand_in` gives proves for the suite's request: what `issuer` reads of it, as the domain judges it at the suite's start.
async fn proven(stand_in: &StandIn, issuer: &OpenIdIssuer) -> Result<Proven, Refusal> {
    let claims = exchange(issuer).await.map_err(Refusal::NotExchanged)?;
    let asked = asked();
    let back = Return {
        state: asked.state,
        secret: Some(asked.secret),
    };
    let returned = asked
        .request
        .returned(Use::Unused, &back, at(0, 0))
        .unwrap();
    judge(claims, &stand_in.expected(), &returned, at(0, 0)).map_err(Refusal::NotProven)
}

/// Returns each token that a sign-in refuses, with what it is and its refusal: `signer` is the key that `stand_in` publishes.
fn refused(stand_in: &StandIn, signer: &Signer) -> Vec<(&'static str, String, Refusal)> {
    let changed = |name: &str, value| {
        let mut claims = stand_in.claims();
        claims[name] = value;
        signer.token(&claims)
    };
    let whole = stand_in.claims().to_string();
    let header = |method: &str| json!({"alg": method, "kid": "one"}).to_string();
    let unsigned = format!("{}.{}.", part(header("none")), part(&whole));
    // Whoever reads the published key can make this one, where a token chooses its method.
    let symmetric = format!("{}.{}", part(header("HS256")), part(&whole));
    let public = hmac::Key::new(hmac::HMAC_SHA256, signer.published().to_string().as_bytes());
    let mac = part(hmac::sign(&public, symmetric.as_bytes()));
    let untrusted = |why| Refusal::NotExchanged(NotExchanged::Untrusted(why));
    vec![
        (
            "signed by a key that the issuer does not publish",
            Signer::new("two").token(&stand_in.claims()),
            untrusted(Untrusted::UnknownKey),
        ),
        (
            "signed by such a key, under the id of one that it publishes",
            Signer::new("one").token(&stand_in.claims()),
            untrusted(Untrusted::Signature),
        ),
        (
            "signed by such a key under that id, with claims that are no object",
            Signer::new("one").signs(&header("ES256"), "[]"),
            untrusted(Untrusted::Signature),
        ),
        (
            "of another audience",
            changed("aud", json!("another-program")),
            Refusal::NotProven(NotProven::Audience),
        ),
        (
            "of this program's audience and of another beside it",
            changed("aud", json!([CLIENT, "zeta"])),
            Refusal::NotProven(NotProven::Audience),
        ),
        (
            "of this program's audience, and issued to another program",
            changed("azp", json!("zeta")),
            Refusal::NotProven(NotProven::Audience),
        ),
        (
            "past its time",
            changed("exp", json!(seconds(0))),
            Refusal::NotProven(NotProven::Ended),
        ),
        (
            "with another nonce",
            changed("nonce", json!(asked().request.verifier.written())),
            Refusal::NotProven(NotProven::Nonce),
        ),
        (
            "with no signature",
            unsigned,
            untrusted(Untrusted::Unsigned),
        ),
        (
            "signed by the key, and said to be by a method that the key is not of",
            signer.signs(&header("RS256"), &whole),
            untrusted(Untrusted::Method),
        ),
        (
            "signed by a symmetric method, with the published key for its secret",
            format!("{symmetric}.{mac}"),
            untrusted(Untrusted::Method),
        ),
        (
            "of another use than to say who a person is",
            changed("token_use", json!("access")),
            untrusted(Untrusted::NotIdentity),
        ),
    ]
}

/// A token of the issuer's, for this program, in its time and in answer to the request says who the person is, and each other is refused by a code of its own.
///
/// Scenario: a stand-in that publishes one key gives a whole token, and then each token of the table, each with one thing wrong; what the issuer under test reads of it is judged for the request.
///
/// Expected behavior:
/// - the whole token proves the subject `grace` and the address that the issuer verified;
/// - each other is refused by the code that the table gives it.
#[tokio::test]
async fn a_token_with_one_thing_wrong_is_refused_by_its_own_code() {
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let issuer = stand_in.issuer();
    stand_in.gives(&signer.token(&stand_in.claims()));

    let whole = proven(&stand_in, &issuer).await.unwrap();

    assert_eq!(whole.identity().subject.as_str(), "grace");
    assert_eq!(whole.verified(), Some(&email("grace@example.com")));
    for (what, token, why) in refused(&stand_in, &signer) {
        stand_in.gives(&token);

        assert_eq!(proven(&stand_in, &issuer).await, Err(why), "{what}");
    }
}

/// An answer that says that it was asked for, and then does not come.
struct Never(Arc<Notify>);

impl Respond for Never {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        self.0.notify_one();
        ResponseTemplate::new(200).set_delay(Duration::from_secs(3600))
    }
}

/// An issuer that does not answer within ten seconds is away, whichever of its three addresses is silent, and nobody is refused for it.
///
/// Scenario: three stand-ins, each silent at one of its addresses, its description, its exchange or its keys, are each asked to exchange a code; once the silent address is asked, the test's clock runs on to the next instant that anything waits for.
///
/// Expected behavior:
/// - each is told as unreachable;
/// - each is told so ten seconds after it was asked.
#[tokio::test]
async fn an_issuer_silent_for_ten_seconds_is_away() {
    for silent in [DESCRIPTION, EXCHANGE, KEYS] {
        let signer = Signer::new("one");
        let stand_in = StandIn::publishing(&[signer.published()]).await;
        stand_in.gives(&signer.token(&stand_in.claims()));
        let heard = Arc::new(Notify::new());
        stand_in
            .answers_first(silent, Never(Arc::clone(&heard)))
            .await;
        let issuer = stand_in.issuer();
        let began = Instant::now();

        let (told, ()) = tokio::join!(exchange(&issuer), async {
            heard.notified().await;
            tokio::time::pause();
        });

        assert_eq!(told, Err(Away::Unreachable.into()), "{silent}");
        assert_eq!(began.elapsed().as_secs(), 10, "{silent}");
        tokio::time::resume();
    }
}

/// All that one exchange comes to has ten seconds, and not each question of it ten.
///
/// Scenario: a stand-in describes itself six seconds after it was asked, and is then asked to exchange a code, which it would do six seconds later.
///
/// Expected behavior:
/// - it is told as unreachable, ten seconds after the exchange began.
#[tokio::test]
async fn an_exchange_has_ten_seconds_for_all_that_it_asks() {
    let stand_in = StandIn::publishing(&[]).await;
    let gate = Gate::before(&stand_in).await;
    stand_in.describes(&gate.address(), &["issuer", "token_endpoint"]);
    let issuer = stand_in::issuer(&gate.address());
    let began = Instant::now();

    let (told, _held) = tokio::join!(exchange(&issuer), async {
        let question = gate.asked().await;
        later(6).await;
        question.passes().await;
        let question = gate.asked().await;
        tokio::time::pause();
        question
    });

    assert_eq!(told, Err(Away::Unreachable.into()));
    assert_eq!(began.elapsed().as_secs(), 10);
}

/// A code whose answer is broken off is not sent again: nobody knows whether the issuer took it.
///
/// Scenario: a stand-in is asked twice to exchange a code, and each time is sent it whole; the connection is closed the first time before anything of the answer has come, and the second in the middle of its body.
///
/// Expected behavior:
/// - each time it is told as unreachable;
/// - each time the stand-in was asked for one exchange.
#[tokio::test]
async fn a_code_whose_answer_is_broken_off_is_sent_once() {
    for last in ["", "access_token"] {
        let signer = Signer::new("one");
        let stand_in = StandIn::publishing(&[signer.published()]).await;
        stand_in.gives(&signer.token(&stand_in.claims()));
        let gate = Gate::before(&stand_in).await;
        stand_in.describes(&gate.address(), &["token_endpoint"]);
        let issuer = stand_in.issuer();

        let told = tokio::select! {
            told = exchange(&issuer) => told,
            never = async { loop { gate.asked().await.breaks_off(last).await } } => never,
        };

        assert_eq!(told, Err(Away::Unreachable.into()), "{last:?}");
        assert_eq!(stand_in.times(EXCHANGE).await, 1, "{last:?}");
    }
}

/// An issuer whose name is no address that only it can read, or none that it could describe itself at, is not asked at all.
///
/// Scenario: an issuer is built for a name of `http` on another machine, for one of `http` at `localhost`, which a resolver may answer with another machine's address, for one that is no address, and for one of `https` with a query and one with a fragment; then for one of `https`, and for one of `http` at a loopback address of each kind.
///
/// Expected behavior:
/// - the first five are refused for the address;
/// - the last three are built.
#[test]
fn an_issuer_that_anyone_could_answer_for_is_not_built() {
    let built = |name: &str| OpenIdIssuer::new(&stand_in::expected(name), BACK.to_owned()).err();

    for refused in [
        "http://issuer.example.com",
        "http://localhost:8080",
        "issuer",
        "https://issuer.example.com/one?pool=two",
        "https://issuer.example.com/one#two",
    ] {
        assert_eq!(built(refused), Some(Unbuilt::Address), "{refused}");
    }
    assert_eq!(built("https://issuer.example.com/one"), None);
    assert_eq!(built("http://127.0.0.1:8080"), None);
    assert_eq!(built("http://[::1]:8080"), None);
}

/// Returns an answer of `status` whose body is a page a byte longer than what the adapter reads.
fn long(status: u16) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_string("x".repeat(MOST + 1))
}

/// What the issuer refuses is told by the code that the standard gives it, and an answer that is no refusal of the standard's is an issuer away.
///
/// Scenario: a stand-in answers an exchange by each code of RFC 6749, section 5.2, by one that is none of them, by no code, by a redirect, by a success with no identity token, by 500, and by 503 with a page longer than what is read; then the exchange is asked at a port where nothing listens.
///
/// Expected behavior:
/// - `invalid_grant` is the code's, and the others of the standard are the program's;
/// - each other answer is unreadable, but for 500, 503 and the silent port, which are unreachable.
#[tokio::test]
async fn an_exchange_refused_is_told_by_the_standards_codes() {
    let stand_in = StandIn::publishing(&[]).await;
    let code = |code: &str| {
        answer(
            400,
            &json!({ "error": code, "error_description": "planted" }),
        )
    };
    let unreadable = NotExchanged::Away(Away::Unreadable);
    let unreachable = NotExchanged::Away(Away::Unreachable);
    let program = NotExchanged::Refused(Refused::Program);
    let moved = ResponseTemplate::new(307)
        .insert_header("location", format!("{}/moved", stand_in.address()));
    let cases = [
        (code("invalid_grant"), NotExchanged::Refused(Refused::Code)),
        (code("invalid_client"), program),
        (code("invalid_request"), program),
        (code("invalid_scope"), program),
        (code("unauthorized_client"), program),
        (code("unsupported_grant_type"), program),
        (code("another"), unreadable),
        (answer(400, &json!({})), unreadable),
        (moved, unreadable),
        (answer(200, &json!({"access_token": "one"})), unreadable),
        (ResponseTemplate::new(500), unreachable),
        (long(503), unreachable),
    ];
    let asked = stand_in.issuer();

    for (n, (given, told)) in cases.into_iter().enumerate() {
        stand_in.answers(EXCHANGE, given);
        assert_eq!(exchange(&asked).await, Err(told), "the answer {n}");
    }

    let silent = exchange(&stand_in::issuer("http://127.0.0.1:1")).await;
    assert_eq!(silent, Err(unreachable));
    assert_eq!(stand_in.times("/moved").await, 0);
}
