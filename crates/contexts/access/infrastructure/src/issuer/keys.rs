// SPDX-License-Identifier: Apache-2.0
//! The published keys (of an issuer): each read from the issuer's set into the one method that it is of, and the key that a token names found among them, by the rules of RFC 7517, <https://www.rfc-editor.org/rfc/rfc7517>, and RFC 7518, section 6, <https://www.rfc-editor.org/rfc/rfc7518#section-6>.

use access_ports::Untrusted;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::signature::{
    ECDSA_P256_SHA256_FIXED, RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents, UnparsedPublicKey,
};
use serde::Deserialize;
use serde_json::Value;

/// How many bytes the modulus of an RSA key of 2,048 bits holds, which RFC 7518, section 3.3, has as the smallest key of this method.
const SMALLEST: usize = 256;

/// How many bytes a coordinate of a key on the curve P-256 is written in: RFC 7518, section 6.2.1.2.
const COORDINATE: usize = 32;

/// The method (of a key): how the holder of the private key signs, and how the key that is published checks it. The set is closed: neither method is symmetric, since whoever could check such a signature could make one, and `none` is no method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Method {
    /// RSA over SHA-256, with the padding of PKCS #1 version 1.5: `RS256`.
    Rs256,
    /// ECDSA on the curve P-256, over SHA-256: `ES256`.
    Es256,
}

impl Method {
    /// Returns the method that a header or a published key names `name`; none where it is neither of the two.
    pub(super) fn named(name: &str) -> Option<Self> {
        match name {
            "RS256" => Some(Self::Rs256),
            "ES256" => Some(Self::Es256),
            _ => None,
        }
    }
}

/// A key that the issuer publishes for signatures.
#[derive(Clone, Debug)]
pub(super) struct Key {
    /// Its id, where the issuer gives it one.
    id: Option<String>,
    /// What checks a signature.
    material: Material,
}

/// What checks a signature, of each of the two methods.
#[derive(Clone, Debug)]
enum Material {
    /// An RSA key: its modulus and its exponent.
    Rsa(RsaPublicKeyComponents<Vec<u8>>),
    /// A point of the curve P-256.
    P256(UnparsedPublicKey<Vec<u8>>),
}

/// A key as an issuer publishes it, with the members that say what it is and what it is for. Any other member is let pass.
#[derive(Deserialize)]
struct Published {
    /// Its type.
    kty: String,
    /// Its id.
    kid: Option<String>,
    /// What it is for.
    #[serde(rename = "use")]
    purpose: Option<String>,
    /// What it may be used to do.
    key_ops: Option<Vec<String>>,
    /// The one method that it is for.
    alg: Option<String>,
    /// An RSA key's modulus.
    n: Option<String>,
    /// An RSA key's exponent.
    e: Option<String>,
    /// The curve of a key that is a point.
    crv: Option<String>,
    /// The point's first coordinate.
    x: Option<String>,
    /// The point's second coordinate.
    y: Option<String>,
}

impl Key {
    /// Reads `published`; none where it is not for signatures, is of no method that the program takes, names another method than its own, or is an RSA key under 2,048 bits. An issuer may publish such a key beside those that it signs by, so it is passed over, and is no failure of the set.
    fn read(published: &Value) -> Option<Self> {
        let published = Published::deserialize(published).ok()?;
        let signs = published.purpose.is_none_or(|purpose| purpose == "sig")
            && published
                .key_ops
                .is_none_or(|may| may.iter().any(|one| one == "verify"));
        if !signs {
            return None;
        }
        let material = match (published.kty.as_str(), published.crv.as_deref()) {
            ("RSA", None) => rsa(&published.n?, &published.e?)?,
            ("EC", Some("P-256")) => p256(&published.x?, &published.y?)?,
            _ => return None,
        };
        let key = Self {
            id: published.kid,
            material,
        };
        published
            .alg
            .is_none_or(|name| Method::named(&name) == Some(key.method()))
            .then_some(key)
    }

