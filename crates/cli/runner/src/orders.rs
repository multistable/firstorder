// SPDX-License-Identifier: Apache-2.0
//! Whose word a runner takes for a work order: that of the engine that signed it, by the key that the runner was given, or, where it was given none, that of the program that hands it the claim.

use std::fmt::Debug;
use std::sync::Arc;

use wire::access::{KeyId, Signature};
use wire::flow::HandedClaim;

use crate::WhyUnstarted;

/// The key that signs the work orders of a cell's engine, by which a signature is checked and none is made. Whoever runs a pool gives it to the pool's runner, and never the program that hands the runner its claims, since it tells what that program wrote itself.
pub trait OrderKey: Debug + Send + Sync {
    /// Returns whether `signature` is one of `message`, byte for byte, by the key whose id is `key`, where that is this one.
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool;
}

/// What a runner starts an attempt from, a closed set.
#[derive(Clone, Debug)]
pub enum Orders {
    /// The work order that its engine signed, by this key, and nothing that its claim holds beside it but the attempt's token.
    SignedBy(Arc<dyn OrderKey>),
    /// The work order as the program handed it, with no check of who wrote it, since the runner was given no key.
    Unchecked,
}

impl Orders {
    /// Returns the claim that the attempt of `claim` may be started from. Where the runner has a key, its work order is read from the very text that the engine signed, once the signature holds, so that the order that `claim` holds beside that text decides nothing and reaches no launcher; and when the claim was handed out, which nothing signs, is left out, so that what runs the attempt counts the order's minutes from its own start. Where the runner has no key, it is `claim` as it came.
    ///
    /// # Errors
    ///
    /// Returns why no order of `claim` is known for the engine's: it has none that is signed, the signature does not hold, or what was signed is no JSON object.
    pub(crate) fn of(&self, claim: &HandedClaim) -> Result<HandedClaim, WhyUnstarted> {
        let key = match self {
            Self::SignedBy(key) => key,
            Self::Unchecked => return Ok(claim.clone()),
        };
        let signed = claim.signed_order.as_ref();
        let signed = signed.ok_or(WhyUnstarted::Unsigned)?;
        let text = signed.text.as_bytes();
        signed
            .signed_by()
            .filter(|(by, signature)| key.holds(by, text, signature))
            .ok_or(WhyUnstarted::WrongSignature)?;
        let work_order = serde_json::from_slice(text)
            .map_err(|error| WhyUnstarted::Unreadable(error.to_string()))?;
        Ok(HandedClaim {
            work_order,
            claimed: None,
            ..claim.clone()
        })
    }
}
