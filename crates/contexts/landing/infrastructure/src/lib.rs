// SPDX-License-Identifier: Apache-2.0
//! Landing's adapters: the forge, read on GitHub, and its deliveries, told from anyone else's and read into what they say.
//!
//! [`GitHub`] meets the port `Forge` of `firstorder-landing-ports`: it asks GitHub's REST API for each pull, and reads its answer into a pull as found, or into the failure (of the forge) that says why the pull was not found; and it asks, a question each, for the pulls of a branch, for what stands on a pull, by GitHub's GraphQL API, and for whether a person may write. GitHub's words stop here: its body becomes a pull's text, and its statuses and headers a failure (of the forge).
//!
//! [`deliveries`] says whether what arrived is a delivery (of the forge), and reads one into its heading, its envelope and what it says.

pub mod deliveries;
mod failure;
mod github;
mod on_pull;
mod pull;
mod standing;

pub use github::{ADDRESS, GitHub, Unbuilt};
