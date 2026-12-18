// SPDX-License-Identifier: Apache-2.0
//! A planted crate.

// The fault of private_intra_doc_links: a reader cannot open what is private.
/// Answers, as [`hidden`] does.
pub fn answer() {
    hidden();
}

/// Answers too.
fn hidden() {}