    /// Returns its method, which its type alone says.
    const fn method(&self) -> Method {
        match self.material {
            Material::Rsa(_) => Method::Rs256,
            Material::P256(_) => Method::Es256,
        }
    }

    /// Whether the holder of its private key signed `message` with `signature`, by its own method.
    pub(super) fn signed(&self, message: &[u8], signature: &[u8]) -> bool {
        match &self.material {
            Material::Rsa(key) => key.verify(&RSA_PKCS1_2048_8192_SHA256, message, signature),
            Material::P256(key) => key.verify(message, signature),
        }
        .is_ok()
    }
}

/// Returns the RSA key of the modulus `n` and the exponent `e`, as they are published; none where one is not base64url, or the modulus is under 2,048 bits: it holds fewer bytes, or as many with the first bit unset. A longer one that begins with a byte of zeros, which RFC 7518, section 6.3.1.1, has no issuer write, is refused as each signature is checked.
fn rsa(n: &str, e: &str) -> Option<Material> {
    let n = URL_SAFE_NO_PAD.decode(n).ok()?;
    let e = URL_SAFE_NO_PAD.decode(e).ok()?;
    let first = *n.first()?;
    let small = n.len() < SMALLEST || (n.len() == SMALLEST && first < 0x80);
    (!small).then_some(Material::Rsa(RsaPublicKeyComponents { n, e }))
}

/// Returns the key on the curve P-256 whose coordinates are `x` and `y`, as they are published; none where one is not base64url of [`COORDINATE`] bytes.
fn p256(x: &str, y: &str) -> Option<Material> {
    // The byte that says that both coordinates follow, neither of them compressed.
    let mut point = vec![4];
    for coordinate in [x, y] {
        let bytes = URL_SAFE_NO_PAD.decode(coordinate).ok()?;
        if bytes.len() != COORDINATE {
            return None;
        }
        point.extend(bytes);
    }
    Some(Material::P256(UnparsedPublicKey::new(
        &ECDSA_P256_SHA256_FIXED,
        point,
    )))
}

/// The keys that an issuer publishes for signatures by one of the two methods.
#[derive(Clone, Debug)]
pub(super) struct Keys(Vec<Key>);

/// A set of keys as an issuer publishes it, of whatever type and for whatever use.
#[derive(Deserialize)]
struct Set {
    /// The keys.
    keys: Vec<Value>,
}

impl Keys {
    /// Reads `body`, what the address of the issuer's keys answered; none where it is no set of keys.
    pub(super) fn read(body: &[u8]) -> Option<Self> {
        let set: Set = serde_json::from_slice(body).ok()?;
        Some(Self(set.keys.iter().filter_map(Key::read).collect()))
    }

    /// Whether one of them has the id `id`.
    pub(super) fn holds(&self, id: &str) -> bool {
        self.0.iter().any(|key| key.id.as_deref() == Some(id))
    }

    /// Returns the key that signed a token whose header names the key `id`, where it names one, and says that it is signed by `method`.
    ///
    /// The key's own method is the one that counts: the header's is compared with it, and never chooses how a signature is checked.
    ///
    /// # Errors
    ///
    /// [`Untrusted::UnknownKey`] where there is none; [`Untrusted::SeveralKeys`] where more than one key has that id, or where the header names none and more than one key is of that method, since which of them signed is then a guess; and [`Untrusted::Method`] where the key is of another method.
    pub(super) fn of(&self, id: Option<&str>, method: Method) -> Result<&Key, Untrusted> {
        let mut serving = self.0.iter().filter(|key| match id {
            Some(id) => key.id.as_deref() == Some(id),
            None => key.method() == method,
        });
        let key = serving.next().ok_or(Untrusted::UnknownKey)?;
        if serving.next().is_some() {
            return Err(Untrusted::SeveralKeys);
        }
        if key.method() != method {
            return Err(Untrusted::Method);
        }
        Ok(key)
    }
}
