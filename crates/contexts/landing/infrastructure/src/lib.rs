// SPDX-License-Identifier: Apache-2.0
//! Landing's adapters: the forge, read on GitHub, and its deliveries, told from anyone else's and read into what they say; and the forge tokens of the program's app, minted and revoked there.
//!
//! [`GitHub`] meets the port `Forge` of `firstorder-landing-ports`: it asks GitHub's REST API for each pull, and reads its answer into a pull as found, or into the failure (of the forge) that says why the pull was not found. GitHub's words stop here: its body becomes a pull's text, and its statuses and headers a failure (of the forge).
//!
//! [`GitHubTokens`] meets the port `ForgeTokens`: it asks as the program's app, an [`App`], by a proof (of the app) that the app's key signs, an [`AppKey`] that whoever puts the program together gives.
//!
//! [`deliveries`] says whether what arrived is a delivery (of the forge), and reads one into its heading, its envelope and what it says.

pub mod deliveries;
mod failure;
mod github;
mod proof;
mod pull;
mod tokens;

pub use github::{ADDRESS, GitHub, Unbuilt};
pub use proof::{App, AppClient, AppKey};
pub use tokens::GitHubTokens;
