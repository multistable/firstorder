// SPDX-License-Identifier: Apache-2.0
//! A policy as the store keeps it.

use std::collections::BTreeMap;

use wire::board::PolicyNumber;

/// A policy as the store keeps it: its number, and its files' texts, each under its file's name, as they were read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptPolicy {
    /// Its number, from 1, one more with each policy kept.
    pub number: PolicyNumber,
    /// Its files' texts, each under its file's name.
    pub files: BTreeMap<String, String>,
}
