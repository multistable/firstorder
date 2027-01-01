// SPDX-License-Identifier: Apache-2.0
//! The clauses of asking an issuer: a browser is sent with what the issuer is to have of the request and with nothing else; a code is exchanged once, with its verifier, for what the token says; and an issuer that refuses, one that is away and a token that is not believed are told apart. The clauses of asking an issuer of workloads are in `workload`.

pub(super) mod workload;

use access_domain::sign_in::{Asked, Draws, Nonce, ask};

use crate::suite::given::{ORGANISATION, at, organisation, sure};
use crate::{Away, Issuer, IssuerCode, NotExchanged, Refused, Untrusted};

/// What a clause scripts an issuer to do, whatever it is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scripts {
    /// It gives an identity token of its own for the subject `subject`, which repeats `nonce`.
    Says {
        /// The issuer's own id for the person.
        subject: String,
        /// The nonce that the token repeats.
        nonce: Nonce,
    },
    /// It gives such a token, signed by a key that is not its own, under the id of one that is.
    Forges,
    /// It refuses the exchange, for this.
    Refuses(Refused),
    /// It answers nothing at all.
    Away,
}

/// What an issuer's tests hand each clause: a way to script the issuer as the clause says, and to read what it was then asked.
pub trait Issuers {
    /// The issuer under test.
    type Issuer: Issuer;

    /// Returns the issuer that does what `script` says.
    fn scripted(&self, script: Scripts) -> impl Future<Output = Self::Issuer>;

    /// Returns each code that `issuer` was asked to exchange, with the verifier that came with it, in the order asked.
    fn exchanged(&self, issuer: &Self::Issuer) -> impl Future<Output = Vec<(String, String)>>;
}

/// Returns a request to sign in to the suite's organisation, as it is asked, each of its four values written from 32 bytes of its own. An issuer's own tests take it too.
#[must_use]
pub fn asked() -> Asked {
    let draws = Draws {
        state: [1; 32],
        secret: [2; 32],
        nonce: [3; 32],
        verifier: [4; 32],
    };
    ask(&organisation(ORGANISATION), None, &draws, at(0, 0))
}

/// Returns the code `text`, as a return brings it. An issuer's own tests take it too.
#[must_use]
pub fn code(text: &str) -> IssuerCode {
    sure(IssuerCode::read(text), "an issuer's code")
}

/// A browser is sent to the issuer with what the issuer is to have of the request, and with nothing that it is not to have.
///
/// Scenario: an issuer is asked where to send the browser of a request.
///
/// Expected behavior:
/// - the address holds the request's state, its nonce and its verifier's challenge;
/// - it holds neither the verifier nor the browser's secret;
/// - its `Debug` writes `SignInAddress(…)`.
///
/// # Panics
///
/// Where the issuer does not do what the clause states, as an assertion does.
pub async fn a_browser_is_sent_with_what_the_issuer_is_to_have_alone(issuers: &impl Issuers) {
    let asked = asked();
    let issuer = issuers.scripted(Scripts::Refuses(Refused::Code)).await;

    let address = sure(issuer.begin(&asked).await, "begin");

    for given in [
        asked.state.written(),
        asked.nonce.written(),
        asked.challenge.written(),
    ] {
        assert!(
            address.written().contains(given),
            "the address holds {given}"
        );
    }
    for kept in [asked.request.verifier.written(), asked.secret.written()] {
        assert!(
            !address.written().contains(kept),
            "the address does not hold {kept}"
        );
    }
    assert_eq!(format!("{address:?}"), "SignInAddress(…)");
}

/// A code is exchanged once, with its verifier, for what the token of the issuer says.
///
/// Scenario: an issuer that gives a token for the subject `grace`, with the request's nonce, is asked to exchange a code by the request's verifier.
///
/// Expected behavior:
/// - the claims say that subject and that nonce;
/// - the issuer was asked for one exchange, of that code with that verifier.
///
/// # Panics
///
/// Where the issuer does not do what the clause states, as an assertion does.
pub async fn a_code_is_exchanged_once_with_its_verifier(issuers: &impl Issuers) {
    let asked = asked();
    let script = Scripts::Says {
        subject: "grace".to_owned(),
        nonce: asked.nonce.clone(),
    };
    let issuer = issuers.scripted(script).await;
    let verifier = &asked.request.verifier;

    let claims = sure(
        issuer.exchange(&code("a-code"), verifier).await,
        "an exchange",
    );

    assert_eq!(claims.subject.as_str(), "grace");
    assert_eq!(claims.nonce, Some(asked.nonce));
    assert_eq!(
        issuers.exchanged(&issuer).await,
        [("a-code".to_owned(), verifier.written().to_owned())]
    );
}

/// An issuer that refuses, one that is away and one whose token is not believed are three failures, and one that is away sends no browser anywhere.
///
/// Scenario: four issuers are each asked to exchange a code: one refuses the code, one the program, one gives a token that another key than its own signed, and one answers nothing, which is then asked where to send a browser too.
///
/// Expected behavior:
/// - the exchanges are refused as `Refused` for the code and for the program, as `Untrusted` for the signature, and as `Away`, unreachable;
/// - each of the three that answered was asked for one exchange, of the code with its verifier;
/// - the browser is sent nowhere, by the same `Away`.
///
/// # Panics
///
/// Where the issuer does not do what the clause states, as an assertion does.
pub async fn a_refusal_an_absence_and_a_token_not_believed_are_told_apart(issuers: &impl Issuers) {
    let asked = asked();
    let cases = [
        (
            Scripts::Refuses(Refused::Code),
            NotExchanged::Refused(Refused::Code),
        ),
        (
            Scripts::Refuses(Refused::Program),
            NotExchanged::Refused(Refused::Program),
        ),
        (
            Scripts::Forges,
            NotExchanged::Untrusted(Untrusted::Signature),
        ),
    ];
    let verifier = &asked.request.verifier;
    for (script, told) in cases {
        let issuer = issuers.scripted(script.clone()).await;

        let exchanged = issuer.exchange(&code("a-code"), verifier).await;

        assert_eq!(exchanged.err(), Some(told), "{script:?}");
        assert_eq!(
            issuers.exchanged(&issuer).await,
            [("a-code".to_owned(), verifier.written().to_owned())],
            "{script:?}"
        );
    }

    let away = issuers.scripted(Scripts::Away).await;
    let exchanged = away.exchange(&code("a-code"), verifier).await;

    let unreachable = NotExchanged::Away(Away::Unreachable);
    assert_eq!(exchanged.err(), Some(unreachable));
    assert_eq!(away.begin(&asked).await, Err(Away::Unreachable));
}
