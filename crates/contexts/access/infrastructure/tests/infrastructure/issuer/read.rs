// SPDX-License-Identifier: Apache-2.0
//! What the adapter reads of an issuer, and what it takes for none: a token, a set of keys, a description and the answer to an exchange, each with one thing changed.

use std::collections::BTreeSet;

use access_domain::sign_in::{ClaimedAddress, Client};
use access_ports::suite::{asked, email};
use access_ports::{Away, Issuer as _, NotExchanged, Refused, Untrusted};
use ring::hmac;
use serde_json::{Value, json};
use wiremock::ResponseTemplate;

use super::stand_in::{
    CLIENT, DESCRIPTION, EXCHANGE, KEYS, Signer, StandIn, answer, exchange, issuer, part,
};

/// How many bytes of an answer the adapter reads.
const MOST: usize = 256 * 1024;

/// The key of the examples of `OpenID` Connect Core 1.0, appendix A.7, <https://openid.net/specs/openid-connect-core-1_0.html#ExampleRSAKey>: its modulus.
const PUBLISHED: &str = "w7Zdfmece8iaB0kiTY8pCtiBtzbptJmP28nSWwtdjRu0f2GFpajvWE4VhfJAjEsOcwYzay7XGN0b-X84BfC8hmCTOj2b2eHT7NsZegFPKRUQzJ9wW8ipn_aDJWMGDuB1XyqT1E7DYqjUCEOD1b4FLpy_xPn6oV_TYOfQ9fZdbE5HGxJUzekuGcOKqOQ8M7wfYHhHHLxGpQVgL0apWuP2gDDOdTtpuld4D2LK1MZK99s9gaSjRHE8JDb1Z4IGhEcEyzkxswVdPndUWzfvWBBWXWxtSUvQGBRkuy1BHOa4sP6FKjWEeeF7gm7UMs2Nm2QUgNZw6xvEDGaLk4KASdIxRQ";

/// The claims of the identity token of the same standard's appendix A.2, <https://openid.net/specs/openid-connect-core-1_0.html#id_tokenExample>, character by character, as its signature signs them.
const CLAIMS: &str = r#"{
 "iss": "https://server.example.com",
 "sub": "248289761001",
 "aud": "s6BhdRkqt3",
 "nonce": "n-0S6_WzA2Mj",
 "exp": 1311281970,
 "iat": 1311280970,
 "name": "Jane Doe",
 "given_name": "Jane",
 "family_name": "Doe",
 "gender": "female",
 "birthdate": "0000-10-31",
 "email": "janedoe@example.com",
 "picture": "http://example.com/janedoe/me.jpg"
}"#;

/// The signature of that token.
const SIGNATURE: &str = "NTibBYW_ZoNHGm4ZrWCqYA9oJaxr1AVrJCze6FEcac4t_EOQiJFbD2nVEPkUXPuMshKjjTn7ESLIFUnfHq8UKTGibIC8uqrBgQAcUQFMeWeg-PkLvDTHk43Dn4_aNrxhmWwMNQfkjqx3wd2Fvta9j8yG2Qn790Gwb5psGcmBhqMJUUnFrGpyxQDhFIzzodmPokM7tnUxBNj-JuES_4CE-BvZICH4jKLp0TMu-WQsVst0ss-vY2RPdU1MzL59mq_eKk8Rv9XhxIr3WteA2ZlrgVyT0cwH3hlCnRUsLfHtIEb8k1Y_WaqKUu3DaKPxqRi6u0rN7RO2uZYPzC454xe-mg";

/// Returns an RSA key as an issuer publishes it, in the shape in which a pool of people publishes its own.
fn rsa(id: &str, modulus: &str) -> Value {
    json!({"alg": "RS256", "e": "AQAB", "kid": id, "kty": "RSA", "n": modulus, "use": "sig"})
}

/// Returns a made-up modulus of 256 bytes whose first is `first` and whose others are each 7.
fn modulus(first: u8) -> String {
    let mut bytes = [7; 256];
    bytes[0] = first;
    part(bytes)
}

