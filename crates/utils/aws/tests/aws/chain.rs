// SPDX-License-Identifier: Apache-2.0
//! The chains that stand in for a workload's: one that gives the credentials that it was given, and one that finds none.

use firstorder_aws::{Chain, Credentials, Login, NoCredentials, Region, Token};
use jiff::Timestamp;

/// Returns the token of a made-up login, signed with `credentials` at a made-up time.
fn token_signed_with(credentials: &Credentials) -> Token {
    let login = Login::new(
        "database.made-up.example",
        5432,
        "made-up-user",
        Region::read("eu-west-2").unwrap(),
    )
    .unwrap();
    let at = "2026-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
    Token::sign(&login, credentials, at).unwrap()
}

/// A chain given credentials finds them, the session token of temporary ones among them.
///
/// Scenario: made-up temporary credentials; a chain given them is asked for its credentials, and a database's login token is signed with what it found, for a made-up login at a made-up time.
///
/// Expected behavior:
/// - the token is the one that the credentials as given sign.
#[tokio::test]
async fn a_chain_given_credentials_finds_them() {
    let given = Credentials::new("MADE-UP-KEY-ID".to_owned(), "made-up-secret".to_owned())
        .temporary("made-up-session-token".to_owned());
    let found = Chain::given(&given).credentials().await.unwrap();
    assert_eq!(
        token_signed_with(&found).reveal(),
        token_signed_with(&given).reveal()
    );
}

/// A chain that finds no credentials says so.
///
/// Scenario: the chain that finds none is asked for its credentials.
///
/// Expected behavior:
/// - it answers no credentials.
#[tokio::test]
async fn a_chain_that_finds_none_says_so() {
    assert_eq!(
        Chain::empty().credentials().await.err(),
        Some(NoCredentials::Missing)
    );
}
