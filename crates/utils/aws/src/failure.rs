// SPDX-License-Identifier: Apache-2.0
//! Why the key service gave no answer, read from what the SDK says of a call.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

use aws_credential_types::provider::error::CredentialsError;
use aws_sdk_kms::config::http::HttpResponse;
use aws_sdk_kms::error::{ProvideErrorMetadata, SdkError};

/// Why the key service gave no signature or public key, as the SDK says of the call: told apart by what a caller does next. It keeps nothing of what the service or the SDK said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The chain found no credentials to sign the call with, so the call was not sent.
    NoCredentials,
    /// The service refused the credentials: it does not know them, they have ended, their signature does not hold, or their identity may not do what was asked.
    Denied,
    /// The service holds no such key, or holds it disabled, waiting to be deleted, for another use than signing, or of another type than the signature that was asked of it.
    Unusable,
    /// The service could not be reached, did not answer in time, or answered that it could not answer now: whether to ask again, and when, is the caller's.
    Unavailable,
    /// The service answered what the crate cannot read: a failure that it does not know, no signature where one of ECDSA or of RSA was asked for, a signature of ECDSA that is not in DER of two numbers below 2²⁵⁶, or a public key that is not there or is not of P-256.
    Unreadable,
}

impl Failure {
    /// Returns the failure that `error`, the SDK's of a call to the key service, says. A failure of the credentials is told by its type, wherever it stands among the causes; a refusal of the service by its code, as the service's documentation names its failures, or else by its status.
    pub(crate) fn of<E>(error: &SdkError<E, HttpResponse>) -> Self
    where
        E: ProvideErrorMetadata + Error + 'static,
    {
        let mut cause = Error::source(error);
        while let Some(found) = cause {
            if found.is::<CredentialsError>() {
                return Self::NoCredentials;
            }
            cause = found.source();
        }
        match error {
            SdkError::ServiceError(refused) => {
                Self::refused(refused.err().code(), refused.raw().status().as_u16())
            }
            SdkError::TimeoutError(_) | SdkError::DispatchFailure(_) => Self::Unavailable,
            // A request that the SDK could not build, an answer that it could not read, and a
            // case of the SDK's open set that a later release adds, which this one cannot name.
            SdkError::ConstructionFailure(_) | SdkError::ResponseError(_) | _ => Self::Unreadable,
        }
    }

    /// Returns the failure that the service's refusal with `code` and `status` says.
    fn refused(code: Option<&str>, status: u16) -> Self {
        match code {
            Some(
                "AccessDeniedException"
                | "ExpiredTokenException"
                | "IncompleteSignature"
                | "InvalidClientTokenId"
                | "InvalidSignatureException"
                | "MissingAuthenticationToken"
                | "NotAuthorized"
                | "RequestExpired"
                | "UnrecognizedClientException",
            ) => Self::Denied,
            Some(
                "DisabledException"
                | "InvalidArnException"
                | "InvalidKeyUsageException"
                | "KMSInvalidStateException"
                | "NotFoundException",
            ) => Self::Unusable,
            Some(
                "DependencyTimeoutException"
                | "InternalFailure"
                | "KMSInternalException"
                | "KeyUnavailableException"
                | "ServiceUnavailable"
                | "ThrottlingException",
            ) => Self::Unavailable,
            Some(_) | None if status == 429 || status >= 500 => Self::Unavailable,
            Some(_) | None => Self::Unreadable,
        }
    }
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NoCredentials => {
                "The key service was not asked: no credentials of AWS were found to sign the call with."
            }
            Self::Denied => {
                "The key service refused the credentials: it does not know them, they have ended, or their identity may not use the key."
            }
            Self::Unusable => {
                "The key service holds no such key, or holds it disabled, waiting to be deleted, for another use than signing, or of another type than the signature that was asked of it."
            }
            Self::Unavailable => {
                "The key service could not be reached, did not answer in time, or could not answer now."
            }
            Self::Unreadable => {
                "The key service answered what cannot be read: a failure that is not known, no signature where one of ECDSA or of RSA was asked for, a signature of ECDSA that is not in DER of two numbers below 2²⁵⁶, or a public key that is not there or is not of P-256."
            }
        })
    }
}

impl Error for Failure {}
