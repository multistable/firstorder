// SPDX-License-Identifier: Apache-2.0
//! A database's login token: the SDK's own tokens, its life, what changes it, and what is not signed.

use firstorder_aws::{Credentials, Login, Region, Token, Unsigned};
use jiff::{SignedDuration, Timestamp};
use url::form_urlencoded;

/// Returns the credentials of the SDK's published tokens: made up, as its tests make them.
fn the_sdks_credentials() -> Credentials {
    Credentials::new("akid".to_owned(), "secret".to_owned())
}

/// Returns the time of the SDK's published tokens: 2024-08-26T22:00:00Z, as its tests set it, in seconds since the epoch.
fn the_sdks_time() -> Timestamp {
    Timestamp::from_second(1_724_709_600).unwrap()
}

/// Returns the token of `host`, port 3306, `user` and the region `us-east-1`, as the SDK's published tokens are made.
fn the_sdks_token(host: &str, user: &str) -> Token {
    let login = Login::new(host, 3306, user, Region::read("us-east-1").unwrap()).unwrap();
    Token::sign(&login, &the_sdks_credentials(), the_sdks_time()).unwrap()
}

/// A token is the one that the database service's own generator in the SDK makes for the same values.
///
/// Scenario: the SDK's own tokens, as the database service's crate of the SDK publishes them in its generator's tests (`aws-sdk-rds` 1.169.0, `src/auth_token.rs`: `signing_works`, `signing_works_with_encoded_username` and `signing_uses_the_host_that_the_token_carries`), each kept exactly as published, with that crate's made-up credentials and time; signed again here for the same host, port, user and region.
///
/// Expected behavior:
/// - a plain host and user give the SDK's token, which lives 900 seconds;
/// - a user with `@` gives the SDK's token, its `@` encoded;
/// - a host in capitals that ends in `.` gives the SDK's token, for the host in lower case;
/// - an IPv6 address that holds an IPv4 one gives the SDK's token, for the address as a link writes it.
#[test]
fn a_token_is_the_one_that_the_sdks_own_generator_makes() {
    for (host, user, published) in [
        (
            "prod-instance.us-east-1.rds.amazonaws.com",
            "peccy",
            "prod-instance.us-east-1.rds.amazonaws.com:3306/?Action=connect&DBUser=peccy&X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=akid%2F20240826%2Fus-east-1%2Frds-db%2Faws4_request&X-Amz-Date=20240826T220000Z&X-Amz-Expires=900&X-Amz-SignedHeaders=host&X-Amz-Signature=dd0cba843009474347af724090233265628ace491ea17ce3eb3da098b983ad89",
        ),
        (
            "prod-instance.us-east-1.rds.amazonaws.com",
            "jane.doe~1@example.com",
            "prod-instance.us-east-1.rds.amazonaws.com:3306/?Action=connect&DBUser=jane.doe~1%40example.com&X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=akid%2F20240826%2Fus-east-1%2Frds-db%2Faws4_request&X-Amz-Date=20240826T220000Z&X-Amz-Expires=900&X-Amz-SignedHeaders=host&X-Amz-Signature=3e2137be167fc67421bd390ea91e3a3b78d87ce065570df861f06f79dea66ed0",
        ),
        (
            "PROD-instance.us-east-1.rds.amazonaws.com.",
            "peccy",
            "prod-instance.us-east-1.rds.amazonaws.com.:3306/?Action=connect&DBUser=peccy&X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=akid%2F20240826%2Fus-east-1%2Frds-db%2Faws4_request&X-Amz-Date=20240826T220000Z&X-Amz-Expires=900&X-Amz-SignedHeaders=host&X-Amz-Signature=b6ddac1a74ef194e9a99b8f622449df5d73215d61f0a8dbfcc151df5a711e510",
        ),
        (
            "[::FFFF:127.0.0.1]",
            "peccy",
            "[::ffff:7f00:1]:3306/?Action=connect&DBUser=peccy&X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=akid%2F20240826%2Fus-east-1%2Frds-db%2Faws4_request&X-Amz-Date=20240826T220000Z&X-Amz-Expires=900&X-Amz-SignedHeaders=host&X-Amz-Signature=1d63cc8639e1a209dac8b2c4d64d9f2d358c8c907cbf89c17e2db50d98f83ffd",
        ),
    ] {
        assert_eq!(
            the_sdks_token(host, user).reveal(),
            published,
            "{host:?} {user:?}"
        );
    }
}

/// A token lives fifteen minutes from the time that it was signed at.
///
/// Scenario: the SDK's plain token, signed at its made-up time of 22:00.
///
/// Expected behavior:
/// - a token's life is fifteen minutes;
/// - the token ends at 22:15 of the same day.
#[test]
fn a_token_lives_fifteen_minutes() {
    assert_eq!(Token::LIFE, SignedDuration::from_secs(900));
    let token = the_sdks_token("prod-instance.us-east-1.rds.amazonaws.com", "peccy");
    assert_eq!(
        token.ends(),
        "2024-08-26T22:15:00Z".parse::<Timestamp>().unwrap()
    );
}

