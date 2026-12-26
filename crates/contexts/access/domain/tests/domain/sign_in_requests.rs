// SPDX-License-Identifier: Apache-2.0
//! A request to sign in: what each side is given when it is asked, how its values read back, and what a return is refused for, in order.

use firstorder_access_domain::sign_in::{
    Asked, Digest, Draws, InvitationCode, Nonce, NotDrawn, NotReturned, Request, RequestState,
    Return, Secret, Use, Verifier, ask,
};
use wire::Time;

use crate::checks::organisation;
use crate::tokens::{counted, hexadecimal};

/// The octets of the example of RFC 7636, appendix B, from which it makes its verifier.
const OCTETS: [u8; 32] = [
    116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212, 37, 77,
    105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121,
];

/// The characters of the example's octets, its verifier, which hold a `-` and a `_`.
const EXAMPLE: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";

/// The characters of the bytes 0 to 31, from which the tests draw a state, and an invitation's code.
pub(crate) const COUNTED: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

/// The characters of 32 bytes of 7, from which the tests draw a secret.
const SEVENS: &str = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc";

/// The characters of 32 bytes of 8, from which the tests draw a nonce.
const EIGHTS: &str = "CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg";

/// The characters of 32 bytes of 9, which the tests draw for no value of a request.
pub(crate) const NINES: &str = "CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk";

/// Returns the instant `seconds` after noon of 19 December 2026, at which the tests ask to sign in.
pub(crate) fn after(seconds: u32) -> Time {
    let noon: Time = serde_json::from_str("\"2026-12-19T12:00:00Z\"").unwrap();
    noon.plus_seconds(seconds)
}

/// Returns what asking to sign in to `acme` at noon gives, with no code of an invitation shown, its state drawn as the bytes 0 to 31, its secret as 32 bytes of 7, its nonce as 32 of 8, and its verifier as the example's octets.
pub(crate) fn asked() -> Asked {
    asked_showing(None)
}

/// Returns what [`asked`] gives where the person showed `invitation`, the code of an invitation, if any.
pub(crate) fn asked_showing(invitation: Option<&InvitationCode>) -> Asked {
    let draws = Draws {
        state: counted(),
        secret: [7; 32],
        nonce: [8; 32],
        verifier: OCTETS,
    };
    ask(&organisation("acme"), invitation, &draws, after(0))
}

/// Returns the return of `asked`'s own browser.
pub(crate) fn own(asked: &Asked) -> Return {
    Return {
        state: asked.state.clone(),
        secret: Some(asked.secret.clone()),
    }
}

/// Returns the state whose text is `text`.
fn state(text: &str) -> RequestState {
    RequestState::read(text).unwrap()
}

/// Asking to sign in gives the issuer the state, the nonce and the challenge, the browser the secret, and the program a request that holds the state and the secret by their digests alone.
///
/// Scenario: a request to sign in to `acme` is asked at noon, its state drawn as the bytes 0 to 31, its secret as 32 bytes of 7, its nonce as 32 of 8, and its verifier as the octets of the example of RFC 7636, appendix B. The characters and the two digests that the test writes were worked out apart from the code.
///
/// Expected behavior:
/// - the state is `acme_` and the characters of its bytes, and names `acme`;
/// - the nonce and the secret are the characters of their bytes;
/// - the request is of `acme`, asked at noon, with the same nonce and the example's verifier, and lasts 600 seconds;
/// - it holds the sha256 of the state's text, `43f4cf5a…350549`, and of the secret's, `dc4bf80c…6f9e81`.
#[test]
fn asking_gives_the_issuer_the_browser_and_the_program_each_its_own() {
    let asked = asked();

    assert_eq!(asked.state.written(), format!("acme_{COUNTED}"));
    assert_eq!(asked.state.organisation(), &organisation("acme"));
    assert_eq!(asked.nonce.written(), EIGHTS);
    assert_eq!(asked.secret.written(), SEVENS);
    assert_eq!(asked.request.organisation, organisation("acme"));
    assert_eq!(asked.request.asked, after(0));
    assert_eq!(asked.request.nonce, asked.nonce);
    assert_eq!(asked.request.verifier.written(), EXAMPLE);
    assert_eq!(Request::LASTS, 600);
    assert_eq!(
        hexadecimal(asked.request.state.bytes()),
        "43f4cf5a15d6942465cfbd22f773423e1f5d03e58fdf206bcd7a0ab149350549"
    );
    assert_eq!(
        hexadecimal(asked.request.secret.bytes()),
        "dc4bf80c77473d130fa0de86ba4018fe98bb214005e6a5891d12ba91446f9e81"
    );
}

