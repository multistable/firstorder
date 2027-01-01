// SPDX-License-Identifier: Apache-2.0
//! An attempt token signed by the keys that a front has, as flow's check judges it: the attempt that it says, each reason for which a text says none, and a token of the key that was replaced.

use access_application::Token;
use access_domain::token::TYPES;
use base64::alphabet::URL_SAFE;
use flow_application::{AttemptBearer, NoAttempt, NoBearer, attempt_of};
use serde_json::{Value, json};
use wire::access::{Signature, Signatures};
use wire::{AttemptText, Code, Open, Time};

use super::{Folder, Keys};

/// What a token says of the second attempt of a card's third turn, which ends at half past midnight.
const SAYS: &str = r#"{"card":"00000000-0000-0000-0000-00000000000c","turn":3,"attempt":2,"kind":"build","ends":"2027-01-01T00:30:00Z"}"#;

/// Returns the instant that `text` writes.
fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// Returns the token of the organisation `org` that says `says`, whose text names the key of `named` and which the key of `keys` signed.
async fn token(org: &str, says: &str, named: &Keys, keys: &Keys) -> String {
    let text = AttemptText {
        organisation: org.parse().unwrap(),
        key: named.signing_key().clone(),
        says: says.into(),
    };
    let signature = keys.sign(text.covered().as_bytes()).await.unwrap();
    text.signed(&signature)
}

/// Returns `shown` with its last character moved by one in the alphabet: of its six bits the last two are of no byte, and one of them is then set.
fn moved(shown: &str) -> String {
    let last = shown.chars().next_back().unwrap();
    let mut from_last = URL_SAFE.as_str().chars().skip_while(|next| *next != last);
    let next = from_last.nth(1).unwrap();
    format!("{}{next}", shown.strip_suffix(last).unwrap())
}

/// Judges `shown` as a request at the address of `org` shows it, at `at`, by `keys`: its text and its signature first, and then its end.
fn judged_at(org: &str, shown: &str, at: Time, keys: &Keys) -> Result<AttemptBearer, NoAttempt> {
    attempt_of(org, Some(shown), keys).and_then(|signed| signed.lasting(at))
}

/// Judges `shown` as a request at the address of `acme` shows it, at a minute before the end that [`SAYS`] says, by `keys`.
fn judged(shown: &str, keys: &Keys) -> Result<AttemptBearer, NoAttempt> {
    judged_at("acme", shown, time("2027-01-01T00:29:00Z"), keys)
}

/// A token says its attempt until it ends, at its own organisation's address alone, and each text that says none is told by the first reason for it.
///
/// Scenario: a token of `acme` that ends at 00:30:00 is checked at a second before, and at that time; at `beta`'s address, once it ended too; with one character of what it says changed; where another key signed it under its own key's name, once it ended too, and at `beta`'s address; and with a key's name that no key has. Then: no token; the empty text; the token with no signature; with a second one; with one `=` after it, and with two, as a text in base64 may be filled up; with its last character moved by one, which another reader takes for the same bytes; and a signed one that says no attempt.
///
/// Expected behavior:
/// - at a second before its end, the token says its card, its turn, its number, its session's kind and its end; at its end it has ended;
/// - at another organisation's address it is of elsewhere, ended or not, and so is the one that another key signed;
/// - what was changed, what another key signed and what an unknown key is named for is not signed at its own organisation's, ended or not;
/// - each of the others is no token of ours, so a signature is written in one way alone.
#[tokio::test]
async fn a_token_says_its_attempt_or_the_first_reason_why_not() {
    let folder = Folder::new("judged");
    let [own, other] = ["own", "other"].map(|name| Keys::read(&folder.key(name)[0], None).unwrap());
    let good = token("acme", SAYS, &own, &own).await;
    let (before, end) = (time("2027-01-01T00:29:59Z"), time("2027-01-01T00:30:00Z"));

    let judged = |org, shown: &str, at| judged_at(org, shown, at, &own);
    let bearer = json!(judged("acme", &good, before).unwrap());
    let (mut changed, signature) = AttemptText::read(&good).unwrap();
    changed.says = SAYS.replace("\"attempt\":2", "\"attempt\":3").into();
    let changed = changed.signed(&signature);
    let forged = token("acme", SAYS, &own, &other).await;
    let unknown = token("acme", SAYS, &other, &other).await;
    let unsigned = good.rsplit_once('.').unwrap().0;
    let twice = format!("{good}.{}", good.rsplit_once('.').unwrap().1);
    let [filled, filled_twice] = ["=", "=="].map(|more| format!("{good}{more}"));
    let moved = moved(&good);
    let empty = token("acme", "{}", &own, &own).await;

    assert_eq!(bearer, serde_json::from_str::<Value>(SAYS).unwrap());
    assert_eq!(judged("acme", &good, end), Err(NoAttempt::Ended(end)));
    for (shown, at) in [(&good, before), (&good, end), (&forged, before)] {
        assert_eq!(judged("beta", shown, at), Err(NoAttempt::Elsewhere));
    }
    for (shown, at) in [
        (&changed, before),
        (&forged, before),
        (&forged, end),
        (&unknown, before),
    ] {
        assert_eq!(
            judged("acme", shown, at),
            Err(NoAttempt::NotSigned),
            "{shown}"
        );
    }
    let none = [
        ("no text", ""),
        ("no signature", unsigned),
        ("two signatures", &twice),
        ("one `=`", &filled),
        ("two `=`", &filled_twice),
        ("a bit of no byte", &moved),
        ("no attempt", &empty),
    ];
    let ours = none
        .into_iter()
        .filter(|(_, shown)| judged("acme", shown, before) != Err(NoAttempt::NotOurs))
        .map(|(what, _)| what);
    assert_eq!(ours.collect::<Vec<_>>(), [""; 0]);
    assert_eq!(attempt_of("acme", None, &own), Err(NoAttempt::NotOurs));
}

