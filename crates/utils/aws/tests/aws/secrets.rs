// SPDX-License-Identifier: Apache-2.0
//! What no form of a value or a failure of the crate writes: a token, or the credentials that signed it.

use aws_smithy_http_client::test_util::StaticReplayClient;
use firstorder_aws::{
    Chain, Credentials, Failure, Https, Login, NoCredentials, NoHost, NoKey, NoPublicKey, NoRegion,
    NoSignature, Region, Token, Unsigned,
};
use jiff::Timestamp;

use crate::given::keys_answered_by;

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
