// SPDX-License-Identifier: Apache-2.0
//! A delivery told from anyone else's, and read into its envelope, against law 18 of `docs/spec/landing.md`.
//!
//! The signed body, its secret and its signatures are the second test case of RFC 4231, for HMAC-SHA256, and of RFC 2202, for HMAC-SHA1, which share their key and their data. Every body that is read is written by hand, with invented names and an invented number.

#[cfg(test)]
mod app;
#[cfg(test)]
mod bodies;
#[cfg(test)]
mod events;
#[cfg(test)]
mod refused;
#[cfg(test)]
mod told;

use firstorder_landing_infrastructure::deliveries::{Secret, UnfitSecret, envelope, said, verify};
use http::{HeaderMap, HeaderValue};
use landing_domain::{DeliveryId, Envelope, Heading, InstallationId};
use landing_ports::{Deliveries as _, Unreadable, Unverified};
use serde_json::{Value, json};

use bodies::{body, event};

/// The key of the test case, as the secret.
const SECRET: &str = "Jefe";

/// The data of the test case, as the body.
const BODY: &[u8] = b"what do ya want for nothing?";

/// The HMAC-SHA256 of the test case, as the forge writes it.
const SIGNATURE: &str = "sha256=5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843";

/// The HMAC-SHA1 of the test case, as the forge writes it.
const OLD_SIGNATURE: &str = "sha1=effcdf6ae5eb2fa2d27416d5f184df9c259a7c79";

/// Returns the headers of a delivery that are `named`, each a name and a value.
fn headers(named: &[(&'static str, &'static str)]) -> HeaderMap {
    named
        .iter()
        .map(|(name, value)| {
            (
                name.parse().unwrap(),
                HeaderValue::from_bytes(value.as_bytes()).unwrap(),
            )
        })
        .collect()
}

/// Returns the headers of a delivery that is whole, and whose signature is `signature`.
fn signed(signature: &'static str) -> HeaderMap {
    headers(&[
        ("x-hub-signature-256", signature),
        ("x-github-delivery", "delivery-1"),
        ("x-github-event", "push"),
    ])
}

/// Returns the secret `text`.
fn secret(text: &str) -> Secret {
    Secret::new(text.to_owned()).unwrap()
}

/// Returns the heading of the delivery `delivery-1` of the event `push`.
fn heading() -> Heading {
    Heading {
        id: DeliveryId::read("delivery-1").unwrap(),
        event: "push".parse().unwrap(),
    }
}

/// A delivery whose signature is the forge's of its exact body gives its heading.
///
/// Scenario: the test case's data, signed with its HMAC-SHA256 under its key, is verified under that key, with the id `delivery-1` and the event `push`; and then once more.
///
/// Expected behavior:
/// - the heading holds that id and that event's name, the same both times.
#[test]
fn a_delivery_that_the_forge_signed_gives_its_heading() {
    for time in ["first", "second"] {
        assert_eq!(
            verify(&signed(SIGNATURE), BODY, &secret(SECRET)),
            Ok(heading()),
            "{time}"
        );
    }
}

/// A signature that was made with another secret is refused.
///
/// Scenario: the delivery that the test case signs is verified under the key in small letters, then under the key with one letter more.
///
/// Expected behavior:
/// - each is refused `Mismatched`.
#[test]
fn a_signature_made_with_another_secret_is_refused() {
    for other in ["jefe", "Jefes"] {
        assert_eq!(
            verify(&signed(SIGNATURE), BODY, &secret(other)),
            Err(Unverified::Mismatched),
            "{other}"
        );
    }
}

/// A body that differs from the signed one by one byte is refused.
///
/// Scenario: the delivery that the test case signs is verified with each byte of its body changed in turn, then with a line feed after its body, then with a space before it, then with its last byte gone.
///
/// Expected behavior:
/// - each is refused `Mismatched`.
#[test]
fn a_body_changed_by_one_byte_is_refused() {
    let mut bodies = (0..BODY.len())
        .map(|at| {
            let mut body = BODY.to_vec();
            body[at] ^= 1;
            body
        })
        .collect::<Vec<_>>();
    assert_eq!(bodies.len(), 28);
    bodies.push([BODY, b"\n"].concat());
    bodies.push([b" ", BODY].concat());
    bodies.push(BODY[..27].to_vec());

    for body in bodies {
        assert_eq!(
            verify(&signed(SIGNATURE), &body, &secret(SECRET)),
            Err(Unverified::Mismatched),
            "{}",
            String::from_utf8_lossy(&body)
        );
    }
}

