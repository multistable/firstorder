// SPDX-License-Identifier: Apache-2.0
//! What guards a repository, which `dev guards` asks of the same forge as `dev read`, by the same token, through landing.

use cli::{DevGuards, Refused};
use landing_application::guards;
use wire::landing::{ForgeFailure, GuardLine, RepositoryName};

use crate::machine::runtime;

use super::OnGitHub;

impl DevGuards for OnGitHub<'_> {
    fn guards(
        &self,
        repositories: &[RepositoryName],
    ) -> Result<Vec<Result<Vec<GuardLine>, ForgeFailure>>, Box<Refused>> {
        runtime(tokio::runtime::Builder::new_current_thread())?
            .block_on(async { Ok(guards(&self.forge()?, repositories).await) })
    }
}

#[cfg(test)]
mod tests;
