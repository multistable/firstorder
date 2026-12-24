// SPDX-License-Identifier: Apache-2.0
//! What no form of a value or a failure of the crate writes: a token, or the credentials that signed it.

use firstorder_aws::{Credentials, Login, NoHost, NoRegion, Region, Token, Unsigned};
use jiff::Timestamp;

/// No form that the crate writes of credentials, a token or a failure holds a token's text or a credential.
///
/// Scenario: made-up temporary credentials, the token that they sign for a made-up login, and each failure of the crate; each written by every form that it has.
///
/// Expected behavior:
/// - the credentials' `Debug` is `Credentials { .. }`;
/// - the token's `Debug` says when it ends, and nothing else;
/// - no form of the credentials, the token, the login or a failure holds the access key's id, its secret, the session token, or the token's text.
#[test]
fn no_form_of_a_value_or_a_failure_writes_a_token_or_a_credential() {
    let (access_key_id, secret, session_token) =
        ("MADE-UP-KEY-ID", "made-up-secret", "made-up-session-token");
    let credentials = Credentials::new(access_key_id.to_owned(), secret.to_owned())
        .temporary(session_token.to_owned());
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
    assert_eq!(
        format!("{token:?}"),
        "Token { ends: 2026-01-02T03:19:05Z, .. }"
    );
    let forms = [
        format!("{credentials:?}"),
        format!("{token:?}"),
        format!("{login:?}"),
        format!("{Unsigned:?}"),
        Unsigned.to_string(),
        format!("{NoHost:?}"),
        NoHost.to_string(),
        format!("{NoRegion:?}"),
        NoRegion.to_string(),
    ];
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