/// A signature of the old digest is refused, though it is the right one of the body.
///
/// Scenario: the test case's data is verified under its key with its HMAC-SHA1 where the signature stands; then with it in the forge's older header alone.
///
/// Expected behavior:
/// - the first is refused `Mismatched`;
/// - the second is refused `NoSignature`, since the older header is not read.
#[test]
fn a_signature_of_the_old_digest_is_refused() {
    let older = headers(&[
        ("x-hub-signature", OLD_SIGNATURE),
        ("x-github-delivery", "delivery-1"),
        ("x-github-event", "push"),
    ]);

    assert_eq!(
        verify(&signed(OLD_SIGNATURE), BODY, &secret(SECRET)),
        Err(Unverified::Mismatched)
    );
    assert_eq!(
        verify(&older, BODY, &secret(SECRET)),
        Err(Unverified::NoSignature)
    );
}

/// A text that has no form of a signature is refused, and nothing panics on it.
///
/// Scenario: the signature is, in turn, empty; the digest with no name before it; the digest's name alone; the digest short of its last two digits, and of its last one; a letter that is no hexadecimal digit in the place of the first; and a letter outside ASCII.
///
/// Expected behavior:
/// - each is refused `Mismatched`.
#[test]
fn a_text_of_no_form_of_a_signature_is_refused() {
    for signature in [
        "",
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
        "sha256=",
        "sha256=5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec38",
        "sha256=5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec384",
        "sha256=zbdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
        "sha256=é",
    ] {
        assert_eq!(
            verify(&signed(signature), BODY, &secret(SECRET)),
            Err(Unverified::Mismatched),
            "{signature:?}"
        );
    }
}

/// A delivery that lacks its signature, its id or its event's name is refused by the case of what it lacks.
///
/// Scenario: the delivery that the test case signs is verified with no signature; then with no id, an empty one and one outside ASCII; then with no name of an event, an empty one and one outside ASCII.
///
/// Expected behavior:
/// - the first is refused `NoSignature`, the next three `NoId`, and the last three `NoEvent`;
/// - each case says its own sentence.
#[test]
fn a_missing_signature_id_or_event_is_each_refused_by_its_own_case() {
    let signature = ("x-hub-signature-256", SIGNATURE);
    let id = ("x-github-delivery", "delivery-1");
    let event = ("x-github-event", "push");

    for (named, refused, sentence) in [
        (
            vec![id, event],
            Unverified::NoSignature,
            "The delivery carries no signature.",
        ),
        (
            vec![signature, event],
            Unverified::NoId,
            "The delivery carries no id.",
        ),
        (
            vec![signature, ("x-github-delivery", ""), event],
            Unverified::NoId,
            "The delivery carries no id.",
        ),
        (
            vec![signature, ("x-github-delivery", "é"), event],
            Unverified::NoId,
            "The delivery carries no id.",
        ),
        (
            vec![signature, id],
            Unverified::NoEvent,
            "The delivery carries no name of its event.",
        ),
        (
            vec![signature, id, ("x-github-event", "")],
            Unverified::NoEvent,
            "The delivery carries no name of its event.",
        ),
        (
            vec![signature, id, ("x-github-event", "é")],
            Unverified::NoEvent,
            "The delivery carries no name of its event.",
        ),
    ] {
        let given = verify(&headers(&named), BODY, &secret(SECRET));

        assert_eq!(given, Err(refused), "{named:?}");
        assert_eq!(refused.to_string(), sentence, "{named:?}");
    }
}

/// The signature is judged before the id and the event's name are read, and the id before the event's name.
///
/// Scenario: a delivery with no id and no event's name is verified with no signature, then with a signature made with another secret, then with the right one.
///
/// Expected behavior:
/// - the first is refused `NoSignature`, the second `Mismatched` in its own sentence, and the third `NoId`.
#[test]
fn the_signature_is_judged_before_the_id_and_the_event_are_read() {
    let alone = headers(&[("x-hub-signature-256", SIGNATURE)]);

    assert_eq!(
        verify(&HeaderMap::new(), BODY, &secret(SECRET)),
        Err(Unverified::NoSignature)
    );
    assert_eq!(
        verify(&alone, BODY, &secret("another")),
        Err(Unverified::Mismatched)
    );
    assert_eq!(
        Unverified::Mismatched.to_string(),
        "The delivery's signature is not the forge's."
    );
    assert_eq!(verify(&alone, BODY, &secret(SECRET)), Err(Unverified::NoId));
}

