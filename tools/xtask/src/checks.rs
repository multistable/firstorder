// SPDX-License-Identifier: Apache-2.0
//! The checks that are this tool's own, each a command that `members.toml` names, and what they read of the tree.

pub(crate) mod map;
pub(crate) mod secrets;
pub(crate) mod shape;
mod tree;
mod workspace;