/// The token that the standard publishes is signed by the key that the standard publishes, and says what the standard says it does.
///
/// Scenario: a stand-in publishes the key of the standard's examples and gives the token of its appendix A.2, signed by `RS256`.
///
/// Expected behavior:
/// - the claims are the issuer, the subject, the audience and the two times of the example;
/// - its nonce is none of ours, and its address is not said to be verified;
/// - the further claims are stated, each by its name.
#[tokio::test]
async fn the_standards_own_token_is_signed_by_its_own_key() {
    let stand_in = StandIn::publishing(&[rsa("1e9gdk7", PUBLISHED)]).await;
    let signed = format!(
        "{}.{}",
        part(r#"{"kid":"1e9gdk7","alg":"RS256"}"#),
        part(CLAIMS)
    );
    stand_in.gives(&format!("{signed}.{SIGNATURE}"));

    let claims = exchange(&stand_in.issuer()).await.unwrap();

    assert_eq!(claims.issuer.as_str(), "https://server.example.com");
    assert_eq!(claims.subject.as_str(), "248289761001");
    let audience = Client::read("s6BhdRkqt3").unwrap();
    assert_eq!(claims.audiences, BTreeSet::from([audience]));
    let times = [claims.issued, claims.ends].map(|time| jiff::Timestamp::from(time).as_second());
    assert_eq!(times, [1_311_280_970, 1_311_281_970]);
    assert_eq!(claims.nonce, None);
    assert_eq!(claims.address, ClaimedAddress::Unsaid);
    let stated: Vec<_> = claims.stated.keys().map(String::as_str).collect();
    let expected = [
        "birthdate",
        "family_name",
        "gender",
        "given_name",
        "name",
        "picture",
    ];
    assert_eq!(stated, expected);
}

/// Returns the token of `claims` with `changes` made to them, a claim changed to null taken out, which `signer` signs.
fn changed(signer: &Signer, mut claims: Value, changes: &[(&str, Value)]) -> String {
    for (name, value) in changes {
        let members = claims.as_object_mut().unwrap();
        members.insert((*name).to_owned(), value.clone());
        members.retain(|_, value| !value.is_null());
    }
    signer.token(&claims)
}

/// What a token says of the person's address, and what it states beside, is read as an issuer writes it, and a text that is no address is none.
///
/// Scenario: a stand-in gives five tokens that differ in what they say of the address, the last with a list of texts, a text, a number and a list of objects under names of the issuer's own.
///
/// Expected behavior:
/// - `email_verified` counts as a boolean and as a text of one, and any other value of it says nothing;
/// - an address that is none, though it is said to be verified, says nothing;
/// - the list and the text are stated, and the number and the list of objects are not.
#[tokio::test]
async fn an_address_and_further_claims_are_read_as_issuers_write_them() {
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let issuer = stand_in.issuer();
    let verified = || ClaimedAddress::Verified(email("grace@example.com"));
    let own = json!([{"providerName": "one"}]);
    let cases = [
        (vec![("email_verified", json!("true"))], verified()),
        (
            vec![("email_verified", json!("false"))],
            ClaimedAddress::Unverified,
        ),
        (vec![("email_verified", json!(1))], ClaimedAddress::Unsaid),
        (vec![("email", json!("grace"))], ClaimedAddress::Unsaid),
        (
            vec![
                ("groups", json!(["b", "a"])),
                ("hd", json!("example.com")),
                ("auth_time", json!(1)),
                ("identities", own),
            ],
            verified(),
        ),
    ];
    let mut stated = Vec::new();

    for (changes, expected) in cases {
        stand_in.gives(&changed(&signer, stand_in.claims(), &changes));
        let claims = exchange(&issuer).await.unwrap();
        assert_eq!(claims.address, expected, "{changes:?}");
        stated.push(claims.stated);
    }

    let texts = |texts: &[&str]| -> BTreeSet<String> {
        texts.iter().map(|text| (*text).to_owned()).collect()
    };
    let last = stated.pop().unwrap();
    assert_eq!(
        last.into_iter().collect::<Vec<_>>(),
        [
            ("groups".to_owned(), texts(&["a", "b"])),
            ("hd".to_owned(), texts(&["example.com"])),
        ]
    );
}

/// A token whose form is not the standard's is not read, and one that says that it is signed by no method of ours is refused before a key is looked for.
///
/// Scenario: a stand-in gives tokens whose signature is good and whose form is not: of two parts and of four, padded, with a member written twice in the header or in the claims, with `crit`, with no method, with claims that are no object or that lack one that each token has; and tokens whose header names `none`, a symmetric method or one that nobody knows.
///
/// Expected behavior:
/// - each is refused by the case that the table gives it;
/// - those refused for their header or their parts had no key read for them.
#[tokio::test]
async fn a_token_of_another_form_is_not_read() {
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let claims = stand_in.claims();
    let whole = signer.token(&claims);
    let named = |header: &str| signer.signs(header, &claims.to_string());
    let (parts, signature) = whole.rsplit_once('.').unwrap();
    let unread = Untrusted::Unread;
    let doubled = r#"{"alg":"ES256","kid":"one","alg":"ES256"}"#;
    let extended = r#"{"alg":"ES256","kid":"one","crit":["exp"]}"#;
    let before_a_key = [
        ("two parts", parts.to_owned(), unread),
        ("four parts", format!("{whole}.{signature}"), unread),
        ("padded", format!("{whole}=="), unread),
        ("a character of base64", format!("{whole}+"), unread),
        ("no object", named("[]"), unread),
        ("a method written twice", named(doubled), unread),
        ("an extension", named(extended), unread),
        ("no method", named(r#"{"kid":"one"}"#), unread),
        (
            "a key by a number",
            named(r#"{"alg":"ES256","kid":1}"#),
            unread,
        ),
        ("none", named(r#"{"alg":"none"}"#), Untrusted::Unsigned),
        ("symmetric", named(r#"{"alg":"HS256"}"#), Untrusted::Method),
        ("unknown", named(r#"{"alg":"None"}"#), Untrusted::Method),
    ];
    let issuer = stand_in.issuer();

    for (what, token, why) in before_a_key {
        stand_in.gives(&token);
        assert_eq!(exchange(&issuer).await, Err(why.into()), "{what}");
    }
    assert_eq!(stand_in.times(KEYS).await, 0);

    let header = r#"{"alg":"ES256","kid":"one"}"#;
    let twice = claims.to_string().replacen('{', r#"{"sub":"grace","#, 1);
    let mut after = vec![signer.signs(header, "[]"), signer.signs(header, &twice)];
    for missing in ["iss", "sub", "aud", "iat", "exp"] {
        after.push(changed(&signer, claims.clone(), &[(missing, Value::Null)]));
    }
    for token in after {
        stand_in.gives(&token);
        assert_eq!(
            exchange(&issuer).await,
            Err(Untrusted::Unread.into()),
            "{token}"
        );
    }
}

/// A claim of another type than the standard gives it is taken for no value, and a nonce of another type is not read as one that the token lacks: the token is refused.
///
/// Scenario: a stand-in gives tokens that differ from a whole one in the type of one claim: the two times and the audience, each as other types, the right value inside where the type can hold it, and the nonce and the authorised party, which a token may lack, as no text.
///
/// Expected behavior:
/// - each is refused as a token that the program cannot read.
#[tokio::test]
async fn a_claim_of_another_type_is_refused() {
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let whole = stand_in.claims();
    let cases = [
        ("exp", json!(whole["exp"].to_string())),
        ("exp", json!([whole["exp"]])),
        ("exp", json!(true)),
        ("iat", json!(whole["iat"].to_string())),
        ("iat", json!({"seconds": whole["iat"]})),
        ("aud", json!(1)),
        ("aud", json!([CLIENT, 1])),
        ("aud", json!({CLIENT: true})),
        ("nonce", json!(1)),
        ("nonce", json!([whole["nonce"]])),
        ("azp", json!([CLIENT])),
    ];
    let issuer = stand_in.issuer();

    for (name, value) in cases {
        stand_in.gives(&changed(&signer, whole.clone(), &[(name, value.clone())]));
        let told = exchange(&issuer).await.err();
        assert_eq!(told, Some(Untrusted::Unread.into()), "{name}: {value}");
    }
}

/// A token of a symmetric method is refused for its method, though its secret is empty and so is what the issuer publishes for one.
///
/// Scenario: a stand-in publishes a key of type `oct` whose `k` is empty, and then an RSA key alone, and gives a token that names that key, says `HS256` and is signed with an empty secret, and then the same token with an empty signature.
///
/// Expected behavior:
/// - each is refused for its method;
/// - no key was read for any of them.
#[tokio::test]
async fn a_symmetric_method_with_an_empty_key_is_refused() {
    let stand_in = StandIn::publishing(&[]).await;
    let claims = part(stand_in.claims().to_string());
    let signed = format!("{}.{claims}", part(r#"{"alg":"HS256","kid":"one"}"#));
    let empty = hmac::Key::new(hmac::HMAC_SHA256, b"");
    let signature = part(hmac::sign(&empty, signed.as_bytes()));
    let secret = json!({"alg": "HS256", "k": "", "kid": "one", "kty": "oct", "use": "sig"});

    let mut told = Vec::new();

    for key in [secret, rsa("one", &modulus(0x80))] {
        for signature in [signature.as_str(), ""] {
            let token = format!("{signed}.{signature}");
            told.push(refused(&stand_in, std::slice::from_ref(&key), &token).await);
        }
    }

    assert_eq!(told, [Some(Untrusted::Method.into()); 4]);
    assert_eq!(stand_in.times(KEYS).await, 0);
}

/// Returns why the claims of `token` are not given by an issuer that publishes `keys`, asked for the first time; none where they are.
async fn refused(stand_in: &StandIn, keys: &[Value], token: &str) -> Option<NotExchanged> {
    stand_in.publishes(keys);
    stand_in.gives(token);
    exchange(&stand_in.issuer()).await.err()
}

/// A published key that is not for the check of signatures, that is of no method of ours, or that is weaker than its method allows, is no key.
///
/// Scenario: a stand-in publishes its key whole, and then with one member changed at a time, and gives a token of that key; then it publishes made-up RSA keys of 2,048 and of 2,047 bits, and gives a token that names them.
///
/// Expected behavior:
/// - the key whole, and one that is said to be for verifying, give the claims;
/// - one for encryption, for signing alone, of another method, on another curve or with a short coordinate is unknown;
/// - the RSA key of 2,048 bits is found, and did not sign; the one of 2,047 bits is unknown.
#[tokio::test]
async fn a_key_that_is_not_for_signatures_or_is_too_weak_is_none() {
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[]).await;
    let with = |name: &str, value: Value| {
        let mut key = signer.published();
        key[name] = value;
        key
    };
    let token = signer.token(&stand_in.claims());
    let unknown = Some(Untrusted::UnknownKey.into());
    let cases = [
        (signer.published(), None),
        (with("key_ops", json!(["verify"])), None),
        (with("use", json!("enc")), unknown),
        (with("key_ops", json!(["sign"])), unknown),
        (with("alg", json!("ES384")), unknown),
        (with("crv", json!("P-384")), unknown),
        (with("x", json!("AAAA")), unknown),
    ];

    for (key, why) in cases {
        let told = refused(&stand_in, std::slice::from_ref(&key), &token).await;
        assert_eq!(told, why, "{key}");
    }

    let claims = stand_in.claims().to_string();
    let token = signer.signs(r#"{"alg":"RS256","kid":"rsa"}"#, &claims);
    let whole = refused(&stand_in, &[rsa("rsa", &modulus(0x80))], &token).await;
    let small = refused(&stand_in, &[rsa("rsa", &modulus(0x7f))], &token).await;
    assert_eq!(whole, Some(Untrusted::Signature.into()));
    assert_eq!(small, unknown);
}

/// Where more than one key could be the one that signed, none is taken, and where one alone could, a token need not name it.
///
/// Scenario: a stand-in publishes two keys under one id and gives a token that names it; then it gives a token that names no key, and publishes its one key, that key beside one of the other method, two keys of one method, and none.
///
/// Expected behavior:
/// - two keys of one id, and two of one method where none is named, are refused as several;
/// - the one key, alone or beside one of the other method, gives the claims;
/// - where there is no key, it is unknown.
#[tokio::test]
async fn a_token_that_several_keys_could_have_signed_is_refused() {
    let (one, two) = (Signer::new("one"), Signer::new("two"));
    let stand_in = StandIn::publishing(&[]).await;
    let named = one.token(&stand_in.claims());
    let unnamed = one.signs(r#"{"alg":"ES256"}"#, &stand_in.claims().to_string());
    let twin = Signer::new("one").published();
    let other = rsa("rsa", &modulus(0x80));
    let several = Some(Untrusted::SeveralKeys.into());
    let cases = [
        ("one id", &named, vec![one.published(), twin], several),
        ("one key", &unnamed, vec![one.published()], None),
        ("two methods", &unnamed, vec![other, one.published()], None),
        (
            "one method",
            &unnamed,
            vec![one.published(), two.published()],
            several,
        ),
        (
            "no key",
            &unnamed,
            vec![],
            Some(Untrusted::UnknownKey.into()),
        ),
    ];

    for (what, token, keys, why) in cases {
        assert_eq!(refused(&stand_in, &keys, token).await, why, "{what}");
    }
}

/// A set of keys in the shape in which a pool of people publishes its own is read: each RSA key by its id, for the one method that it names.
///
/// Scenario: a stand-in publishes two made-up RSA keys, each with `alg`, `e`, `kid`, `kty`, `n` and `use`, and gives a token that names the second and that neither signed.
///
/// Expected behavior:
/// - the token is refused for its signature, so that its key was found and is of its method;
/// - the keys were read once, since the first read held that key.
#[tokio::test]
async fn a_pools_set_of_keys_is_read() {
    let ids = ["made+up/one=", "made+up/two="];
    let keys = [rsa(ids[0], &modulus(0x9c)), rsa(ids[1], &modulus(0xb1))];
    let stand_in = StandIn::publishing(&keys).await;
    let header = json!({"kid": ids[1], "alg": "RS256"}).to_string();
    let claims = stand_in.claims().to_string();
    stand_in.gives(&Signer::new("one").signs(&header, &claims));

    let told = exchange(&stand_in.issuer()).await;

    assert_eq!(told, Err(Untrusted::Signature.into()));
    assert_eq!(stand_in.times(KEYS).await, 1);
}

/// A description that is not the configured issuer's, or that has something sent where others could read it, is not taken, and one that failed is asked for anew.
///
/// Scenario: a stand-in answers the question for its description by a name with one character more, by an address of `http` for each of the three that it gives, by nothing, by a redirect, by 404 and by a description a byte longer than what is read; then by 503, 429 and 408; and then by one of just that length.
///
/// Expected behavior:
/// - each of the first eight is unreadable, and the redirect is not followed;
/// - each of the next three is unreachable;
/// - the last is read, though every one before failed, and a browser is sent.
#[tokio::test]
async fn a_description_that_is_not_the_issuers_is_not_taken() {
    let stand_in = StandIn::publishing(&[]).await;
    let whole = stand_in.described();
    let with = |name: &str, value: String| {
        let mut described = whole.clone();
        described[name] = json!(value);
        answer(200, &described)
    };
    let padded = |bytes: usize| {
        let text = whole.to_string();
        let blanks = " ".repeat(bytes - text.len());
        ResponseTemplate::new(200).set_body_raw(format!("{text}{blanks}"), "application/json")
    };
    let moved = ResponseTemplate::new(302)
        .insert_header("location", format!("{}/moved", stand_in.address()));
    let http = || "http://issuer.example.com/one".to_owned();
    let unreadable = [
        with("issuer", format!("{}/", stand_in.address())),
        with("authorization_endpoint", http()),
        with("token_endpoint", http()),
        with("jwks_uri", http()),
        ResponseTemplate::new(200),
        moved,
        ResponseTemplate::new(404),
        padded(MOST + 1),
    ];
    let unreachable = [503, 429, 408].map(ResponseTemplate::new);
    let cases = unreadable
        .map(|given| (given, Away::Unreadable))
        .into_iter()
        .chain(unreachable.map(|given| (given, Away::Unreachable)));
    let issuer = stand_in.issuer();
    let asked = asked();

    for (n, (given, away)) in cases.enumerate() {
        stand_in.answers(DESCRIPTION, given);
        assert_eq!(issuer.begin(&asked).await, Err(away), "the answer {n}");
    }
    stand_in.answers(DESCRIPTION, padded(MOST));
    let sent = issuer.begin(&asked).await;

    assert!(sent.is_ok(), "{sent:?}");
    assert_eq!(stand_in.times("/moved").await, 0);
}

/// What the issuer refuses is told by the code that the standard gives it, and an answer that is no refusal of the standard's is an issuer away.
///
/// Scenario: a stand-in answers an exchange by each code of RFC 6749, section 5.2, by one that is none of them, by no code, by a redirect, by a success with no identity token, and by 500; then the exchange is asked at a port where nothing listens.
///
/// Expected behavior:
/// - `invalid_grant` is the code's, and the others of the standard are the program's;
/// - each other answer is unreadable, but for 500 and the silent port, which are unreachable.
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
    ];
    let asked = stand_in.issuer();

    for (n, (given, told)) in cases.into_iter().enumerate() {
        stand_in.answers(EXCHANGE, given);
        assert_eq!(exchange(&asked).await, Err(told), "the answer {n}");
    }

    let silent = exchange(&issuer("http://127.0.0.1:1")).await;
    assert_eq!(silent, Err(unreachable));
    assert_eq!(stand_in.times("/moved").await, 0);
}
