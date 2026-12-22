// SPDX-License-Identifier: Apache-2.0
//! Landing's adapters: the forge, read on GitHub.
//!
//! [`GitHub`] meets the port `Forge` of `firstorder-landing-ports`: it asks GitHub's REST API for each pull, and reads its answer into a pull as found, or into the failure (of the forge) that says why the pull was not found. GitHub's words stop here: its body becomes a pull's text, and its statuses and headers a failure (of the forge).

mod failure;
mod github;
mod pull;

pub use github::{ADDRESS, GitHub, Unbuilt};
