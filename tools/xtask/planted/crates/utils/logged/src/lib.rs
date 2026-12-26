// SPDX-License-Identifier: Apache-2.0
//! A planted crate: each module holds faults, each refused by the one rule that it names, then
//! lines that keep those rules, refused by none.

pub mod failures;
pub mod lines;
pub mod renamed;
pub mod spans;
