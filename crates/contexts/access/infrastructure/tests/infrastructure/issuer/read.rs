// SPDX-License-Identifier: Apache-2.0
//! What the adapter reads of an issuer, and what it takes for none: a token, a set of keys and a description, each with one thing changed.

use std::collections::BTreeSet;

use access_domain::sign_in::{ClaimedAddress, Client};
use access_ports::suite::{asked, email};
use access_ports::{Away, Issuer as _, NotExchanged, Untrusted};
use ring::hmac;
use serde_json::{Value, json};
use wiremock::ResponseTemplate;

use super::stand_in::{CLIENT, DESCRIPTION, KEYS, Signer, StandIn, answer, exchange, part};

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

/// Returns a made-up modulus of `BYTES` bytes whose first is `first` and whose others are each 7.
fn modulus<const BYTES: usize>(first: u8) -> String {
    let mut bytes = [7; BYTES];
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

/// Each audience that a token names is read, and the party that it was issued to, for the domain to judge.
///
/// Scenario: a stand-in gives a token for this program and for two more, issued to this one, which says that it is an identity token.
///
/// Expected behavior:
/// - the token is taken, and its claims hold the three audiences, and this program as the authorised party.
#[tokio::test]
async fn each_audience_and_the_authorised_party_are_read() {
    let signer = Signer::new("one");
    let stand_in = StandIn::publishing(&[signer.published()]).await;
    let changes = [
        ("aud", json!(["another", CLIENT, "zeta"])),
        ("azp", json!(CLIENT)),
        ("token_use", json!("id")),
    ];
    stand_in.gives(&changed(&signer, stand_in.claims(), &changes));

    let told = exchange(&stand_in.issuer()).await;

    let read = told.map(|claims| (claims.audiences, claims.authorised_party));
    let client = |id| Client::read(id).unwrap();
    let audiences = ["another", CLIENT, "zeta"].map(client);
    assert_eq!(read, Ok((BTreeSet::from(audiences), Some(client(CLIENT)))));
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
/// Scenario: a stand-in gives tokens that differ from a whole one in the type of one claim: the two times and the audience, each as other types, the right value inside where the type can hold it, and the end as a number that is not whole; and the nonce and the authorised party, which a token may lack, as no text.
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
        ("exp", json!(1_797_764_400.5)),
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
    for key in [secret, rsa("one", &modulus::<256>(0x80))] {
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

/// A published key that is not for the check of signatures, or that is of no method of ours, is no key, and is passed over among those that are.
///
/// Scenario: a stand-in publishes its key ten times in one set, each time under another id: once whole, and then with one member changed or left out; and it gives a token of each id, which that key signs.
///
/// Expected behavior:
/// - the key whole, one that is said to be for verifying, one that does not say its use and one that does not say its method give the claims;
/// - one for encryption, for signing alone, of a method that the program does not take or of the other that it does, on another curve or with a short coordinate is unknown.
#[tokio::test]
async fn a_key_that_is_not_for_signatures_is_none() {
    let signer = Signer::new("one");
    let unknown = Some(Untrusted::UnknownKey.into());
    let cases = [
        ("kty", json!("EC"), None),
        ("key_ops", json!(["verify"]), None),
        ("use", Value::Null, None),
        ("alg", Value::Null, None),
        ("use", json!("enc"), unknown),
        ("key_ops", json!(["sign"]), unknown),
        ("alg", json!("ES384"), unknown),
        ("alg", json!("RS256"), unknown),
        ("crv", json!("P-384"), unknown),
        ("x", json!("AAAA"), unknown),
    ];
    let mut keys = Vec::new();
    for (id, (name, value, _)) in cases.iter().enumerate() {
        let mut key = signer.published();
        key["kid"] = json!(id.to_string());
        key[*name] = value.clone();
        let members = key.as_object_mut().unwrap();
        members.retain(|_, value| !value.is_null());
        keys.push(key);
    }
    let stand_in = StandIn::publishing(&keys).await;
    let issuer = stand_in.issuer();

    for (id, (name, value, why)) in cases.into_iter().enumerate() {
        let header = json!({"alg": "ES256", "kid": id.to_string()}).to_string();
        stand_in.gives(&signer.signs(&header, &stand_in.claims().to_string()));
        assert_eq!(exchange(&issuer).await.err(), why, "{name}: {value}");
    }
}

/// An RSA key that is shorter than its method allows is no key.
///
/// Scenario: a stand-in publishes made-up RSA keys of 2,048, of 2,047 and of 1,024 bits in one set, and gives a token of each id, which none of them signed.
///
/// Expected behavior:
/// - the key of 2,048 bits is found, and did not sign;
/// - the two shorter ones are unknown.
#[tokio::test]
async fn an_rsa_key_of_less_than_2048_bits_is_none() {
    let keys = [
        rsa("2048", &modulus::<256>(0x80)),
        rsa("2047", &modulus::<256>(0x7f)),
        rsa("1024", &modulus::<128>(0x80)),
    ];
    let stand_in = StandIn::publishing(&keys).await;
    let (signer, claims) = (Signer::new("one"), stand_in.claims().to_string());
    let issuer = stand_in.issuer();
    let mut told = Vec::new();

    for id in ["2048", "2047", "1024"] {
        let header = json!({"alg": "RS256", "kid": id}).to_string();
        stand_in.gives(&signer.signs(&header, &claims));
        told.push(exchange(&issuer).await.err());
    }

    let unknown = Some(Untrusted::UnknownKey.into());
    assert_eq!(told, [Some(Untrusted::Signature.into()), unknown, unknown]);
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
    let other = rsa("rsa", &modulus::<256>(0x80));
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
    let keys = [
        rsa(ids[0], &modulus::<256>(0x9c)),
        rsa(ids[1], &modulus::<256>(0xb1)),
    ];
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
