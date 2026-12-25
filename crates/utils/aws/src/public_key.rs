// SPDX-License-Identifier: Apache-2.0
//! A key's public key, read from the form in which the key service gives it.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// What every public key of P-256 begins with in the form that the key service gives it, an X.509 `SubjectPublicKeyInfo` in DER, as RFC 5480 writes one: the sequence of 89 bytes; the algorithm, `id-ecPublicKey` (1.2.840.10045.2.1) on the curve `secp256r1` (1.2.840.10045.3.1.7); and the bit string of 66 bytes, with no bit unused, that holds the point, uncompressed (`04`).
const P256: [u8; 27] = [
    0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a,
    0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00, 0x04,
];

/// The public key of a key of P-256 that the key service holds, as a verifier of its signatures takes it: the point's two coordinates, x and y, each as 32 bytes, the larger first. It is no secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicKey {
    /// The point's x.
    x: [u8; 32],
    /// The point's y.
    y: [u8; 32],
}

impl PublicKey {
    /// Reads `given`, a public key in the form that the key service gives it: the 27 bytes that begin every public key of P-256 with its point uncompressed, then x and y, and nothing after them. DER writes each such key in those bytes alone, so a key of another curve or algorithm, or a point compressed, is none.
    ///
    /// # Errors
    ///
    /// [`NoPublicKey`] where `given` is not that.
    pub fn read(given: &[u8]) -> Result<Self, NoPublicKey> {
        let point = given.strip_prefix(&P256).ok_or(NoPublicKey)?;
        let (x, y) = point.split_first_chunk::<32>().ok_or(NoPublicKey)?;
        let y = <[u8; 32]>::try_from(y).map_err(|_| NoPublicKey)?;
        Ok(Self { x: *x, y })
    }

    /// Returns the point's x.
    #[must_use]
    pub const fn x(&self) -> &[u8; 32] {
        &self.x
    }

    /// Returns the point's y.
    #[must_use]
    pub const fn y(&self) -> &[u8; 32] {
        &self.y
    }
}

/// Why bytes are no public key of P-256 in the form that the key service gives it. It keeps nothing of the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoPublicKey;

impl Display for NoPublicKey {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A public key of P-256 is an X.509 SubjectPublicKeyInfo in DER of the algorithm id-ecPublicKey on the curve secp256r1, its point uncompressed, and these bytes are none.",
        )
    }
}

impl Error for NoPublicKey {}
