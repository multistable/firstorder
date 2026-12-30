// SPDX-License-Identifier: Apache-2.0
//! A database's login token: a link that the SDK's signer signs, which the database takes as a password.

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter, Write};
use std::iter;
use std::time::SystemTime;

use aws_sigv4::http_request::{
    self, SignableBody, SignableRequest, SignatureLocation, SigningSettings,
};
use aws_sigv4::sign::v4;
use jiff::{SignedDuration, Timestamp};
use tracing::Dispatch;
use tracing::dispatcher::with_default;
use url::Url;

use crate::credentials::Credentials;
use crate::login::Login;

/// The service that a token is signed for: the database's login.
const SERVICE: &str = "rds-db";

/// A database's login token, which the database takes as the password of the login that it was signed for, from the time it was signed at until it ends, [`Token::LIFE`] later. The database reads it only as a connection opens, so a connection outlives it.
///
/// It is a secret: it has no `Display`, its `Debug` writes when it ends and nothing of its text, and [`Token::reveal`] alone gives that.
pub struct Token {
    /// The link that was signed, without its scheme.
    text: String,
    /// When it ends.
    ends: Timestamp,
}

impl Token {
    /// How long a token lives: fifteen minutes, the longest that the database takes.
    pub const LIFE: SignedDuration = SignedDuration::from_mins(15);

    /// Returns the token of `login`, signed with `credentials` at `at`, in the steps of the database service's own generator of tokens (`aws-sdk-rds` 1.169.0, `src/auth_token.rs`): the link `https://<host>:<port>/?Action=connect&DBUser=<user>`, its host as the link writes it and its user encoded but for the characters that a link leaves as they are, signed in its query for [`Token::LIFE`], and given without its scheme. Temporary credentials' session token is carried in the query too, as `X-Amz-Security-Token`, and signed with the rest. No line is logged of the signing, at any level.
    ///
    /// # Errors
    ///
    /// [`Unsigned`] where the signer refuses the link, as it does one too long to be a link, which a user of tens of thousands of characters makes; and where the token would end past the last time that a timestamp holds, or the system's time cannot hold the time that it is signed at.
    pub fn sign(login: &Login, credentials: &Credentials, at: Timestamp) -> Result<Self, Unsigned> {
        let ends = at.checked_add(Self::LIFE).map_err(|_| Unsigned)?;
        let identity = credentials.sdk().into();
        let mut settings = SigningSettings::default();
        settings.expires_in = Some(Self::LIFE.unsigned_abs());
        settings.signature_location = SignatureLocation::QueryParams;
        let params = v4::SigningParams::builder()
            .identity(&identity)
            .region(login.region().as_str())
            .name(SERVICE)
            .time(SystemTime::try_from(at).map_err(|_| Unsigned)?)
            .settings(settings)
            .build()
            .map_err(|_| Unsigned)?;
        let mut link = Url::parse(&format!(
            "https://{}:{}/?Action=connect&DBUser={}",
            login.host(),
            login.port(),
            encoded(login.user()),
        ))
        .map_err(|_| Unsigned)?;
        let request =
            SignableRequest::new("GET", link.as_str(), iter::empty(), SignableBody::empty())
                .map_err(|_| Unsigned)?;
        // The signer writes what it signs in a line at `trace`, and the credentials' session token is in it, so it signs with no logger.
        let signed = with_default(&Dispatch::none(), || {
            http_request::sign(request, &params.into())
        });
        let (instructions, _) = signed.map_err(|_| Unsigned)?.into_parts();
        for (name, value) in instructions.params() {
            link.query_pairs_mut().append_pair(name, value);
        }
        let text = link
            .as_str()
            .strip_prefix("https://")
            .ok_or(Unsigned)?
            .to_owned();
        Ok(Self { text, ends })
    }

    /// Returns the token's text, the password: the one way out of a secret, so that a reader finds each place that hands it on.
    #[must_use]
    pub fn reveal(&self) -> &str {
        &self.text
    }

    /// Returns when it ends: [`Token::LIFE`] after the time that it was signed at.
    #[must_use]
    pub const fn ends(&self) -> Timestamp {
        self.ends
    }
}

impl Debug for Token {
    /// Writes when it ends, and nothing of its text.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Token {{ ends: {}, .. }}", self.ends)
    }
}

/// Returns `value` with each byte but the letters and digits of ASCII, `-`, `.`, `_` and `~` written as `%` and two capital hexadecimal digits, as the signer encodes a value of a query, so that the token carries the user as it was signed.
fn encoded(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            // Writing to a `String` does not fail.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// Why a token was not signed: the signer refused the link, or the time that it is signed at or its end is past what a time holds. It keeps nothing of the login or of the credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unsigned;

impl Display for Unsigned {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "The database's login token was not signed: the signer refused its link, or the time that it is signed at or its end is past what a time holds.",
        )
    }
}

impl Error for Unsigned {}
