// SPDX-License-Identifier: Apache-2.0
//! The client of HTTPS by which the crate's calls reach AWS.

use std::fmt::{self, Debug, Formatter};

use aws_sdk_kms::config::{HttpClient, SharedHttpClient};
use aws_smithy_http_client::Builder;
use aws_smithy_http_client::tls::Provider;
use aws_smithy_http_client::tls::rustls_provider::CryptoMode;

/// The client of HTTPS by which the crate's calls reach AWS: rustls over `ring`, which trusts the roots that the system trusts; or, in a test, a client that answers in AWS's place. Its `Debug` writes nothing of it, since a client that answers in AWS's place keeps the requests that it was sent, signed.
#[derive(Clone)]
pub struct Https {
    /// The client, as the SDK takes it.
    client: SharedHttpClient,
}

impl Https {
    /// Returns the client of HTTPS over rustls and `ring`, which trusts the roots of the system that it runs on, read as it first connects.
    #[must_use]
    pub fn of_the_system() -> Self {
        Self {
            client: Builder::new()
                .tls_provider(Provider::Rustls(CryptoMode::Ring))
                .build_https(),
        }
    }

    /// Returns the client that answers in AWS's place as `client` does: one of the SDK's, which a test gives as the SDK's replay client, so that no call leaves the machine. It is the one call of the crate that names a type of the SDK.
    #[must_use]
    pub fn answered_by(client: impl HttpClient + 'static) -> Self {
        Self {
            client: SharedHttpClient::new(client),
        }
    }

    /// Returns the client as the SDK takes it.
    pub(crate) fn sdk(&self) -> SharedHttpClient {
        self.client.clone()
    }
}

impl Debug for Https {
    /// Writes that it is a client of HTTPS, and nothing of it.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Https { .. }")
    }
}
