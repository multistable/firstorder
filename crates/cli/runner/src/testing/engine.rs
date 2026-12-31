// SPDX-License-Identifier: Apache-2.0
//! An engine's key in memory: it signs a work order's text for a test, and is what a runner checks it by.

use wire::access::{KeyId, Signature};
use wire::flow::SignedOrder;

use crate::OrderKey;

/// The key of a test's engine, by its id. Its signature folds each byte of the id, and then of the text that it is of, into 64, so that a text of one other byte has another signature, and one text has another by each key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineKey(KeyId);

impl EngineKey {
    /// Returns the key whose id is `id`, or none where that is not written as a key's id is.
    #[must_use]
    pub fn read(id: &str) -> Option<Self> {
        KeyId::read(id).map(Self)
    }

    /// Returns `text` as the engine that holds the key signs it.
    #[must_use]
    pub fn signs(&self, text: &str) -> SignedOrder {
        SignedOrder::new(text.to_owned(), &self.0, &self.signature(text.as_bytes()))
    }

    /// Returns the key's signature of `message`.
    fn signature(&self, message: &[u8]) -> Signature {
        let mut folded = [0_u8; 64];
        for byte in self.0.as_str().as_bytes().iter().chain(message) {
            folded.rotate_left(1);
            folded[0] = folded[0].rotate_left(1) ^ byte;
        }
        Signature::new(folded)
    }
}

impl OrderKey for EngineKey {
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool {
        *key == self.0 && *signature == self.signature(message)
    }
}
