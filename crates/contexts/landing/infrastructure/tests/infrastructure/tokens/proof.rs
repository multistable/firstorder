// SPDX-License-Identifier: Apache-2.0
//! The proof (of the app) by which the program asks for a token, as law 29 of `docs/spec/landing.md` states it.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use firstorder_landing_infrastructure::AppClient;
use landing_domain::ForgeRights;
use landing_ports::{ForgeTokens as _, Unminted};
use serde_json::{Value, json};
use wire::access::Unsigned;

use super::{
    CLIENT, MadeUpKey, SIGNATURE, answers, asked_of, body, key, made_up, mint, the_one_heard,
    token, writing,
};

/// Returns the part `part` of a proof, read.
fn read(part: &str) -> Value {
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(part).unwrap()).unwrap()
}

/// A token is asked for by a proof that names the app, holds from a minute before now until five minutes after, and is what the key signed, and by a new one each time.
///
/// Scenario: two tokens are minted, one after the other, at 31 December 2026, 12:00:00.9 UTC, by an app whose key makes 256 made-up bytes of whatever it is handed; each question's bearer is read as a JSON web token.
///
/// Expected behavior:
/// - each has three parts: that it is signed with RS256; that it is from 11:59:00 until 12:05:00, by the app's client id, and nothing else; and the key's 256 bytes;
/// - the key was handed one message for each, which is the first two parts as they stand.
#[tokio::test]
async fn a_proof_names_the_app_and_holds_from_a_minute_back_for_five_minutes_on() {
    let minted = || answers("201 Created", "", &body(&made_up(), &writing()).to_string());
    let key = key();
    let (mut server, tokens) = asked_of(vec![minted(), minted()], Some(key.clone()));

    for n in 1..=2 {
        assert!(mint(&tokens, ForgeRights::Writing).await.is_ok(), "{n}");

        let proof = the_one_heard(&mut server).bearer;
        let (message, signature) = proof.rsplit_once('.').unwrap();
        let (heading, claims) = message.split_once('.').unwrap();
        assert_eq!(read(heading), json!({"alg": "RS256", "typ": "JWT"}));
        assert_eq!(
            read(claims),
            json!({"iat": 1_798_718_340, "exp": 1_798_718_700, "iss": CLIENT})
        );
        let signature = URL_SAFE_NO_PAD.decode(signature).unwrap();
        assert!(signature == SIGNATURE, "the signature is not the key's");
        let handed = key.handed.lock().unwrap();
        assert_eq!(handed.len(), n);
        assert!(handed[n - 1] == message, "the key signed another message");
    }
}

/// An app's client id is a text of the visible characters of ASCII, one at the least, so that no proof names the app by another.
///
/// Scenario: a client id is read of a made-up one; then of the empty text, and of the made-up one with a line's end, a space or a letter that is not of ASCII.
///
/// Expected behavior:
/// - the made-up one is a client id, and each other text is none.
#[test]
fn a_client_id_is_visible_ascii_alone() {
    assert!(AppClient::read(CLIENT).is_some());
    for text in ["", "made-up\n", "made-up\r\n", "made up", "madé-up"] {
        assert_eq!(AppClient::read(text), None, "{text:?}");
    }
}

/// Where the key signs nothing, the forge is asked nothing.
///
/// Scenario: a token is asked for by an app whose key makes no signature.
///
/// Expected behavior:
/// - there is no token, since no proof was signed;
/// - the forge heard no question.
#[tokio::test]
async fn a_key_that_signs_nothing_asks_the_forge_nothing() {
    let key = MadeUpKey::making(Err(Unsigned));
    let (mut server, tokens) = asked_of(vec![answers("201 Created", "", "{}")], Some(key));

    let minted = mint(&tokens, ForgeRights::Reading).await;

    assert_eq!(minted, Err(Unminted::Unsigned));
    assert_eq!(server.heard().len(), 0);
}

/// A program with no key of the app mints no token, and still revokes one.
///
/// Scenario: a program that was given no key asks for a token, and then revokes a made-up one, which the forge answers with 204.
///
/// Expected behavior:
/// - there is no token, since the program has no key, and the forge heard no question;
/// - the token is revoked, by a question whose bearer is that token.
#[tokio::test]
async fn a_program_with_no_key_mints_no_token_and_still_revokes_one() {
    let (mut server, tokens) = asked_of(vec![answers("204 No Content", "", "")], None);

    assert_eq!(
        mint(&tokens, ForgeRights::Reading).await,
        Err(Unminted::NoKey)
    );
    assert_eq!(server.heard().len(), 0);

    assert_eq!(tokens.revoke(&token(&made_up())).await, Ok(()));
    let heard = the_one_heard(&mut server);
    assert!(heard.bearer == made_up(), "another token was revoked");
}