/// By the port, whoever holds the secret tells the forge's deliveries from anyone else's under that secret and no other, and reads each as the adapter's own functions do.
///
/// Scenario: the delivery that the test case signs is proven by the port under its key, and under another secret; then the body of a pull's event, which names an installation, and a body that is no JSON object, are each read by the port into an envelope and into what they say.
///
/// Expected behavior:
/// - under its key it gives its heading, and under the other it is refused `Mismatched`;
/// - each body is read as `envelope` and `said` read it, the last refused `NoObject` by both.
#[test]
fn whoever_holds_the_secret_takes_the_forges_deliveries_in() {
    let own = secret(SECRET);
    let name = event("pull_request");
    let mut pull = body("pull_request");
    pull["installation"] = json!({"id": 7});

    assert_eq!(own.proven(&signed(SIGNATURE), BODY), Ok(heading()));
    assert_eq!(
        secret("another").proven(&signed(SIGNATURE), BODY),
        Err(Unverified::Mismatched)
    );
    for body in [pull.to_string(), "[]".to_owned()] {
        let enveloped = own.envelope(heading(), body.as_bytes());
        let told = own.told(&name, &body);

        assert_eq!(enveloped, envelope(heading(), body.as_bytes()), "{body}");
        assert_eq!(told, said(&name, body.as_bytes()), "{body}");
    }
    assert!(own.told(&name, &pull.to_string()).is_ok());
    assert_eq!(own.told(&name, "[]"), Err(Unreadable::NoObject));
    assert_eq!(own.envelope(heading(), b"[]"), Err(Unreadable::NoObject));
}

/// An empty secret cannot be made, and nor can one that anyone could sign as.
///
/// Scenario: a secret is made of the empty text, of a space, of a line feed and of a no-break space; then of a NUL, of 64 NULs, and of the test case's key with a NUL after it and with one inside it; then of one letter, and of a letter with a space on each side.
///
/// Expected behavior:
/// - the first four are refused `Blank`, and the next four `HoldsNul`, each in its sentence;
/// - the last two each make a secret.
#[test]
fn an_empty_secret_cannot_be_made() {
    let blank =
        "The secret that the forge signs its deliveries with is empty, or white space alone.";
    let holds_nul = "The secret that the forge signs its deliveries with holds a NUL character.";
    let nuls = "\0".repeat(64);

    for (text, unfit, sentence) in [
        ("", UnfitSecret::Blank, blank),
        (" ", UnfitSecret::Blank, blank),
        ("\n", UnfitSecret::Blank, blank),
        ("\u{a0}", UnfitSecret::Blank, blank),
        ("\0", UnfitSecret::HoldsNul, holds_nul),
        (&nuls, UnfitSecret::HoldsNul, holds_nul),
        ("Jefe\0", UnfitSecret::HoldsNul, holds_nul),
        ("Je\0fe", UnfitSecret::HoldsNul, holds_nul),
    ] {
        assert_eq!(Secret::new(text.to_owned()).unwrap_err(), unfit, "{text:?}");
        assert_eq!(unfit.to_string(), sentence, "{text:?}");
    }
    for text in ["a", " a "] {
        assert!(Secret::new(text.to_owned()).is_ok(), "{text:?}");
    }
}

/// A secret prints nothing of itself.
///
/// Scenario: a short secret and a longer one are each printed by `Debug`, on one line and on several.
///
/// Expected behavior:
/// - each is printed `Secret(…)`, which says neither its characters nor how many they are.
#[test]
fn a_secret_prints_nothing_of_itself() {
    for text in ["a", "a longer made-up secret"] {
        assert_eq!(format!("{:?}", secret(text)), "Secret(…)", "{text}");
        assert_eq!(format!("{:#?}", secret(text)), "Secret(…)", "{text}");
    }
}

/// Returns the envelope of the delivery `delivery-1` whose body is `body`.
fn enveloped(body: &Value) -> Result<Envelope, Unreadable> {
    envelope(heading(), body.to_string().as_bytes())
}

/// An envelope holds the heading, and the installation and the repository that the body names, each none where the body names none.
///
/// Scenario: a body that names an installation and a repository, among fields that the program does not read, is read twice; then one that names the repository alone, one that names the installation alone, one that names both as null, and one that names nothing.
///
/// Expected behavior:
/// - each is an envelope with the heading that was handed in, the same both times for the first;
/// - it holds the installation's number and the repository's name where the body names them, and none where it does not.
#[test]
fn an_envelope_with_no_installation_or_no_repository_is_still_a_value() {
    let installation = json!({"id": 9_000_000_000_000_001_u64, "invented": [1]});
    let repository = json!({"full_name": "invented-owner/invented-repository", "id": "unread"});
    let numbered = Some(InstallationId::numbered(9_000_000_000_000_001));
    let named = Some("invented-owner/invented-repository".parse().unwrap());
    let whole = json!({"installation": installation, "repository": repository, "action": 7});

    for (body, installation, repository) in [
        (whole.clone(), numbered, named.clone()),
        (whole, numbered, named.clone()),
        (json!({"repository": repository}), None, named),
        (json!({"installation": installation}), numbered, None),
        (
            json!({"installation": null, "repository": null}),
            None,
            None,
        ),
        (json!({}), None, None),
    ] {
        assert_eq!(
            enveloped(&body),
            Ok(Envelope {
                heading: heading(),
                installation,
                repository
            }),
            "{body}"
        );
    }
}

