// SPDX-License-Identifier: Apache-2.0
//! Each failure of the key service as its value: the credentials found none, the service's refusals by their codes and statuses, a service not reached, and answers that cannot be read.

use aws_smithy_http_client::test_util::StaticReplayClient;
use firstorder_aws::{Chain, Digest, Failure};
use serde_json::json;

use crate::given::{answer, base64, keys_answered_by, made_up_credentials, made_up_key};

/// Returns the failure that a digest's signature gives, against a key service answered in its place with `status` and `body`, asked with made-up credentials.
async fn signed_against(status: u16, body: &str) -> Option<Failure> {
    let replay = StaticReplayClient::new(vec![answer(status, body)]);
    keys_answered_by(&replay, &Chain::given(&made_up_credentials()))
        .sign(&made_up_key(), &Digest::new([7; 32]))
        .await
        .err()
}

/// Each code of the service's refusals that the crate names is read as the failure that it says.
///
/// Scenario: the codes that the key service's documentation names for a refusal of a signature or of a public key, and those that every service of AWS names, each answered in the service's place with status 400, in the JSON in which the service writes a refusal; a digest is signed against each.
///
/// Expected behavior:
/// - a refusal of the credentials, or of what their identity may do, is denied;
/// - a key that is missing, disabled, waiting, for another use, or of another type is unusable;
/// - a refusal that says that the service cannot answer now is unavailable.
#[tokio::test]
async fn each_code_of_a_refusal_says_its_failure() {
    for (code, failure) in [
        ("AccessDeniedException", Failure::Denied),
        ("ExpiredTokenException", Failure::Denied),
        ("IncompleteSignature", Failure::Denied),
        ("InvalidClientTokenId", Failure::Denied),
        ("InvalidSignatureException", Failure::Denied),
        ("MissingAuthenticationToken", Failure::Denied),
        ("NotAuthorized", Failure::Denied),
        ("RequestExpired", Failure::Denied),
        ("UnrecognizedClientException", Failure::Denied),
        ("DisabledException", Failure::Unusable),
        ("InvalidArnException", Failure::Unusable),
        ("InvalidKeyUsageException", Failure::Unusable),
        ("KMSInvalidStateException", Failure::Unusable),
        ("NotFoundException", Failure::Unusable),
        ("DependencyTimeoutException", Failure::Unavailable),
        ("InternalFailure", Failure::Unavailable),
        ("KMSInternalException", Failure::Unavailable),
        ("KeyUnavailableException", Failure::Unavailable),
        ("ServiceUnavailable", Failure::Unavailable),
        ("ThrottlingException", Failure::Unavailable),
    ] {
        let body = json!({ "__type": code, "message": "made up" }).to_string();
        assert_eq!(signed_against(400, &body).await, Some(failure), "{code}");
    }
}

/// A refusal whose code the crate does not name is read by its status.
///
/// Scenario: made-up refusals answered in the service's place, each signed against: a code that no service names, with status 400, with 429 and with 503; and no code at all, with 500.
///
/// Expected behavior:
/// - with 400, it cannot be read;
/// - with 429, 500 or 503, the service is unavailable.
#[tokio::test]
async fn a_refusal_of_no_known_code_is_read_by_its_status() {
    let made_up = json!({ "__type": "MadeUpException", "message": "made up" }).to_string();
    for (status, body, failure) in [
        (400, made_up.as_str(), Failure::Unreadable),
        (429, made_up.as_str(), Failure::Unavailable),
        (503, made_up.as_str(), Failure::Unavailable),
        (500, "{}", Failure::Unavailable),
    ] {
        assert_eq!(
            signed_against(status, body).await,
            Some(failure),
            "{status} {body}"
        );
    }
}

/// A chain that finds no credentials fails the call before it is sent.
///
/// Scenario: the key service, answered in its place with a signature, asked with a chain that finds none; a digest is signed, and a public key asked for.
///
/// Expected behavior:
/// - each fails as no credentials;
/// - no request is sent.
#[tokio::test]
async fn a_chain_that_finds_no_credentials_fails_the_call_before_it_is_sent() {
    let success = json!({ "Signature": "made-up" }).to_string();
    let replay = StaticReplayClient::new(vec![answer(200, &success)]);
    let keys = keys_answered_by(&replay, &Chain::empty());
    assert_eq!(
        keys.sign(&made_up_key(), &Digest::new([7; 32])).await.err(),
        Some(Failure::NoCredentials)
    );
    assert_eq!(
        keys.public_key(&made_up_key()).await.err(),
        Some(Failure::NoCredentials)
    );
    assert_eq!(replay.actual_requests().count(), 0);
}

/// A service that gives no answer is unavailable.
///
/// Scenario: a stand-in of the key service that answers nothing, as a client of HTTP does whose connection fails; a digest is signed against it.
///
/// Expected behavior:
/// - the call fails as the service being unavailable.
#[tokio::test]
async fn a_service_that_gives_no_answer_is_unavailable() {
    let replay = StaticReplayClient::new(Vec::new());
    let keys = keys_answered_by(&replay, &Chain::given(&made_up_credentials()));
    assert_eq!(
        keys.sign(&made_up_key(), &Digest::new([7; 32])).await.err(),
        Some(Failure::Unavailable)
    );
}

/// An answer that holds no signature of ECDSA in DER, or no public key of P-256, cannot be read.
///
/// Scenario: made-up answers of status 200, in the service's place: to a signature, one that holds none, and one whose signature is bytes that are no DER; to a public key, one that holds none, and one whose key is of the curve secp256k1.
///
/// Expected behavior:
/// - each call fails as an answer that cannot be read.
#[tokio::test]
async fn an_answer_that_holds_no_signature_or_public_key_cannot_be_read() {
    for body in [
        json!({}),
        json!({ "Signature": base64(b"made-up, and no DER") }),
    ] {
        assert_eq!(
            signed_against(200, &body.to_string()).await,
            Some(Failure::Unreadable),
            "{body}"
        );
    }
    let secp256k1 = format!(
        "3056301006072a8648ce3d020106052b8104000a03420004{}",
        "11".repeat(64)
    );
    for body in [
        json!({}),
        json!({ "PublicKey": base64(&crate::given::bytes(&secp256k1)) }),
    ] {
        let replay = StaticReplayClient::new(vec![answer(200, &body.to_string())]);
        let keys = keys_answered_by(&replay, &Chain::given(&made_up_credentials()));
        assert_eq!(
            keys.public_key(&made_up_key()).await.err(),
            Some(Failure::Unreadable),
            "{body}"
        );
    }
}
