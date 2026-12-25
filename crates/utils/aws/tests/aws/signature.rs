// SPDX-License-Identifier: Apache-2.0
//! A signature as the key service gives it, ECDSA's in DER, turned to its fixed form, r then s: on published values, on short ones, and what is none.

use firstorder_aws::{NoSignature, Signature};
use ring::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey};

use crate::given::{
    RFC_6979_X, RFC_6979_Y, SAMPLE_R, SAMPLE_S, TEST_R, TEST_S, bytes, sample_in_der,
};

/// A signature in DER turns to r then s, each as 32 bytes, and is kept as it was given.
///
/// Scenario: RFC 6979's two signatures with SHA-256 by its key of P-256 (appendix A.2.5), of `sample`, whose r and s each have their first bit set, and of `test`, whose s does not; each written in DER as X.690 writes it, with the zero byte before a number whose first bit is set; each read.
///
/// Expected behavior:
/// - each fixed form is the published r, then the published s;
/// - each is kept as it was given;
/// - each fixed form is one that a verifier of ES256 takes, for its message and the published key.
#[test]
fn a_signature_in_der_turns_to_r_then_s() {
    for (message, der, r, s) in [
        ("sample", sample_in_der(), SAMPLE_R, SAMPLE_S),
        (
            "test",
            bytes(&format!("3045022100{TEST_R}0220{TEST_S}")),
            TEST_R,
            TEST_S,
        ),
    ] {
        let signature = Signature::read(&der).unwrap();
        assert_eq!(
            signature.fixed().as_slice(),
            bytes(&format!("{r}{s}")),
            "{message}"
        );
        assert_eq!(signature.as_given(), der, "{message}");
        let point = bytes(&format!("04{RFC_6979_X}{RFC_6979_Y}"));
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point)
            .verify(message.as_bytes(), signature.fixed())
            .unwrap();
    }
}

/// A short r or s, one whose first bytes are zero, keeps its place in the fixed form.
///
/// Scenario: two made-up signatures in DER: one whose r is 31 bytes and whose s is the one byte `01`; one whose r is 31 bytes whose first bit is set, written with its zero byte before it, and whose s is 32 bytes.
///
/// Expected behavior:
/// - the first turns to a zero byte and r's 31, then 31 zero bytes and `01`;
/// - the second turns to a zero byte and r's 31, then s as it is.
#[test]
fn a_short_r_or_s_keeps_its_place() {
    let r31 = "7f112233445566778899aabbccddeeff00112233445566778899aabbccddee";
    let high31 = "80112233445566778899aabbccddeeff00112233445566778899aabbccddee";
    let s32 = "0102030405060708091011121314151617181920212223242526272829303132";
    for (der, fixed) in [
        (
            format!("3024021f{r31}020101"),
            format!("00{r31}{}01", "00".repeat(31)),
        ),
        (
            format!("3044022000{high31}0220{s32}"),
            format!("00{high31}{s32}"),
        ),
    ] {
        assert_eq!(
            Signature::read(&bytes(&der)).unwrap().fixed().as_slice(),
            bytes(&fixed),
            "{der}"
        );
    }
}

/// Bytes that are not a signature of ECDSA in DER, of r and s each below 2²⁵⁶, are none.
///
/// Scenario: a made-up signature in DER, of an r of 32 bytes and an s of one, as X.690 writes it; then the same bytes, each changed in one thing of X.690's form or of a signature's: no bytes; a set where the sequence stands; the sequence's length one short, and one long; its length in two bytes; s with a zero byte that it does not need; s negative; s zero; r of 33 bytes; a bit string where r stands; a third integer; a byte after s, inside the sequence; and a byte after the sequence.
///
/// Expected behavior:
/// - the signature as X.690 writes it is one;
/// - each of the changed ones is none.
#[test]
fn bytes_that_are_not_a_signature_in_der_are_none() {
    let r = "7f".repeat(32);
    let s = "01";
    assert!(Signature::read(&bytes(&format!("30250220{r}0201{s}"))).is_ok());
    for der in [
        String::new(),
        format!("3125 0220{r}0201{s}"),
        format!("3024 0220{r}0201{s}"),
        format!("3026 0220{r}0201{s}"),
        format!("308125 0220{r}0201{s}"),
        format!("3026 0220{r}020200{s}"),
        format!("3025 0220{r}020180"),
        format!("3025 0220{r}020100"),
        format!("3026 022101{r}0201{s}"),
        format!("3025 0320{r}0201{s}"),
        format!("3028 0220{r}0201{s}0201{s}"),
        format!("3026 0220{r}0201{s}00"),
        format!("3025 0220{r}0201{s}00"),
    ] {
        let der = der.replace(' ', "");
        assert_eq!(Signature::read(&bytes(&der)), Err(NoSignature), "{der}");
    }
}
