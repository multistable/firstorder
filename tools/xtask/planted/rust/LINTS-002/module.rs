// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

// The fault: it holds for every item of the module.
#[expect(dead_code, reason = "it is planted")]
mod quiet {
    fn unused() {}
}
