// SPDX-License-Identifier: Apache-2.0
//! Landing's adapters: the forge, read on GitHub, its deliveries, told from anyone else's and read into what they say, what guards a repository, asked there, its workflows among it, each read from its file, the forge tokens of the program's app, minted and revoked there, and whose an installation of that app is, asked there.
//!
//! [`GitHub`] meets the port `Forge` of `firstorder-landing-ports`: it asks GitHub's REST API for each pull, and reads its answer into a pull as found, or into the failure (of the forge) that says why the pull was not found; and it asks, a question each, for the pulls of a branch, for what stands on a pull, by GitHub's GraphQL API, and for whether a person may write. GitHub's words stop here: its body becomes a pull's text, and its statuses and headers a failure (of the forge).
//!
//! [`GitHubTokens`] meets the port `ForgeTokens`: it asks as the program's app, an [`App`], by a proof (of the app) that the app's key signs, an [`AppKey`] that whoever puts the program together gives. Whether an installation covers a repository it asks by a token of its own, which it ends at once.
//!
//! [`GitHubExchange`] meets the port `Exchange`: it exchanges a code (of the forge) by the app's client id and its [`ClientSecret`], which whoever puts the program together gives, and asks the rest as the person whose token it gets.
//!
//! [`deliveries`] says whether what arrived is a delivery (of the forge), and reads one into its heading, its envelope and what it says.
//!
//! [`GitHub`] meets the port `Guards` too: it asks for a repository's default branch, for the rules that are in force on it and who may bypass each ruleset, for the owners file where a rule asks for an owner's approval, and for each workflow's file.
//!
//! [`workflows`] reads the text of a workflow's file into the value that landing's domain judges, or says why it did not read. It fetches none.

mod app;
pub mod deliveries;
mod failure;
mod github;
mod on_pull;
mod proof;
mod pull;
mod rules;
mod standing;
mod tokens;
pub mod workflows;

pub use app::{ClientSecret, GitHubExchange, SITE};
pub use github::{ADDRESS, GitHub, Unbuilt};
pub use proof::{App, AppClient, AppKey};
pub use tokens::GitHubTokens;
