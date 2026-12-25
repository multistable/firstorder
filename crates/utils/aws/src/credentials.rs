// SPDX-License-Identifier: Apache-2.0
//! The credentials of AWS that a database's login token and a call to the key service are signed with.

use std::fmt::{self, Debug, Formatter};

/// The credentials of AWS that a database's login token and a call to the key service are signed with: an access key's id and its secret, and, where they are temporary, their session token. Each is a secret: no `Display`, and a `Debug` that writes none of them.
#[derive(Clone)]
pub struct Credentials {
    /// The access key's id.
    access_key_id: String,
    /// The access key's secret.
    secret: String,
    /// The session token of temporary credentials.
    session_token: Option<String>,
}

impl Credentials {
    /// Returns the credentials of the access key whose id is `access_key_id`, with its `secret`.
    #[must_use]
    pub const fn new(access_key_id: String, secret: String) -> Self {
        Self {
            access_key_id,
            secret,
            session_token: None,
        }
    }

    /// Returns these credentials as temporary ones, which carry `session_token`.
    #[must_use]
    pub fn temporary(self, session_token: String) -> Self {
        Self {
            session_token: Some(session_token),
            ..self
        }
    }

    /// Returns them as the SDK's signer takes them.
    pub(crate) fn sdk(&self) -> aws_credential_types::Credentials {
        aws_credential_types::Credentials::new(
            &self.access_key_id,
            &self.secret,
            self.session_token.clone(),
            None,
            "firstorder",
        )
    }
}

impl Debug for Credentials {
    /// Writes that they are credentials, and nothing of them.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Credentials { .. }")
    }
}
