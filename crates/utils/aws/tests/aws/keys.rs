// SPDX-License-Identifier: Apache-2.0
//! The key service, answered in its place by the SDK's replay client: a digest signed and its signature turned, one signed with RSA, a key's public key read, and each call made once.

use aws_smithy_http_client::test_util::StaticReplayClient;
use firstorder_aws::{Chain, Digest, Failure};
use serde_json::{Value, json};

use crate::given::{
    RFC_6979_X, RFC_6979_Y, SAMPLE_DIGEST, SAMPLE_R, SAMPLE_S, SECP256K1_R, SECP256K1_S,
    SECP256K1_X, SECP256K1_Y, answer, base64, bytes, keys_answered_by, made_up_credentials,
    made_up_key, rfc_6979_public_key, sample_in_der,
};

/// Returns the one request that `replay` was sent: its method, its address, its target, its authorization and its body as JSON.
fn the_one_request(replay: &StaticReplayClient) -> (String, String, String, String, Value) {
    let requests = replay.actual_requests().collect::<Vec<_>>();
    assert_eq!(requests.len(), 1);
    let request = requests[0];
    let header = |name: &str| request.headers().get(name).unwrap().to_owned();
    (
        request.method().to_owned(),
        request.uri().to_owned(),
        header("x-amz-target"),
        header("authorization"),
        serde_json::from_slice(request.body().bytes().unwrap()).unwrap(),
    )
}

/// A digest is signed by a key in one call, and the service's signature is given as it came and turned to r then s.
///
/// Scenario: the key service of `eu-west-2`, asked with made-up credentials, answered in its place with RFC 6979's signature of `sample` (appendix A.2.5) in DER; a made-up key is asked to sign the SHA-256 of `sample`.
///
/// Expected behavior:
/// - one request is sent, a `POST` to the service's address in the region, its target `TrentService.Sign`;
/// - it is signed with the made-up access key's id, for the key service of the region;
/// - its body names the key, the digest in base64, that it is a digest, and ECDSA with SHA-256;
/// - the signature is the one that the service gave, and its fixed form is the published r, then s.
#[tokio::test]
async fn a_digest_is_signed_in_one_call_and_its_signature_turned() {
    let digest = bytes(SAMPLE_DIGEST);
    let replay = StaticReplayClient::new(vec![answer(
        200,
        &json!({
            "Signature": base64(&sample_in_der()),
            "SigningAlgorithm": "ECDSA_SHA_256",
        })
        .to_string(),
    )]);
    let keys = keys_answered_by(&replay, &Chain::given(&made_up_credentials()));
    let signature = keys
        .sign(
            &made_up_key(),
            &Digest::new(digest.clone().try_into().unwrap()),
        )
        .await
        .unwrap();
    let (method, address, target, authorization, body) = the_one_request(&replay);
    assert_eq!(method, "POST");
    assert_eq!(address, "https://kms.eu-west-2.amazonaws.com/");
    assert_eq!(target, "TrentService.Sign");
    assert!(
        authorization.contains("Credential=MADE-UP-KEY-ID/")
            && authorization.contains("/eu-west-2/kms/aws4_request"),
        "{authorization}"
    );
    assert_eq!(
        body,
        json!({
            "KeyId": "alias/made-up-key",
            "Message": base64(&digest),
            "MessageType": "DIGEST",
            "SigningAlgorithm": "ECDSA_SHA_256",
        })
    );
    assert_eq!(signature.as_given(), sample_in_der());
    assert_eq!(
        signature.fixed().as_slice(),
        bytes(&format!("{SAMPLE_R}{SAMPLE_S}"))
    );
}

/// A digest is signed by a key of RSA in one call, and the service's signature is given as it came.
///
/// Scenario: the key service, answered in its place first with a made-up signature of 256 bytes, as a key of 2048 bits makes, and then with no signature; a made-up key is asked to sign the SHA-256 of `sample` with RSA, once against each.
///
/// Expected behavior:
/// - the first is one request, its target `TrentService.Sign`, whose body names the key, the digest in base64, that it is a digest, and RSASSA-PKCS1-v1_5 with SHA-256; its signature is the 256 bytes;
/// - the second fails as an answer that cannot be read.
#[tokio::test]
async fn a_digest_is_signed_with_rsa_in_one_call_and_given_as_it_came() {
    let digest = bytes(SAMPLE_DIGEST);
    let signed_by = async |replay: &StaticReplayClient| {
        let keys = keys_answered_by(replay, &Chain::given(&made_up_credentials()));
        let digest = Digest::new(digest.clone().try_into().unwrap());
        keys.sign_rsa(&made_up_key(), &digest).await
    };
    let signature = json!({ "Signature": base64(&[0xfb; 256]) }).to_string();
    let signs = StaticReplayClient::new(vec![answer(200, &signature)]);
    let signs_nothing = StaticReplayClient::new(vec![answer(200, "{}")]);

    assert_eq!(signed_by(&signs).await, Ok(vec![0xfb; 256]));
    assert_eq!(signed_by(&signs_nothing).await, Err(Failure::Unreadable));

    let (_, _, target, _, body) = the_one_request(&signs);
    assert_eq!(target, "TrentService.Sign");
    assert_eq!(
        body,
        json!({
            "KeyId": "alias/made-up-key",
            "Message": base64(&digest),
            "MessageType": "DIGEST",
            "SigningAlgorithm": "RSASSA_PKCS1_V1_5_SHA_256",
        })
    );
}