/// Another host, port, user, region, time or secret gives another token, and the same values give the same one, since the signature covers each.
///
/// Scenario: a token of made-up values, signed twice; then one token for each value changed alone: the host, the port, the user, the region, the time by one second, and the access key's secret.
///
/// Expected behavior:
/// - the same values give the same token;
/// - each changed value gives a token unlike the first and unlike every other.
#[test]
fn another_host_port_user_region_time_or_secret_gives_another_token() {
    let host = "database.made-up.example";
    let region = Region::read("eu-west-2").unwrap();
    let other = Region::read("eu-west-1").unwrap();
    let at = "2026-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
    let later = at + SignedDuration::from_secs(1);
    let credentials = Credentials::new("MADE-UP-KEY-ID".to_owned(), "made-up-secret".to_owned());
    let other_credentials = Credentials::new(
        "MADE-UP-KEY-ID".to_owned(),
        "another-made-up-secret".to_owned(),
    );
    let sign = |host: &str,
                port: u16,
                user: &str,
                region: &Region,
                credentials: &Credentials,
                at: Timestamp| {
        let login = Login::new(host, port, user, region.clone()).unwrap();
        Token::sign(&login, credentials, at)
            .unwrap()
            .reveal()
            .to_owned()
    };
    let first = sign(host, 5432, "made-up-user", &region, &credentials, at);
    assert_eq!(
        sign(host, 5432, "made-up-user", &region, &credentials, at),
        first
    );
    let changed = [
        sign(
            "another.made-up.example",
            5432,
            "made-up-user",
            &region,
            &credentials,
            at,
        ),
        sign(host, 5433, "made-up-user", &region, &credentials, at),
        sign(
            host,
            5432,
            "another-made-up-user",
            &region,
            &credentials,
            at,
        ),
        sign(host, 5432, "made-up-user", &other, &credentials, at),
        sign(host, 5432, "made-up-user", &region, &credentials, later),
        sign(host, 5432, "made-up-user", &region, &other_credentials, at),
    ];
    for (index, token) in changed.iter().enumerate() {
        assert_ne!(token, &first, "change {index}");
        for (other_index, other_token) in changed.iter().enumerate().skip(index + 1) {
            assert_ne!(token, other_token, "changes {index} and {other_index}");
        }
    }
}

/// Temporary credentials' session token is carried in the token as `X-Amz-Security-Token`, and is signed with the rest.
///
/// Scenario: the SDK's plain token's values, signed with its made-up credentials as they are and as temporary ones that carry a made-up session token.
///
/// Expected behavior:
/// - the token of the plain credentials carries no session token;
/// - the token of the temporary ones carries it, as the value of `X-Amz-Security-Token`, and its signature differs.
#[test]
fn temporary_credentials_carry_their_session_token() {
    let login = Login::new(
        "prod-instance.us-east-1.rds.amazonaws.com",
        3306,
        "peccy",
        Region::read("us-east-1").unwrap(),
    )
    .unwrap();
    let temporary = the_sdks_credentials().temporary("made-up/session+token=".to_owned());
    let plain = Token::sign(&login, &the_sdks_credentials(), the_sdks_time()).unwrap();
    let carried = Token::sign(&login, &temporary, the_sdks_time()).unwrap();
    let value = |token: &Token, name: &str| {
        let (_, query) = token.reveal().split_once('?').unwrap();
        form_urlencoded::parse(query.as_bytes())
            .find(|(parameter, _)| parameter == name)
            .map(|(_, value)| value.into_owned())
    };
    assert_eq!(value(&plain, "X-Amz-Security-Token"), None);
    assert_eq!(
        value(&carried, "X-Amz-Security-Token").as_deref(),
        Some("made-up/session+token=")
    );
    assert_ne!(
        value(&plain, "X-Amz-Signature"),
        value(&carried, "X-Amz-Signature")
    );
}

/// A token is not signed where its link could not be one, or where it would end past the last time that a timestamp holds.
///
/// Scenario: a user of 70,000 characters, which the SDK's own generator also refuses, since no link holds it; and the last time that a timestamp holds.
///
/// Expected behavior:
/// - each is unsigned, with the sentence that says why.
#[test]
fn a_link_too_long_or_a_time_past_the_last_is_unsigned() {
    let region = Region::read("eu-west-2").unwrap();
    let credentials = Credentials::new("MADE-UP-KEY-ID".to_owned(), "made-up-secret".to_owned());
    let long = Login::new(
        "database.made-up.example",
        5432,
        &"a".repeat(70_000),
        region.clone(),
    )
    .unwrap();
    let at = "2026-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
    assert_eq!(
        Token::sign(&long, &credentials, at).map(|_| ()),
        Err(Unsigned)
    );
    let login = Login::new("database.made-up.example", 5432, "made-up-user", region).unwrap();
    assert_eq!(
        Token::sign(&login, &credentials, Timestamp::MAX).map(|_| ()),
        Err(Unsigned)
    );
    assert_eq!(
        Unsigned.to_string(),
        "The database's login token was not signed: the signer refused its link, or the time that it is signed at or its end is past what a time holds."
    );
}