/// A request keeps the code of an invitation that was shown as it was asked by its digest alone, and nothing else that asking gives says it.
///
/// Scenario: a request is asked with no code shown, and the same with the code of 32 bytes of 9 shown. The digest that the test writes was worked out apart from the code of the program.
///
/// Expected behavior:
/// - the first holds no digest of a code;
/// - the second holds the sha256 of the code's text, `83cd213e…303719`, and is otherwise the same request, given with the same values.
#[test]
fn a_request_keeps_the_code_that_was_shown_by_its_digest_alone() {
    let plain = asked();
    let mut shown = asked_showing(Some(&InvitationCode::read(NINES).unwrap()));
    let kept = shown.request.invitation.take().unwrap();

    assert_eq!(plain.request.invitation, None);
    assert_eq!(
        hexadecimal(kept.bytes()),
        "83cd213e468a2fbadb529623d69bd3683afb8f13a1f0abc3167d346bde303719"
    );
    assert_eq!(shown, plain);
}

/// The challenge that goes to the issuer is the one that RFC 7636 gives for the verifier of its own example.
///
/// Scenario: the verifier of the example of RFC 7636, appendix B, is read from its text, and is drawn in a request from the example's octets; the challenge of each is asked.
///
/// Expected behavior:
/// - each is the example's `code_challenge`, `E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM`.
#[test]
fn a_challenge_is_that_of_the_specifications_own_example() {
    let read = Verifier::read(EXAMPLE).unwrap();
    let challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

    assert_eq!(read.challenge().written(), challenge);
    assert_eq!(asked().challenge.written(), challenge);
}

/// A state reads back from its text as the state of its organisation, whether or not its characters hold an underscore too, and each value of a request from its own; a text of any other form is read as none.
///
/// Scenario: the state of `acme` is read from its text, and so is one of `acme` whose 43 characters hold an underscore, and so are texts that lack the organisation, the underscore or both, that name an organisation that is none, or that have 42 or 44 characters or one outside the URL-safe alphabet; then the same characters, and the three of the wrong form, are read as a secret, a nonce and a verifier.
///
/// Expected behavior:
/// - the state reads back as the one that was asked with;
/// - the one with an underscore in its characters names `acme`, and is written as it was;
/// - each other text is read as `NotDrawn`;
/// - the characters read back as each of the three values, written as they were, and each of the three wrong texts as `NotDrawn` for all three.
#[test]
fn a_requests_values_read_back_from_their_own_form_alone() {
    let short = COUNTED.get(1..).unwrap();
    let wrong = [short.to_owned(), format!("{COUNTED}A"), format!("{short}+")];
    let mut states = vec![
        COUNTED.to_owned(),
        format!("_{COUNTED}"),
        format!("acme{COUNTED}"),
        format!("Acme_{COUNTED}"),
    ];
    states.extend(wrong.iter().map(|characters| format!("acme_{characters}")));
    let read = RequestState::read(&format!("acme_{COUNTED}"));
    let underscored = RequestState::read(&format!("acme_{EXAMPLE}")).unwrap();

    assert_eq!(read, Ok(asked().state));
    assert_eq!(underscored.organisation(), &organisation("acme"));
    assert_eq!(underscored.written(), format!("acme_{EXAMPLE}"));
    for text in states {
        assert_eq!(RequestState::read(&text), Err(NotDrawn), "{text}");
    }
    assert_eq!(Secret::read(COUNTED).unwrap().written(), COUNTED);
    assert_eq!(Nonce::read(COUNTED).unwrap().written(), COUNTED);
    assert_eq!(Verifier::read(COUNTED).unwrap().written(), COUNTED);
    for text in wrong {
        assert_eq!(Secret::read(&text), Err(NotDrawn), "{text}");
        assert_eq!(Nonce::read(&text), Err(NotDrawn), "{text}");
        assert_eq!(Verifier::read(&text), Err(NotDrawn), "{text}");
    }
}

/// No value of a request is written by its `Debug`.
///
/// Scenario: a request is asked, and what asking gives and the return of its browser are written by `Debug`.
///
/// Expected behavior:
/// - neither text holds the characters of the state, the secret, the nonce, the verifier or the challenge;
/// - the state is written `RequestState(…)`, and the secret `Secret(…)`.
#[test]
fn the_debug_of_a_request_writes_none_of_its_values() {
    let asked = asked();
    let written = format!("{asked:?} {:?}", own(&asked));

    for value in [
        COUNTED,
        asked.secret.written(),
        asked.nonce.written(),
        asked.request.verifier.written(),
        asked.challenge.written(),
    ] {
        assert!(!written.contains(value), "{value}");
    }
    assert_eq!(format!("{:?}", asked.state), "RequestState(…)");
    assert_eq!(format!("{:?}", asked.secret), "Secret(…)");
}

