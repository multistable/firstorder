// SPDX-License-Identifier: Apache-2.0
//! What no form of a value or a failure of the crate, and no line of the log, writes: a token, or the credentials that signed it.

use aws_smithy_http_client::test_util::StaticReplayClient;
use firstorder_aws::{
    Chain, Credentials, Failure, Https, Login, NoCredentials, NoHost, NoKey, NoPublicKey, NoRegion,
    NoSignature, Region, Token, Unsigned,
};
use jiff::Timestamp;
use serde_json::Value;

use crate::given::{Logger, keys_answered_by};

/// No form that the crate writes of credentials, a token, what holds credentials, or a failure holds a token's text or a credential.
///
/// Scenario: made-up temporary credentials, the token that they sign for a made-up login, a chain given them, a client of HTTPS that the SDK's replay client stands behind, the key service asked through both, and each failure of the crate; each written by every form that it has.
///
/// Expected behavior:
/// - the credentials' `Debug` is `Credentials { .. }`, the chain's `Chain { .. }`, the client's `Https { .. }` and the key service's `Keys { .. }`;
/// - the token's `Debug` says when it ends, and nothing else;
/// - no form of any of them, of the login or of a failure holds the access key's id, its secret, the session token, or the token's text.
#[test]
fn no_form_of_a_value_or_a_failure_writes_a_token_or_a_credential() {
    let (access_key_id, secret, session_token) =
        ("MADE-UP-KEY-ID", "made-up-secret", "made-up-session-token");
    let credentials = Credentials::new(access_key_id.to_owned(), secret.to_owned())
        .temporary(session_token.to_owned());
    let chain = Chain::given(&credentials);
    let replay = StaticReplayClient::new(Vec::new());
    let https = Https::answered_by(replay.clone());
    let keys = keys_answered_by(&replay, &chain);
    let login = Login::new(
        "database.made-up.example",
        5432,
        "made-up-user",
        Region::read("eu-west-2").unwrap(),
    )
    .unwrap();
    let at = "2026-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
    let token = Token::sign(&login, &credentials, at).unwrap();
    let (_, signature) = token.reveal().split_once("X-Amz-Signature=").unwrap();
    assert_eq!(format!("{credentials:?}"), "Credentials { .. }");
    assert_eq!(format!("{chain:?}"), "Chain { .. }");
    assert_eq!(format!("{https:?}"), "Https { .. }");
    assert_eq!(format!("{keys:?}"), "Keys { .. }");
    assert_eq!(
        format!("{token:?}"),
        "Token { ends: 2026-01-02T03:19:05Z, .. }"
    );
    let mut forms = vec![
        format!("{credentials:?}"),
        format!("{chain:?}"),
        format!("{https:?}"),
        format!("{keys:?}"),
        format!("{token:?}"),
        format!("{login:?}"),
        format!("{Unsigned:?}"),
        Unsigned.to_string(),
        format!("{NoHost:?}"),
        NoHost.to_string(),
        format!("{NoRegion:?}"),
        NoRegion.to_string(),
        format!("{:?}", NoCredentials::Missing),
        NoCredentials::Missing.to_string(),
        format!("{:?}", NoCredentials::Failed),
        NoCredentials::Failed.to_string(),
        format!("{NoKey:?}"),
        NoKey.to_string(),
        format!("{NoSignature:?}"),
        NoSignature.to_string(),
        format!("{NoPublicKey:?}"),
        NoPublicKey.to_string(),
    ];
    for failure in [
        Failure::NoCredentials,
        Failure::Denied,
        Failure::Unusable,
        Failure::Unavailable,
        Failure::Unreadable,
    ] {
        forms.extend([format!("{failure:?}"), failure.to_string()]);
    }
    for form in &forms {
        for secret in [
            access_key_id,
            secret,
            session_token,
            token.reveal(),
            signature,
        ] {
            assert!(!form.contains(secret), "{form:?} holds {secret:?}");
        }
    }
}

/// A token's signing writes no line, so that no caller has to silence it: the SDK's signer writes what it signs at `trace`, and temporary credentials' session token is in it.
///
/// Scenario: a token of a made-up login is signed with made-up temporary credentials, under a logger that writes every line of every crate, the one that sees the span of an ask for credentials.
///
/// Expected behavior:
/// - the token carries the session token;
/// - no line is written.
#[test]
fn a_tokens_signing_writes_no_line() {
    let credentials = Credentials::new("MADE-UP-KEY-ID".to_owned(), "made-up-secret".to_owned())
        .temporary("made-up-session-token".to_owned());
    let region = Region::read("eu-west-2").unwrap();
    let login = Login::new("database.made-up.example", 5432, "made-up-user", region).unwrap();
    let at = "2026-01-02T03:04:05Z".parse::<Timestamp>().unwrap();

    let logger = Logger::start();
    let token = Token::sign(&login, &credentials, at).unwrap();
    let lines = logger.lines();

    assert!(token.reveal().contains("made-up-session-token"));
    assert_eq!(lines, Vec::<Value>::new());
}