/// The method of a signature is the program's to know, and never a token's to say: a token that says that it needs none is judged by its signature all the same.
///
/// Scenario: a token says beside its attempt `"alg": "none"`, under the name of the key that the front signs by: with a signature of 64 zeros, with one by another key, and with an empty one.
///
/// Expected behavior:
/// - the first two are not signed;
/// - the last is no token of ours, since it has no signature.
#[tokio::test]
async fn a_token_that_says_that_it_needs_no_signature_is_refused() {
    let folder = Folder::new("method");
    let [own, other] = ["own", "other"].map(|name| Keys::read(&folder.key(name)[0], None).unwrap());
    let says = SAYS.replacen('{', r#"{"alg":"none","#, 1);

    let by_another = token("acme", &says, &own, &other).await;
    let signed = by_another.rsplit_once('.').unwrap().0;
    let zeros = format!("{signed}.{}", Signature::new([0; 64]).written());

    assert_eq!(judged(&zeros, &own), Err(NoAttempt::NotSigned));
    assert_eq!(judged(&by_another, &own), Err(NoAttempt::NotSigned));
    assert_eq!(judged(&format!("{signed}."), &own), Err(NoAttempt::NotOurs));
}

/// No token of one type is taken for one of another: an attempt token is none of access's, and each of access's is of another type to the check of an attempt token, whatever organisation it is of.
///
/// Scenario: a live attempt token of `acme` is read as access reads a token; a laptop's token, a pool's and an automation's, of `acme` and of `beta`, are judged as attempt tokens at the address of `acme`.
///
/// Expected behavior:
/// - access reads the first as no token of its own;
/// - each of the others is of another type.
#[tokio::test]
async fn a_token_of_one_type_is_never_taken_for_another() {
    let folder = Folder::new("types");
    let keys = Keys::read(&folder.key("own")[0], None).unwrap();
    let attempt = token("acme", SAYS, &keys, &keys).await;
    assert!(judged(&attempt, &keys).is_ok());

    assert!(Token::read(&attempt).is_err());
    for org in ["acme", "beta"] {
        for r#type in TYPES {
            let shown = Token::made(r#type, &org.parse().unwrap(), &[7; 32]);
            assert_eq!(judged(shown.written(), &keys), Err(NoAttempt::AnotherType));
        }
    }
}

/// A key is replaced with no token lost: a front that signs by the next key, and is given the last one's public half, still takes what that one signed.
///
/// Scenario: a token is signed by a first key, and judged by a front that signs by a second and is given the first's public half; and by one that signs by the second, and is given no other.
///
/// Expected behavior:
/// - the first of the two answers the attempt, and the other that the token is not signed.
#[tokio::test]
async fn a_token_of_the_key_that_was_replaced_is_taken_while_its_half_is_given() {
    let folder = Folder::new("rotated");
    let ([first, public], [second, _]) = (folder.key("first"), folder.key("second"));
    let before = Keys::read(&first, None).unwrap();
    let shown = token("acme", SAYS, &before, &before).await;

    let given = judged(&shown, &Keys::read(&second, Some(&public)).unwrap());
    let gone = judged(&shown, &Keys::read(&second, None).unwrap());

    assert_eq!(
        given.map(|bearer| bearer.attempt.turn.to_string()),
        Ok("3".to_owned())
    );
    assert_eq!(gone, Err(NoAttempt::NotSigned));
}

/// Why a text says no attempt is refused as every endpoint refuses a token, so that a caller is not told which of the reasons for no token of ours it met.
///
/// Scenario: the refusal of each of the five reasons.
///
/// Expected behavior:
/// - a text that is not ours, one of another type and one that is not signed are `not_signed_in`, in the same words;
/// - one of another organisation is `no_organisation`, and one that has ended `token_ended`.
#[test]
fn a_text_that_says_no_attempt_is_refused_as_any_token_is() {
    let refusal = |why| NoBearer::from(why).refusal();
    let code = |why| refusal(why).code();

    for why in [NoAttempt::AnotherType, NoAttempt::NotSigned] {
        assert_eq!(refusal(why), refusal(NoAttempt::NotOurs));
    }
    assert_eq!(code(NoAttempt::NotOurs), Open::Known(Code::NotSignedIn));
    assert_eq!(
        code(NoAttempt::Elsewhere),
        Open::Known(Code::NoOrganisation)
    );
    let end = time("2027-01-01T00:30:00Z");
    assert_eq!(code(NoAttempt::Ended(end)), Open::Known(Code::TokenEnded));
}
