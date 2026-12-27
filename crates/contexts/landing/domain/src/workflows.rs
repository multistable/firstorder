// SPDX-License-Identifier: Apache-2.0
//! A repository's workflows, as far as whether a push to a branch starts one, as law 20 of landing's page states.
//!
//! No word of the forge's for a part of a workflow is in a name here: whatever reads a workflow's text turns the forge's words into these values.

mod branches;

pub use branches::{BranchFilter, BranchPattern, Reach};
