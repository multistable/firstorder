// SPDX-License-Identifier: Apache-2.0
//! The keys that the front signs attempt tokens with and checks them by, the key that the engine signs work orders with, and the public half by which a runner (of a pool) checks those, held in the program itself: read from the files that a line of `serve` or of `pool run` names, or, for `up`, drawn as it starts. Each is a key of ECDSA over P-256. A private half leaves this module in no answer, no refusal and no log line. Which files are read, and how each other is refused, is in `files`.

mod files;

use std::fmt::{self, Debug, Formatter};
use std::future::{Future, ready};
use std::path::Path;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use cli::Refused;
use ring::agreement::{self, ECDH_P256, EphemeralPrivateKey, agree_ephemeral};
use ring::rand::SystemRandom;
use ring::signature::{
    ECDSA_P256_SHA256_FIXED, ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair,
    UnparsedPublicKey,
};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{PrivatePkcs8KeyDer, SubjectPublicKeyInfoDer};
use sha2::{Digest, Sha256};
use wire::access::{KeyId, KnownKeys, Signature, Signatures, Unsigned};

pub(super) use files::Signer;
use files::{Checker, Half};

#[cfg(test)]
pub(super) mod tests;

/// What the public half of every key of P-256 opens with in a file, before its point: an X.509 `SubjectPublicKeyInfo` in DER, as RFC 5480 writes one, which names the algorithm and the curve.
const PUBLIC_HALF: [u8; 26] = [
    0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a,
    0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00,
];

/// The keys that a part of the program holds: one that signs, and, for the front, at most one more, which signs nothing and whose signatures it still takes, so that a key is replaced while what the last one signed goes on. A clone is of the handle, and copies no key.
#[derive(Clone)]
pub(super) struct Keys(Arc<Held>);

/// What [`Keys`] holds.
struct Held {
    /// The key that signs.
    signing: EcdsaKeyPair,
    /// Its public half.
    own: PublicHalf,
    /// The public half of the key that signs nothing.
    other: Option<PublicHalf>,
    /// Where the number that each signature draws comes from, the system.
    random: SystemRandom,
}

impl Keys {
    /// Reads the keys of a front from their files, each in PEM: that of `signing`, a private key as PKCS#8, which signs, and, where there is one, that of `checking`, a public key, which signs nothing.
    ///
    /// # Errors
    ///
    /// `usage` where a file is not read, as [`Half::read`] says, or holds no such key.
    pub(super) fn read(signing: &Path, checking: Option<&Path>) -> Result<Self, Box<Refused>> {
        Self::private(Signer::Front, signing, || {
            let checking = checking.map(|path| PublicHalf::read(Checker::Front, path));
            checking.transpose()
        })
    }

    /// Reads the key of an engine from its file `signing`, a private key as PKCS#8 in PEM, which signs. It holds no other, since the engine checks no signature: a runner (of a pool) does.
    ///
    /// # Errors
    ///
    /// `usage` where the file is not read, as [`Half::read`] says, or holds no such key.
    pub(super) fn read_engines(signing: &Path) -> Result<Self, Box<Refused>> {
        Self::private(Signer::Engine, signing, || Ok(None))
    }

    /// Reads the private key of `signer` from the file `path`, and then what `other` gives beside it, which signs nothing.
    ///
    /// # Errors
    ///
    /// What `other` refuses; and `usage` where the file is not read, as [`Half::read`] says, or holds no such key.
    fn private(
        signer: Signer,
        path: &Path,
        other: impl FnOnce() -> Result<Option<PublicHalf>, Box<Refused>>,
    ) -> Result<Self, Box<Refused>> {
        let half = Half::Private(signer);
        let held = half.read(path)?;
        let other = other()?;
        PrivatePkcs8KeyDer::from_pem_slice(&held)
            .ok()
            .and_then(|der| Self::of(der.secret_pkcs8_der(), other))
            .ok_or_else(|| half.keyless(path))
    }

    /// Draws the key of `signer`, a part that no line names one for, which `up` runs, and says on a log line at `info` that it did, and for which part. The key is kept nowhere, so no program that starts after takes what it signed.
    ///
    /// # Errors
    ///
    /// `bug` where the system gives no random bytes.
    pub(super) fn drawn(signer: Signer) -> Result<Self, Box<Refused>> {
        let random = SystemRandom::new();
        let keys = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &random)
            .ok()
            .and_then(|der| Self::of(der.as_ref(), None))
            .ok_or_else(|| Refused::bug("The system gave no random bytes to draw a key from."))?;
        tracing::info!(
            event = "serve.signing_key",
            outcome = "drawn",
            part = signer.part()
        );
        Ok(keys)
    }

    /// Returns the keys of which `der`, a private key as PKCS#8, signs and `other` does not; none where `der` is no such key of P-256, with its public half.
    fn of(der: &[u8], other: Option<PublicHalf>) -> Option<Self> {
        let random = SystemRandom::new();
        let signing =
            EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, der, &random).ok()?;
        let own = PublicHalf::of(signing.public_key().as_ref())?;
        Some(Self(Arc::new(Held {
            signing,
            own,
            other,
            random,
        })))
    }
}