/// A body whose field is missing or is not of its form is refused with the field's path, and nothing of the body is quoted.
///
/// Scenario: a body names an installation whose number is left out, null, a text, below 0, a fraction, or past what 64 bits hold, or an installation that is itself a text; then a repository whose name is left out, null, a number, or a text that is not `owner/name`, or a repository that is itself a list. Each value that is not of its form holds an invented word or number.
///
/// Expected behavior:
/// - a field that is left out or null is refused `Missing`, and any other `Misshapen`, each with the field's path;
/// - the whole sentence of each refusal is the one that names the path alone.
#[test]
fn a_field_that_is_missing_or_misshapen_is_refused_by_its_path_and_quoted_nowhere() {
    let missing_id = "The delivery's `installation.id` is missing.";
    let misshapen_id =
        "The delivery's `installation.id` is not of the form that the program reads.";
    let missing_name = "The delivery's `repository.full_name` is missing.";
    let misshapen_name =
        "The delivery's `repository.full_name` is not of the form that the program reads.";
    let id = "installation.id";
    let name = "repository.full_name";

    for (body, refused, sentence) in [
        (
            r#"{"installation": {}}"#,
            Unreadable::Missing(id),
            missing_id,
        ),
        (
            r#"{"installation": {"id": null}}"#,
            Unreadable::Missing(id),
            missing_id,
        ),
        (
            r#"{"installation": {"id": "invented"}}"#,
            Unreadable::Misshapen(id),
            misshapen_id,
        ),
        (
            r#"{"installation": {"id": -1}}"#,
            Unreadable::Misshapen(id),
            misshapen_id,
        ),
        (
            r#"{"installation": {"id": 1.5}}"#,
            Unreadable::Misshapen(id),
            misshapen_id,
        ),
        (
            r#"{"installation": {"id": 18446744073709551616}}"#,
            Unreadable::Misshapen(id),
            misshapen_id,
        ),
        (
            r#"{"installation": "invented"}"#,
            Unreadable::Misshapen(id),
            misshapen_id,
        ),
        (
            r#"{"repository": {}}"#,
            Unreadable::Missing(name),
            missing_name,
        ),
        (
            r#"{"repository": {"full_name": null}}"#,
            Unreadable::Missing(name),
            missing_name,
        ),
        (
            r#"{"repository": {"full_name": 7}}"#,
            Unreadable::Misshapen(name),
            misshapen_name,
        ),
        (
            r#"{"repository": {"full_name": "invented"}}"#,
            Unreadable::Misshapen(name),
            misshapen_name,
        ),
        (
            r#"{"repository": ["invented"]}"#,
            Unreadable::Misshapen(name),
            misshapen_name,
        ),
    ] {
        let given = envelope(heading(), body.as_bytes());

        assert_eq!(given, Err(refused), "{body}");
        assert_eq!(refused.to_string(), sentence, "{body}");
    }
}

/// A body that is no JSON object is refused as such, and nothing panics on it.
///
/// Scenario: the body is, in turn, empty; an object cut short; a list; a text; null; a form's text; an object with a word after it; bytes that are no text; and ten thousand lists, each inside the one before.
///
/// Expected behavior:
/// - each is refused `NoObject`, in its sentence.
#[test]
fn a_body_that_is_no_json_object_is_refused() {
    let nested = "[".repeat(10_000);

    for body in [
        b"".as_slice(),
        br#"{"installation": "#,
        b"[]",
        br#""invented""#,
        b"null",
        b"payload=%7B%7D",
        b"{} invented",
        b"\xff\xfe",
        nested.as_bytes(),
    ] {
        assert_eq!(
            envelope(heading(), body),
            Err(Unreadable::NoObject),
            "{}",
            String::from_utf8_lossy(body)
        );
    }
    assert_eq!(
        Unreadable::NoObject.to_string(),
        "The delivery's body is no JSON object."
    );
}
