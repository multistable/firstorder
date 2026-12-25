// SPDX-License-Identifier: Apache-2.0
//! Where the credentials of a call come from: the SDK's chain of them, as a workload finds them where it runs.

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};

use aws_config::BehaviorVersion;
use aws_config::default_provider::credentials::DefaultCredentialsChain;
use aws_config::provider_config::ProviderConfig;
use aws_credential_types::credential_fn::provide_credentials_fn;
use aws_credential_types::provider::error::CredentialsError;
use aws_credential_types::provider::{ProvideCredentials, SharedCredentialsProvider};
use aws_smithy_async::rt::sleep::TokioSleep;

use crate::credentials::Credentials;
use crate::https::Https;
use crate::region::Region;

/// Where the credentials of a call come from: the SDK's chain, as a workload finds its own where it runs; or the credentials given; or none. It is asked again each time that its credentials are asked for, as [`Chain::credentials`] asks for them; the key service's client keeps what it found between calls, in the SDK's own cache of identities, and asks again only shortly before the credentials end, or fifteen minutes on where they name no end. Its `Debug` writes nothing of them.
#[derive(Clone)]
pub struct Chain {
    /// What finds them, as the SDK takes it.
    provider: SharedCredentialsProvider,
}

impl Chain {
    /// Returns the SDK's chain of credentials for a workload in `region`, which looks, in this order, in the process's environment, in the files of the SDK's profiles, for a token of a web identity, for the identity of its pod or its container, and for its instance's, and reaches those that answer over HTTP through `https`.
    pub async fn of_the_workload(region: &Region, https: &Https) -> Self {
        let region = aws_config::Region::new(region.as_str().to_owned());
        let config = ProviderConfig::empty()
            .with_behavior_version(Some(BehaviorVersion::latest()))
            .with_region(Some(region.clone()))
            .with_http_client(https.sdk())
            .with_sleep_impl(TokioSleep::new());
        let chain = DefaultCredentialsChain::builder()
            .region(region)
            .configure(config)
            .build()
            .await;
        Self {
            provider: SharedCredentialsProvider::new(chain),
        }
    }

    /// Returns the chain that gives `credentials` each time that it is asked.
    #[must_use]
    pub fn given(credentials: &Credentials) -> Self {
        Self {
            provider: SharedCredentialsProvider::new(credentials.sdk()),
        }
    }

    /// Returns the chain that finds no credentials, as the SDK's finds none for a workload with no identity, so that a caller meets that failure with no workload.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            provider: SharedCredentialsProvider::new(provide_credentials_fn(|| async {
                Err(CredentialsError::not_loaded_no_source())
            })),
        }
    }

    /// Returns the credentials that the chain finds now, as a database's login token is signed with.
    ///
    /// # Errors
    ///
    /// [`NoCredentials`] where it finds none, or where what it asked could not give them.
    pub async fn credentials(&self) -> Result<Credentials, NoCredentials> {
        let found = self
            .provider
            .provide_credentials()
            .await
            .map_err(|_| NoCredentials)?;
        let credentials = Credentials::new(
            found.access_key_id().to_owned(),
            found.secret_access_key().to_owned(),
        );
        Ok(match found.session_token() {
            Some(session_token) => credentials.temporary(session_token.to_owned()),
            None => credentials,
        })
    }

    /// Returns what finds them, as the SDK takes it.
    pub(crate) fn sdk(&self) -> SharedCredentialsProvider {
        self.provider.clone()
    }
}

impl Debug for Chain {
    /// Writes that it is a chain, and nothing of what it finds.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Chain { .. }")
    }
}

/// Why a chain gave no credentials: it found none, or what it asked could not give them. It keeps nothing of what was said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoCredentials;

impl Display for NoCredentials {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "No credentials of AWS were found: the workload has no identity where it runs, or what was asked for its credentials could not give them.",
        )
    }
}

impl Error for NoCredentials {}