impl Signatures for Keys {
    fn signing_key(&self) -> &KeyId {
        &self.0.own.id
    }

    fn sign(&self, message: &[u8]) -> impl Future<Output = Result<Signature, Unsigned>> + Send {
        let signed = self.0.signing.sign(&self.0.random, message).ok();
        let bytes = signed.and_then(|signed| signed.as_ref().try_into().ok());
        ready(bytes.map(Signature::new).ok_or(Unsigned))
    }
}

impl KnownKeys for Keys {
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool {
        let other = self.0.other.iter();
        other
            .chain([&self.0.own])
            .any(|half| half.holds(key, message, signature))
    }
}

impl Debug for Keys {
    /// Writes the ids of the keys, which are no secret, and nothing else of them.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let id = |half: &PublicHalf| half.id.as_str().to_owned();
        formatter
            .debug_struct("Keys")
            .field("signing", &id(&self.0.own))
            .field("checking", &self.0.other.as_ref().map(id))
            .finish()
    }
}

/// Reads the public half of the key that an engine signs its work orders with from the file `path`, which `pool run` names by `--order-key`: what the pool's runner checks each order by before it starts one, and its text, as PEM, which each session is given to check its own by again. The text is written from the key, and is not the file's own, so that nothing else that the file holds, a private half after the public one above all, is given to a session.
///
/// # Errors
///
/// `usage` where the file is not read, as [`Half::read`] says, or holds no public key of P-256.
pub(crate) fn order_key(path: &Path) -> Result<(Arc<dyn KnownKeys>, String), Box<Refused>> {
    let half = PublicHalf::read(Checker::Runner, path)?;
    let text = half.written();
    Ok((Arc::new(half), text))
}

/// The public half of a key, with the id that it gives the key: the one way in which this program checks a signature, for whoever holds no more of the key.
struct PublicHalf {
    /// The key's id.
    id: KeyId,
    /// The key's point, uncompressed: `04`, its x and its y.
    point: Vec<u8>,
}

impl PublicHalf {
    /// Reads the public key of the file `path`, in PEM, for `checker`.
    ///
    /// # Errors
    ///
    /// `usage` where the file is not read, as [`Half::read`] says, or holds no public key of P-256.
    fn read(checker: Checker, path: &Path) -> Result<Self, Box<Refused>> {
        let half = Half::Public(checker);
        let held = half.read(path)?;
        SubjectPublicKeyInfoDer::from_pem_slice(&held)
            .ok()
            .and_then(|der| Self::of(der.strip_prefix(&PUBLIC_HALF)?))
            .filter(Self::is_on_the_curve)
            .ok_or_else(|| half.keyless(path))
    }

    /// Returns the public half as the text of a file of its own, in PEM, as `openssl pkey -pubout` writes it.
    fn written(&self) -> String {
        let text = STANDARD.encode([&PUBLIC_HALF[..], &self.point].concat());
        let lines = text.as_bytes().chunks(64).map(String::from_utf8_lossy);
        let lines = lines.collect::<Vec<_>>().join("\n");
        format!("-----BEGIN PUBLIC KEY-----\n{lines}\n-----END PUBLIC KEY-----\n")
    }

    /// Returns whether the key's point is one of P-256, which [`Self::of`] does not ask. The library that checks a signature says of a point that is none only that no signature holds by it, so that is asked here, where a file gives the point: a key is agreed with it, which the library does with a point of the curve alone, and is dropped.
    fn is_on_the_curve(&self) -> bool {
        let point = agreement::UnparsedPublicKey::new(&ECDH_P256, &self.point);
        EphemeralPrivateKey::generate(&ECDH_P256, &SystemRandom::new())
            .is_ok_and(|drawn| agree_ephemeral(drawn, &point, |_| ()).is_ok())
    }

    /// Returns the public half whose point is `point`; none where that is not `04` and then 64 bytes. Its id is the SHA-256 of what RFC 7638 takes of such a key, as JSON with no space and in this order: its curve, its sort, its x and its y.
    fn of(point: &[u8]) -> Option<Self> {
        let (x, y) = point.strip_prefix(&[4])?.split_first_chunk::<32>()?;
        let y = <&[u8; 32]>::try_from(y).ok()?;
        let [x, y] = [x, y].map(|half| URL_SAFE_NO_PAD.encode(half));
        let named = format!(r#"{{"crv":"P-256","kty":"EC","x":"{x}","y":"{y}"}}"#);
        Some(Self {
            id: KeyId::read(&URL_SAFE_NO_PAD.encode(Sha256::digest(named)))?,
            point: point.to_vec(),
        })
    }
}

impl KnownKeys for PublicHalf {
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool {
        let by = UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, &self.point);
        *key == self.id && by.verify(message, signature.bytes()).is_ok()
    }
}
