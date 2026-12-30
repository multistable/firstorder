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
use tracing::field::Empty;
use tracing::{Instrument as _, Span};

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
    /// The ask is one span, `credentials`, wherever the chain looks: a call outward, opened at `debug`, since it is detail that an operator asks for. OpenTelemetry's semantic conventions name no such call, and the span takes one field of theirs, `error.type`, which says why no credentials came by [`NoCredentials`]'s own word, and nothing of what was asked, found or answered. An ask that its caller drops before it is answered, as one that waited as long as it would, is one that failed.
    ///
    /// # Errors
    ///
    /// [`NoCredentials::Missing`] where it finds none, and [`NoCredentials::Failed`] where what it asked did not give them.
    pub async fn credentials(&self) -> Result<Credentials, NoCredentials> {
        let mut ask = Ask {
            span: tracing::debug_span!("credentials", "error.type" = Empty),
            gave_none: Some(NoCredentials::Failed),
        };
        let found = self
            .provider
            .provide_credentials()
            .instrument(ask.span.clone())
            .await
            .map_err(|error| NoCredentials::of(&error));
        ask.gave_none = found.as_ref().err().copied();
        let found = found?;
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

/// One ask of a chain for its credentials, whose span says why it gave none as the ask ends: once it is answered, or where its caller drops it before, when no other line of the ask runs.
struct Ask {
    /// Its span.
    span: Span,
    /// Why it gives no credentials, as far as is known: [`NoCredentials::Failed`] until it is answered.
    gave_none: Option<NoCredentials>,
}

impl Drop for Ask {
    fn drop(&mut self) {
        if let Some(why) = self.gave_none {
            self.span.record("error.type", why.word());
        }
    }
}

/// Why a chain gave no credentials, told apart by what its caller does next. It keeps nothing of what was said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoCredentials {
    /// It found none: the workload has no identity where it runs, which asking again does not change.
    Missing,
    /// What it asked for them failed, refused or did not answer in time, which asking again may change.
    Failed,
}

impl NoCredentials {
    /// Returns why the SDK's chain gave none, as `error` says: its chain ends in the one kind where each place was looked in and none gives an identity, and in any other as soon as one that does could not give the credentials.
    fn of(error: &CredentialsError) -> Self {
        match error {
            CredentialsError::CredentialsNotLoaded(_) => Self::Missing,
            // The SDK's enum may gain a kind, which would say that something was asked too.
            CredentialsError::ProviderTimedOut(_)
            | CredentialsError::InvalidConfiguration(_)
            | CredentialsError::ProviderError(_)
            | CredentialsError::Unhandled(_)
            | _ => Self::Failed,
        }
    }

    /// Returns its word, the value of a span's field `error.type`.
    const fn word(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Failed => "failed",
        }
    }
}

impl Display for NoCredentials {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Missing => {
                "No credentials of AWS were found: the workload has no identity where it runs."
            }
            Self::Failed => {
                "The credentials of AWS were not given: what was asked for them failed, refused or did not answer in time."
            }
        })
    }
}

impl Error for NoCredentials {}

#[cfg(test)]
mod tests;
