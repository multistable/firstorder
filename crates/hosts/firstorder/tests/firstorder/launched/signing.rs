// SPDX-License-Identifier: Apache-2.0
//! An engine's key, drawn for a test or read from the file of the tests' own engine, by the library that the program signs with: it signs a work order as the program's engine does, and is what a runner checks one by.

use ring::rand::SystemRandom;
use ring::signature::{
    ECDSA_P256_SHA256_FIXED, ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair,
    UnparsedPublicKey,
};
use wire::access::{KeyId, KnownKeys, Signature};
use wire::flow::SignedOrder;

use crate::calls::attempts::thumbprint;

/// The key, with its id, which the program gives a key of its own too.
#[derive(Debug)]
pub(crate) struct EnginesKey {
    /// The key.
    pair: EcdsaKeyPair,
    /// Its id.
    id: KeyId,
}

impl EnginesKey {
    /// Draws a key.
    pub(crate) fn drawn() -> Self {
        let (method, random) = (&ECDSA_P256_SHA256_FIXED_SIGNING, SystemRandom::new());
        let der = EcdsaKeyPair::generate_pkcs8(method, &random).unwrap();
        Self::of(EcdsaKeyPair::from_pkcs8(method, der.as_ref(), &random).unwrap())
    }

    /// Returns `pair` as an engine's key.
    pub(crate) fn of(pair: EcdsaKeyPair) -> Self {
        let id = thumbprint(&pair);
        Self { pair, id }
    }

    /// Returns `text` as an engine that holds the key signs it.
    pub(crate) fn signs(&self, text: String) -> SignedOrder {
        let signature = self.pair.sign(&SystemRandom::new(), text.as_bytes());
        let signature = signature.unwrap().as_ref().try_into().unwrap();
        SignedOrder::new(text, &self.id, &Signature::new(signature))
    }
}

impl KnownKeys for EnginesKey {
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool {
        let point = self.pair.public_key().as_ref();
        let by = UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point);
        *key == self.id && by.verify(message, signature.bytes()).is_ok()
    }
}
