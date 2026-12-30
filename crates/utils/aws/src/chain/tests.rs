// SPDX-License-Identifier: Apache-2.0
//! How the chain reads the SDK's reasons for giving no credentials: held here since no caller can show it, as a chain that a test may use gives its credentials or finds none, and never fails.

use std::time::Duration;

use aws_credential_types::provider::error::CredentialsError;

use super::NoCredentials;

/// A chain that looked everywhere and found no identity is told apart from one whose identity could not give its credentials, since a workload mends the first and waits out the second.
///
/// Scenario: each kind of the SDK's own reasons is read: that nothing is set up, that what was asked ran out of its time, that what is set up is wrong, that what was asked refused, and one that the SDK does not name.
///
/// Expected behavior:
/// - the first is read as credentials that are missing;
/// - each of the others is read as credentials that were asked for and not given.
#[test]
fn an_identity_that_fails_is_told_apart_from_none() {
    let read = [
        CredentialsError::not_loaded_no_source(),
        CredentialsError::provider_timed_out(Duration::from_secs(5)),
        CredentialsError::invalid_configuration("made up"),
        CredentialsError::provider_error("made up"),
        CredentialsError::unhandled("made up"),
    ]
    .map(|error| NoCredentials::of(&error));

    assert_eq!(
        read,
        [
            NoCredentials::Missing,
            NoCredentials::Failed,
            NoCredentials::Failed,
            NoCredentials::Failed,
            NoCredentials::Failed,
        ]
    );
}