/// A request is returned by the browser that asked, with its state, unused and in its time, and by nothing that differs in one thing.
///
/// Scenario: a request to sign in to `acme` is asked at noon, and its own return is judged a minute later, unused; then the same with one thing changed: the state of `beta` with the same characters; a state of `acme` with other characters; a browser that brings no secret, as one that did not ask, or another request's secret; a request that was used; and ten minutes after noon.
///
/// Expected behavior:
/// - the first is returned, and holds the request;
/// - the others are refused, in that order, as `Organisation`, `State`, `Browser` twice, `Used` and `Ended`.
#[test]
fn a_return_that_differs_in_one_thing_is_refused_for_it() {
    let asked = asked();
    let request = &asked.request;
    let own = own(&asked);
    let elsewhere = Return {
        state: state(&format!("beta_{COUNTED}")),
        ..own.clone()
    };
    let unknown = Return {
        state: state(&format!("acme_{NINES}")),
        ..own.clone()
    };
    let no_secret = Return {
        secret: None,
        ..own.clone()
    };
    let another_browser = Return {
        secret: Some(Secret::read(NINES).unwrap()),
        ..own.clone()
    };

    assert_eq!(
        request
            .returned(Use::Unused, &own, after(60))
            .map(|returned| returned.request().clone()),
        Ok(request.clone())
    );
    for (used, back, at, refused) in [
        (Use::Unused, &elsewhere, 60, NotReturned::Organisation),
        (Use::Unused, &unknown, 60, NotReturned::State),
        (Use::Unused, &no_secret, 60, NotReturned::Browser),
        (Use::Unused, &another_browser, 60, NotReturned::Browser),
        (Use::Used, &own, 60, NotReturned::Used),
        (Use::Unused, &own, 600, NotReturned::Ended),
    ] {
        assert_eq!(
            request.returned(used, back, after(at)),
            Err(refused),
            "{refused:?}"
        );
    }
}

/// A return that is wrong in several things is refused for the first, in one order, so that only the browser that asked hears what its request came to.
///
/// Scenario: a return is judged with everything wrong: the state of `beta`, no secret, the request used and ended; then each thing is put right in turn, the first refused first.
///
/// Expected behavior:
/// - the refusals are `Organisation`, `State`, `Browser`, `Used` and `Ended`, and the last is returned.
#[test]
fn a_return_is_refused_for_the_first_thing_that_is_wrong() {
    let asked = asked();
    let back = |text: String, secret: Option<&Secret>| Return {
        state: state(&text),
        secret: secret.cloned(),
    };
    let its_own = format!("acme_{COUNTED}");
    let secret = Some(&asked.secret);
    let judged = [
        (Use::Used, back(format!("beta_{NINES}"), None), 600),
        (Use::Used, back(format!("acme_{NINES}"), None), 600),
        (Use::Used, back(its_own.clone(), None), 600),
        (Use::Used, back(its_own.clone(), secret), 600),
        (Use::Unused, back(its_own.clone(), secret), 600),
        (Use::Unused, back(its_own, secret), 0),
    ]
    .map(|(used, back, at)| asked.request.returned(used, &back, after(at)).err());

    assert_eq!(
        judged,
        [
            Some(NotReturned::Organisation),
            Some(NotReturned::State),
            Some(NotReturned::Browser),
            Some(NotReturned::Used),
            Some(NotReturned::Ended),
            None,
        ]
    );
}

/// A request lasts 10 minutes from when it was asked, and not a second more.
///
/// Scenario: the own return of a request that was asked at noon is judged 599 and 600 seconds after.
///
/// Expected behavior:
/// - at 599 seconds it is returned;
/// - at 600 it is refused as `Ended`.
#[test]
fn a_request_lasts_ten_minutes() {
    let asked = asked();
    let back = own(&asked);
    let judged = [599, 600].map(|seconds| {
        asked
            .request
            .returned(Use::Unused, &back, after(seconds))
            .err()
    });

    assert_eq!(judged, [None, Some(NotReturned::Ended)]);
}

/// A request that is made again from what a store keeps of it is the same request, and answers its own return.
///
/// Scenario: a request, asked with the code of an invitation shown, is taken apart into its organisation, the bytes of its three digests, the texts of its nonce and its verifier and its time, and is made again from them; the return of its browser is judged against it.
///
/// Expected behavior:
/// - the two are equal, and the return is taken.
#[test]
fn a_request_made_again_from_what_is_kept_answers_its_return() {
    let asked = asked_showing(Some(&InvitationCode::read(NINES).unwrap()));
    let request = &asked.request;
    let again = Request {
        organisation: request.organisation.as_str().parse().unwrap(),
        state: Digest::kept(*request.state.bytes()),
        secret: Digest::kept(*request.secret.bytes()),
        nonce: Nonce::read(request.nonce.written()).unwrap(),
        verifier: Verifier::read(request.verifier.written()).unwrap(),
        invitation: request.invitation.map(|code| Digest::kept(*code.bytes())),
        asked: request.asked,
    };

    assert_eq!(&again, request);
    assert!(again.returned(Use::Unused, &own(&asked), after(60)).is_ok());
}
