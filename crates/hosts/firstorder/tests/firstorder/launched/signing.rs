// SPDX-License-Identifier: Apache-2.0
//! An engine's key, drawn for a test, by the library that the program signs with: it signs a work order as the program's engine does, and is what a runner checks one by.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::digest::{SHA256, digest};
use ring::rand::SystemRandom;
use ring::signature::{
    ECDSA_P256_SHA256_FIXED, ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair,
    UnparsedPublicKey,
};
use runner::OrderKey;
use wire::access::{KeyId, Signature};
use wire::flow::SignedOrder;

/// The key, with its id. A key's id is a text that its reader compares with the one that it holds, so the digest of the point is as good a one here as the thumbprint that the program gives its own.
#[derive(Debug)]
pub(crate) struct EnginesKey {
    /// The key.
    pair: EcdsaKeyPair,
    /// Its id.
    id: KeyId,
}

impl EnginesKey {
    /// Draws a key.
    pub(super) fn drawn() -> Self {
        let (method, random) = (&ECDSA_P256_SHA256_FIXED_SIGNING, SystemRandom::new());
        let der = EcdsaKeyPair::generate_pkcs8(method, &random).unwrap();
        let pair = EcdsaKeyPair::from_pkcs8(method, der.as_ref(), &random).unwrap();
        let id = URL_SAFE_NO_PAD.encode(digest(&SHA256, pair.public_key().as_ref()));
        Self {
            pair,
            id: KeyId::read(&id).unwrap(),
        }
    }

    /// Returns `text` as an engine that holds the key signs it.
    pub(super) fn signs(&self, text: String) -> SignedOrder {
        let signature = self.pair.sign(&SystemRandom::new(), text.as_bytes());
        let signature = signature.unwrap().as_ref().try_into().unwrap();
        SignedOrder::new(text, &self.id, &Signature::new(signature))
    }
}

impl OrderKey for EnginesKey {
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool {
        let point = self.pair.public_key().as_ref();
        let by = UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point);
        *key == self.id && by.verify(message, signature.bytes()).is_ok()
    }
}
