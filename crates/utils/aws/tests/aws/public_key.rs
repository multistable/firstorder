// SPDX-License-Identifier: Apache-2.0
//! A key's public key, read from the form in which the key service gives it, and what is none.

use firstorder_aws::{NoPublicKey, PublicKey};

use crate::given::{RFC_6979_X, RFC_6979_Y, bytes, rfc_6979_public_key};

/// A public key of P-256 in the form that the key service gives it reads as its point's x and y.
///
/// Scenario: RFC 6979's key of P-256 (appendix A.2.5), written as an X.509 `SubjectPublicKeyInfo` in DER as RFC 5480 writes one; read.
///
/// Expected behavior:
/// - its x is the published x;
/// - its y is the published y.
#[test]
fn a_public_key_of_p256_reads_as_its_point() {
    let public_key = PublicKey::read(&rfc_6979_public_key()).unwrap();
    assert_eq!(public_key.x().as_slice(), bytes(RFC_6979_X));
    assert_eq!(public_key.y().as_slice(), bytes(RFC_6979_Y));
}

/// Bytes that are not a public key of P-256, its point uncompressed, are none.
///
/// Scenario: RFC 6979's key in the service's form, changed in one thing each: no bytes; its last byte cut off; a byte after it; its point compressed, as RFC 5480 writes one; the curve secp256k1 (1.3.132.0.10) in place of P-256; and RSA's algorithm (1.2.840.113549.1.1.1) in place of `id-ecPublicKey`.
///
/// Expected behavior:
/// - each is no public key.
#[test]
fn bytes_that_are_not_a_public_key_of_p256_are_none() {
    let whole = rfc_6979_public_key();
    let point = format!("{RFC_6979_X}{RFC_6979_Y}");
    for (what, given) in [
        ("no bytes", Vec::new()),
        ("cut short", whole[..whole.len() - 1].to_vec()),
        ("a byte after it", [whole.as_slice(), &[0]].concat()),
        (
            "compressed",
            bytes(&format!(
                "3039301306072a8648ce3d020106082a8648ce3d03010703220003{RFC_6979_X}"
            )),
        ),
        (
            "secp256k1",
            bytes(&format!(
                "3056301006072a8648ce3d020106052b8104000a03420004{point}"
            )),
        ),
        (
            "RSA's algorithm",
            bytes(&format!(
                "305b301506092a864886f70d01010106082a8648ce3d03010703420004{point}"
            )),
        ),
    ] {
        assert_eq!(PublicKey::read(&given), Err(NoPublicKey), "{what}");
    }
}
