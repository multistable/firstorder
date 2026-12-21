// SPDX-License-Identifier: Apache-2.0
//! The forge that `dev read` asks: GitHub, asked by the account whose token the program's environment holds.

use std::ffi::OsString;

use cli::{FORGE_TOKEN_VARIABLE, Forge, Unasked};
use landing_infrastructure::{ADDRESS, GitHub};
use wire::landing::{ForgeFailure, PullFound, PullRef};
use wire::{Code, Refusal};

/// The forge, with what the program's environment and its composition gave it.
pub(crate) struct OnGitHub {
    /// The value of `FIRSTORDER_FORGE_TOKEN`, where it is set.
    pub(crate) token: Option<OsString>,
}

impl Forge for OnGitHub {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Unasked>> {
        let token = match self.token.clone().filter(|token| !token.is_empty()) {
            None => None,
            Some(token) => Some(token.into_string().map_err(|_| {
                unasked(
                    Code::Usage,
                    &format!("`{FORGE_TOKEN_VARIABLE}` is no UTF-8 text, and a token is."),
                    &format!("Set `{FORGE_TOKEN_VARIABLE}` to a token that the forge gave, or unset it to ask by no account."),
                )
            })?),
        };
        let forge = GitHub::new(ADDRESS, token).map_err(|unbuilt| {
            unasked(
                Code::Bug,
                &format!("{unbuilt}."),
                "Give the machine the roots of trust that its system keeps, and run it again.",
            )
        })?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| {
                unasked(
                    Code::Bug,
                    &format!("The runtime did not start: {error}."),
                    "Run it again; where it fails again, report it.",
                )
            })?;
        Ok(runtime.block_on(landing_ports::Forge::read(&forge, pulls)))
    }
}

/// Returns why the forge was not asked.
fn unasked(code: Code, message: &str, fix: &str) -> Box<Unasked> {
    Box::new(Unasked {
        refusal: Refusal::new(code, message),
        fix: fix.to_owned(),
    })
}
