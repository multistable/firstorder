// SPDX-License-Identifier: Apache-2.0
//! The key service: a key's signature of a digest, and a key's public key.

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};

use aws_sdk_kms::Client;
use aws_sdk_kms::config::retry::RetryConfig;
use aws_sdk_kms::config::{BehaviorVersion, SharedAsyncSleep};
use aws_sdk_kms::primitives::Blob;
use aws_sdk_kms::types::{MessageType, SigningAlgorithmSpec};
use aws_smithy_async::rt::sleep::TokioSleep;

use crate::chain::Chain;
use crate::failure::Failure;
use crate::https::Https;
use crate::public_key::PublicKey;
use crate::region::Region;
use crate::signature::Signature;

/// The key service of AWS in one region, asked with the credentials that a chain finds, through a client of HTTPS. Each call is made once and never again by the crate, since the service is paid for each signature, so whether to ask again is the caller's. Its `Debug` writes nothing of it.
#[derive(Clone)]
pub struct Keys {
    /// The SDK's client of the service.
    client: Client,
}

impl Keys {
    /// Returns the key service of `region`, asked with what `chain` finds, through `https`.
    #[must_use]
    pub fn new(region: &Region, chain: &Chain, https: &Https) -> Self {
        let config = aws_sdk_kms::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(aws_sdk_kms::config::Region::new(region.as_str().to_owned()))
            .credentials_provider(chain.sdk())
            .http_client(https.sdk())
            .sleep_impl(SharedAsyncSleep::new(TokioSleep::new()))
            .retry_config(RetryConfig::disabled())
            .build();
        Self {
            client: Client::from_conf(config),
        }
    }

    /// Returns the signature of `digest` by `key`, ECDSA's of a digest of SHA-256 (`ECDSA_SHA_256`), as the service gave it and turned to its fixed form, in one call. The service's answer does not name the key's curve, and a key of secp256k1 signs with that algorithm as a key of P-256 does, so the signature of either is answered: [`Keys::public_key`] is what refuses a key that is not of P-256, and a caller that signs JSON web tokens with ES256 asks for its key's public key first.
    ///
    /// # Errors
    ///
    /// The [`Failure`] that says why the service gave none, [`Failure::Unreadable`] where it gave one that is not ECDSA's in DER of two numbers below 2²⁵⁶.
    pub async fn sign(&self, key: &Key, digest: &Digest) -> Result<Signature, Failure> {
        let given = self
            .signed(key, digest, SigningAlgorithmSpec::EcdsaSha256)
            .await?;
        Signature::read(given.as_ref()).map_err(|_| Failure::Unreadable)
    }

    /// Returns the signature of `digest` by `key`, RSASSA-PKCS1-v1_5's of a digest of SHA-256 (`RSASSA_PKCS1_V1_5_SHA_256`), in one call: the bytes that the service gave, which are the signature that a JSON web token signed with RS256 carries. The service refuses a key that is not of RSA.
    ///
    /// # Errors
    ///
    /// The [`Failure`] that says why the service gave none, [`Failure::Unreadable`] where its answer holds none.
    pub async fn sign_rsa(&self, key: &Key, digest: &Digest) -> Result<Vec<u8>, Failure> {
        self.signed(key, digest, SigningAlgorithmSpec::RsassaPkcs1V15Sha256)
            .await
            .map(Blob::into_inner)
    }

    /// Returns what `key` makes of `digest` by `algorithm`, as the service gave it, in one call.
    async fn signed(
        &self,
        key: &Key,
        digest: &Digest,
        algorithm: SigningAlgorithmSpec,
    ) -> Result<Blob, Failure> {
        let answer = self
            .client
            .sign()
            .key_id(key.as_str())
            .message(Blob::new(digest.as_bytes().as_slice()))
            .message_type(MessageType::Digest)
            .signing_algorithm(algorithm)
            .send()
            .await
            .map_err(|error| Failure::of(&error))?;
        answer.signature.ok_or(Failure::Unreadable)
    }

    /// Returns the public key of `key`, in one call.
    ///
    /// # Errors
    ///
    /// The [`Failure`] that says why the service gave none, [`Failure::Unreadable`] where it gave one that is not of P-256.
    pub async fn public_key(&self, key: &Key) -> Result<PublicKey, Failure> {
        let answer = self
            .client
            .get_public_key()
            .key_id(key.as_str())
            .send()
            .await
            .map_err(|error| Failure::of(&error))?;
        let given = answer.public_key.ok_or(Failure::Unreadable)?;
        PublicKey::read(given.as_ref()).map_err(|_| Failure::Unreadable)
    }
}

impl Debug for Keys {
    /// Writes that it is the key service, and nothing of its client, which holds its chain.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Keys { .. }")
    }
}

/// A key that the key service holds, named as the service takes a name of one: its id, its ARN, or an alias, as `alias/<name>`. It is no secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    /// The key's name, as it was read.
    name: String,
}

impl Key {
    /// The longest name that the service takes, in characters.
    const LONGEST: usize = 2048;

    /// Reads `name` as a key's name.
    ///
    /// # Errors
    ///
    /// [`NoKey`] where `name` is empty or longer than 2048 characters, the bounds that the service takes.
    pub fn read(name: &str) -> Result<Self, NoKey> {
        if name.is_empty() || name.chars().count() > Self::LONGEST {
            return Err(NoKey);
        }
        Ok(Self {
            name: name.to_owned(),
        })
    }

    /// Returns the key's name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

/// Why a text names no key. It keeps nothing of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoKey;

impl Display for NoKey {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A key of the key service is named by its id, its ARN or an alias, of 1 to 2048 characters, and this text is none.",
        )
    }
}

impl Error for NoKey {}

/// A digest of SHA-256, of 32 bytes, which a key signs in place of the message that it digests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Digest {
    /// The digest's bytes.
    bytes: [u8; 32],
}

impl Digest {
    /// Returns the digest whose bytes are `bytes`, as SHA-256 gave them.
    #[must_use]
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// Returns the digest's bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }
}
