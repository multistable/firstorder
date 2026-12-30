// SPDX-License-Identifier: Apache-2.0
//! The keys that the front signs with and checks by, held in the program itself: read from the files that a line of `serve` names, or, for `up`, drawn as it starts. Each is a key of ECDSA over P-256. A private half leaves this module in no answer, no refusal and no log line.

use std::fmt::{self, Debug, Formatter};
use std::fs::File;
use std::future::{Future, ready};
use std::io::{self, Read};
use std::iter;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cli::Refused;
use client::quoted;
use ring::rand::SystemRandom;
use ring::signature::{
    ECDSA_P256_SHA256_FIXED, ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair,
    UnparsedPublicKey,
};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{PrivatePkcs8KeyDer, SubjectPublicKeyInfoDer};
use serde_json::Value;
use sha2::{Digest, Sha256};
use wire::access::{KeyId, Signature, Signatures, Unsigned};

#[cfg(test)]
pub(super) mod tests;

/// What the public half of every key of P-256 opens with in a file, before its point: an X.509 `SubjectPublicKeyInfo` in DER, as RFC 5480 writes one, which names the algorithm and the curve.
const PUBLIC_HALF: [u8; 26] = [
    0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a,
    0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00,
];

/// The keys that a front holds: one that signs, and at most one more, which signs nothing and whose signatures it still takes, so that a key is replaced while what the last one signed goes on. A clone is of the handle, and copies no key.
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
    /// `usage` where a file cannot be read, may be used by others than its owner, or holds no such key.
    pub(super) fn read(signing: &Path, checking: Option<&Path>) -> Result<Self, Box<Refused>> {
        let held = Half::Private.read(signing)?;
        let other = checking.map(PublicHalf::read).transpose()?;
        PrivatePkcs8KeyDer::from_pem_slice(&held)
            .ok()
            .and_then(|der| Self::of(der.secret_pkcs8_der(), other))
            .ok_or_else(|| Half::Private.keyless(signing))
    }

    /// Draws the key of a front that no line names one for, which `up` runs, and says on a log line at `info` that it did. The key is kept nowhere, so no program that starts after takes what it signed.
    ///
    /// # Errors
    ///
    /// `bug` where the system gives no random bytes.
    pub(super) fn drawn() -> Result<Self, Box<Refused>> {
        let random = SystemRandom::new();
        let keys = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &random)
            .ok()
            .and_then(|der| Self::of(der.as_ref(), None))
            .ok_or_else(|| Refused::bug("The system gave no random bytes to draw a key from."))?;
        tracing::info!(event = "serve.signing_key", outcome = "drawn");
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

    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool {
        iter::once(&self.0.own)
            .chain(&self.0.other)
            .find(|half| half.id == *key)
            .is_some_and(|half| {
                UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, &half.point)
                    .verify(message, signature.bytes())
                    .is_ok()
            })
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

/// The public half of a key, with the id that it gives the key.
struct PublicHalf {
    /// The key's id.
    id: KeyId,
    /// The key's point, uncompressed: `04`, its x and its y.
    point: Vec<u8>,
}

impl PublicHalf {
    /// Reads the public key of the file `path`, in PEM.
    ///
    /// # Errors
    ///
    /// `usage` where the file cannot be read, may be written by others than its owner, or holds no public key of P-256.
    fn read(path: &Path) -> Result<Self, Box<Refused>> {
        let held = Half::Public.read(path)?;
        SubjectPublicKeyInfoDer::from_pem_slice(&held)
            .ok()
            .and_then(|der| Self::of(der.strip_prefix(&PUBLIC_HALF)?))
            .ok_or_else(|| Half::Public.keyless(path))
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

/// Which half of a key a file holds, as the flag that names the file says.
#[derive(Clone, Copy)]
enum Half {
    /// The private one, of the key that signs.
    Private,
    /// The public one, of a key that signs nothing.
    Public,
}

impl Half {
    /// Returns the flag that names the file.
    const fn flag(self) -> &'static str {
        match self {
            Self::Private => "--signing-key",
            Self::Public => "--checking-key",
        }
    }

    /// Returns whether a file with the rights `mode`, of the user `owner`, is its owner's alone: of a private half, that nobody else may read or write it, but the group of a file of root's, which may read it, as a cluster hands a secret to a program that is not root; and of a public one, that nobody else may write it.
    const fn is_owners(self, mode: u32, owner: u32) -> bool {
        let barred = match self {
            Self::Private if owner == 0 => 0o037,
            Self::Private => 0o077,
            Self::Public => 0o022,
        };
        mode & barred == 0
    }

    /// Reads the file `path` whole, where it is its owner's alone. The rights are asked of the file that was opened, so that no other that takes its name meanwhile is read by them.
    ///
    /// # Errors
    ///
    /// `usage` where the file cannot be read, or is not its owner's alone.
    fn read(self, path: &Path) -> Result<Vec<u8>, Box<Refused>> {
        let read = || -> io::Result<Option<Vec<u8>>> {
            let mut file = File::open(path)?;
            let about = file.metadata()?;
            if !self.is_owners(about.mode(), about.uid()) {
                return Ok(None);
            }
            let mut held = Vec::new();
            file.read_to_end(&mut held)?;
            Ok(Some(held))
        };
        read()
            .map_err(|error| {
                let fix = format!("Give `{}` a file that this user may read.", self.flag());
                self.refused(path, &format!("cannot be read: {error}"), &fix)
            })?
            .ok_or_else(|| self.not_owners(path))
    }

    /// Refuses the file `path`, which is not its owner's alone.
    fn not_owners(self, path: &Path) -> Box<Refused> {
        let shown = quoted(&path.display().to_string());
        match self {
            Self::Private => self.refused(
                path,
                "may be read or written by others than its owner",
                &format!(
                    "Let its owner alone read it, as `chmod 600 {shown}`, or its group too where root owns it, as `chmod 440 {shown}`; and make another key where others may have read this one."
                ),
            ),
            Self::Public => self.refused(
                path,
                "may be written by others than its owner",
                &format!("Let its owner alone write it, as `chmod 644 {shown}`."),
            ),
        }
    }

    /// Refuses the file `path`, which holds no such half. The command that makes a key asks for the curve by its name, since the `openssl` of macOS writes the curve's numbers where it is not asked, and a key written so is not read.
    fn keyless(self, path: &Path) -> Box<Refused> {
        let (why, fix) = match self {
            Self::Private => (
                "holds no private key of P-256 in PEM, as PKCS#8 with its public half",
                "Make one with `openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve`.",
            ),
            Self::Public => (
                "holds no public key of P-256 in PEM",
                "Write a key's own with `openssl pkey -pubout`.",
            ),
        };
        self.refused(path, why, fix)
    }

    /// Refuses the file `path` for `why`, with `fix`. It says nothing of what the file holds.
    fn refused(self, path: &Path, why: &str, fix: &str) -> Box<Refused> {
        let shown = path.display().to_string();
        let message = format!("The file that `{}` names, `{shown}`, {why}.", self.flag());
        Refused::usage(&message, fix).told([("path", Value::from(shown))])
    }
}
