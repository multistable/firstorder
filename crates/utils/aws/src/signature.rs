// SPDX-License-Identifier: Apache-2.0
//! A key's signature of a digest: as the key service gives it, ECDSA's in DER, and turned to the fixed form that a JSON web token signed with ES256 carries.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// The bytes of each of r and s in the fixed form: the size of a number below the order of P-256.
const HALF: usize = 32;

/// A key's signature of a digest, as the key service gave it, ECDSA's in DER, and in its fixed form: r, then s, each as 32 bytes, the larger first, as a JSON web token signed with ES256 carries it where the key is of P-256. Its bytes do not name the key's curve, and a key of secp256k1 makes one of the same form: the key's public key tells them apart ([`Keys::public_key`](crate::Keys::public_key)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    /// The signature as the service gave it.
    given: Vec<u8>,
    /// r, then s.
    fixed: [u8; 2 * HALF],
}

impl Signature {
    /// Reads `given`, a signature of ECDSA in DER, as X.690 writes one, and turns it to its fixed form: a sequence of two integers, r then s, each greater than zero, below 2²⁵⁶ and in its shortest form, the sequence's length in one byte, and nothing after it. Each integer is written in its fixed form with as many zero bytes before it as make it 32 bytes, so that a short r or s, one whose first bytes are zero, keeps its place.
    ///
    /// # Errors
    ///
    /// [`NoSignature`] where `given` is not that.
    pub fn read(given: &[u8]) -> Result<Self, NoSignature> {
        let (&tag, rest) = given.split_first().ok_or(NoSignature)?;
        let (&length, body) = rest.split_first().ok_or(NoSignature)?;
        // A length of more than one byte, which X.690 writes for a sequence of more than 127,
        // is refused by what follows: two integers of at most 33 bytes fill 70 at most.
        if tag != 0x30 || usize::from(length) != body.len() {
            return Err(NoSignature);
        }
        let (r, rest) = integer(body)?;
        let (s, rest) = integer(rest)?;
        if !rest.is_empty() {
            return Err(NoSignature);
        }
        let mut fixed = [0; 2 * HALF];
        let (left, right) = fixed.split_at_mut(HALF);
        left.get_mut(HALF - r.len()..)
            .ok_or(NoSignature)?
            .copy_from_slice(r);
        right
            .get_mut(HALF - s.len()..)
            .ok_or(NoSignature)?
            .copy_from_slice(s);
        Ok(Self {
            given: given.to_vec(),
            fixed,
        })
    }

    /// Returns the signature as the key service gave it, ECDSA's in DER.
    #[must_use]
    pub fn as_given(&self) -> &[u8] {
        &self.given
    }

    /// Returns its fixed form: r, then s, each as 32 bytes.
    #[must_use]
    pub const fn fixed(&self) -> &[u8; 2 * HALF] {
        &self.fixed
    }
}

/// Returns the bytes of the integer that `der` begins with, without the zero byte that keeps a number positive, and what follows it, where it is greater than zero, below 2²⁵⁶ and written in its shortest form.
fn integer(der: &[u8]) -> Result<(&[u8], &[u8]), NoSignature> {
    let (&tag, rest) = der.split_first().ok_or(NoSignature)?;
    let (&length, rest) = rest.split_first().ok_or(NoSignature)?;
    let (number, after) = rest
        .split_at_checked(usize::from(length))
        .ok_or(NoSignature)?;
    if tag != 0x02 {
        return Err(NoSignature);
    }
    let digits = match number {
        [0x00, next, ..] if next & 0x80 != 0 => number.get(1..).ok_or(NoSignature)?,
        [first, ..] if first & 0x80 == 0 && *first != 0 => number,
        _ => return Err(NoSignature),
    };
    if digits.len() > HALF {
        return Err(NoSignature);
    }
    Ok((digits, after))
}

/// Why bytes are no signature of ECDSA in DER of a number below 2²⁵⁶ for each of r and s. It keeps nothing of the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoSignature;

impl Display for NoSignature {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A signature of ECDSA in DER is a sequence of two integers, r then s, each greater than zero, below 2^256 and in its shortest form, and these bytes are none.",
        )
    }
}

impl Error for NoSignature {}
