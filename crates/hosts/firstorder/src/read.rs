// SPDX-License-Identifier: Apache-2.0
//! The forge that `dev read` asks through landing, as the engine does, and that `serve` hands the engine: GitHub at the address that the program's composition gives, asked by the account whose token the program's environment holds.

use std::ffi::OsString;

use cli::{DevRead, FORGE_TOKEN_VARIABLE, Refused};
use landing_application::Landing;
use landing_infrastructure::{GitHub, Unbuilt};
use wire::landing::{ForgeFailure, PullFound, PullRef};
use wire::{Code, Refusal};

/// The forge, with what the program's environment and its composition gave it.
pub(crate) struct OnGitHub<'a> {
    /// The address of GitHub's REST API: `ADDRESS` in the program, a stand-in's in a test.
    pub(crate) address: &'a str,
    /// The value of `FIRSTORDER_FORGE_TOKEN`, where it is set.
    pub(crate) token: Option<OsString>,
}

impl OnGitHub<'_> {
    /// Returns GitHub at the address, asked by the account whose token is set, or by none where none is: built, and asked nothing. It is built in a runtime, which its client takes.
    ///
    /// # Errors
    ///
    /// `usage` where the token is no UTF-8 text, or holds a character that no header may hold; `bug` where the client finds no roots of trust on this machine.
    pub(crate) fn forge(&self) -> Result<GitHub, Box<Refused>> {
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
        GitHub::new(self.address, token).map_err(|unbuilt| match unbuilt {
            Unbuilt::Token => unasked(
                Code::Usage,
                &format!("`{FORGE_TOKEN_VARIABLE}` holds a character that no header may hold, as a control character or a line's end, and a token holds none."),
                &format!("Set `{FORGE_TOKEN_VARIABLE}` to the token alone, with no line's end after it, or unset it to ask by no account."),
            ),
            Unbuilt::Client(_) => unasked(
                Code::Bug,
                &format!("{unbuilt}."),
                "Give the machine the roots of trust that its system keeps, and run it again.",
            ),
        })
    }
}

impl DevRead for OnGitHub<'_> {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Refused>> {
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
        runtime.block_on(async {
            let landing = Landing::new(self.forge()?);
            Ok(landing.ask(pulls).await)
        })
    }
}

/// Returns why the forge was not asked.
fn unasked(code: Code, message: &str, fix: &str) -> Box<Refused> {
    Box::new(Refused {
        refusal: Refusal::new(code, message),
        fix: fix.to_owned(),
    })
}

#[cfg(test)]
mod tests;