/// A key's public key is read in one call, as its point.
///
/// Scenario: the key service, answered in its place with RFC 6979's key of P-256 (appendix A.2.5) in the form that the service gives a public key; a made-up key's public key is asked for.
///
/// Expected behavior:
/// - one request is sent, its target `TrentService.GetPublicKey`, its body the key's name;
/// - the public key's x and y are the published ones.
#[tokio::test]
async fn a_keys_public_key_is_read_in_one_call() {
    let replay = StaticReplayClient::new(vec![answer(
        200,
        &json!({
            "KeySpec": "ECC_NIST_P256",
            "KeyUsage": "SIGN_VERIFY",
            "PublicKey": base64(&rfc_6979_public_key()),
            "SigningAlgorithms": ["ECDSA_SHA_256"],
        })
        .to_string(),
    )]);
    let keys = keys_answered_by(&replay, &Chain::given(&made_up_credentials()));
    let public_key = keys.public_key(&made_up_key()).await.unwrap();
    let (_, _, target, _, body) = the_one_request(&replay);
    assert_eq!(target, "TrentService.GetPublicKey");
    assert_eq!(body, json!({ "KeyId": "alias/made-up-key" }));
    assert_eq!(public_key.x().as_slice(), bytes(RFC_6979_X));
    assert_eq!(public_key.y().as_slice(), bytes(RFC_6979_Y));
}

/// A key of secp256k1 signs a digest as a key of P-256 does, since the service's answer does not name the key's curve, and only its public key is refused.
///
/// Scenario: the key service, answered in its place as it answers for a key of secp256k1, which also signs with ECDSA over SHA-256: to a signature, with a made-up key's signature of the SHA-256 of `sample` in DER; to a public key, with that key's point in the form that the service gives a public key. A digest is signed with the key, then its public key asked for.
///
/// Expected behavior:
/// - the signature is answered, turned to its r, then its s;
/// - the public key fails as an answer that cannot be read.
#[tokio::test]
async fn a_key_of_another_curve_signs_and_only_its_public_key_is_refused() {
    let signature = bytes(&format!("3045022100{SECP256K1_R}0220{SECP256K1_S}"));
    let public_key = bytes(&format!(
        "3056301006072a8648ce3d020106052b8104000a03420004{SECP256K1_X}{SECP256K1_Y}"
    ));
    let replay = StaticReplayClient::new(vec![
        answer(
            200,
            &json!({
                "Signature": base64(&signature),
                "SigningAlgorithm": "ECDSA_SHA_256",
            })
            .to_string(),
        ),
        answer(
            200,
            &json!({
                "KeySpec": "ECC_SECG_P256K1",
                "KeyUsage": "SIGN_VERIFY",
                "PublicKey": base64(&public_key),
                "SigningAlgorithms": ["ECDSA_SHA_256"],
            })
            .to_string(),
        ),
    ]);
    let keys = keys_answered_by(&replay, &Chain::given(&made_up_credentials()));
    let digest = Digest::new(bytes(SAMPLE_DIGEST).try_into().unwrap());
    let signed = keys.sign(&made_up_key(), &digest).await.unwrap();
    assert_eq!(
        signed.fixed().as_slice(),
        bytes(&format!("{SECP256K1_R}{SECP256K1_S}"))
    );
    assert_eq!(
        keys.public_key(&made_up_key()).await.err(),
        Some(Failure::Unreadable)
    );
}

/// A call that fails is not made again, so that a failed signature is never paid for twice.
///
/// Scenario: the key service, answered in its place first with its internal failure and then with a signature; a digest is signed, one signed with RSA, and a public key asked for, each once against such a service.
///
/// Expected behavior:
/// - each call fails as the service being unavailable;
/// - each sends one request alone.
#[tokio::test]
async fn a_call_that_fails_is_not_made_again() {
    let failure = json!({ "__type": "KMSInternalException", "message": "made up" }).to_string();
    let success = json!({ "Signature": base64(&sample_in_der()) }).to_string();
    let digest = Digest::new([7; 32]);
    for call in ["sign", "sign with RSA", "public key"] {
        let replay = StaticReplayClient::new(vec![answer(500, &failure), answer(200, &success)]);
        let keys = keys_answered_by(&replay, &Chain::given(&made_up_credentials()));
        let answered = match call {
            "sign" => keys.sign(&made_up_key(), &digest).await.err(),
            "sign with RSA" => keys.sign_rsa(&made_up_key(), &digest).await.err(),
            _ => keys.public_key(&made_up_key()).await.err(),
        };
        assert_eq!(answered, Some(Failure::Unavailable), "{call}");
        assert_eq!(replay.actual_requests().count(), 1, "{call}");
    }
}
