// SPDX-License-Identifier: Apache-2.0
//! What a refusal of a part says, read apart, as the program's own tests read it: written once here and reached by each.

use cli::Refused;
use serde_json::Value;
use wire::{Code, Open};

/// Returns the code, the message, the fix and the details of `refused`.
pub(crate) fn parts(refused: &Refused) -> (Open<Code>, String, String, Value) {
    let written = serde_json::to_value(&refused.refusal).unwrap();
    (
        refused.refusal.code(),
        refused.refusal.to_string(),
        refused.fix.clone(),
        written["details"].clone(),
    )
}

/// Returns the finer cause of `refused`, as a caller reads it, null where it says none.
pub(crate) fn reason(refused: &Refused) -> Value {
    serde_json::to_value(&refused.refusal).unwrap()["reason"].clone()
}
