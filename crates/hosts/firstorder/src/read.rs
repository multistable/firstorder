// SPDX-License-Identifier: Apache-2.0
//! The forge that `dev read` and `dev guards` ask through landing, as the engine does, and that `serve` hands the engine: GitHub at the address that the program's composition gives, asked by the account whose token the program's environment holds.

use std::ffi::OsString;

use cli::{DevRead, FORGE_TOKEN_VARIABLE, Refused};
use landing_application::Landing;
use landing_infrastructure::{GitHub, Unbuilt};
use outward::{NoRoots, Outward};
use wire::Code;
use wire::landing::{ForgeFailure, PullFound, PullRef};

use crate::machine::runtime;

mod guards;

/// The forge, with what the program's environment and its composition gave it.
pub(crate) struct OnGitHub<'a> {
    /// The address of GitHub's REST API: `ADDRESS` in the program, a stand-in's in a test.
    pub(crate) address: &'a str,
    /// The value of `FIRSTORDER_FORGE_TOKEN`, where it is set.
    pub(crate) token: Option<OsString>,
    /// What makes the client that asks it: [`Outward::new`] in the program, a stand-in's in a test. It is called where a forge is made and not before, since making a client reads the machine's roots of trust, and most commands ask no forge.
    pub(crate) outward: &'a dyn Fn() -> Result<Outward, NoRoots>,
}

impl OnGitHub<'_> {
    /// Returns GitHub at the address, asked by the account whose token is set, or by none where none is: built, and asked nothing.
    ///
    /// # Errors
    ///
    /// `usage` where the token is no UTF-8 text, or holds a character that no header may hold; `bug` where this machine has no roots of trust for a client, or where the address, which is the program's own, may not be asked.
    pub(crate) fn forge(&self) -> Result<GitHub, Box<Refused>> {
        let token = match self.token.clone().filter(|token| !token.is_empty()) {
            None => None,
            Some(token) => Some(token.into_string().map_err(|_| {
                Refused::usage(
                    &format!("`{FORGE_TOKEN_VARIABLE}` is no UTF-8 text, and a token is."),
                    &format!("Set `{FORGE_TOKEN_VARIABLE}` to a token that the forge gave, or unset it to ask by no account."),
                )
            })?),
        };
        let outward = (self.outward)().map_err(|none| {
            Refused::new(
                Code::Bug,
                &format!("GitHub's client could not be made: {none}."),
                "Give the machine the roots of trust that its system keeps, and run it again.",
            )
        })?;
        GitHub::new(outward, self.address, token).map_err(|unbuilt| match unbuilt {
            Unbuilt::Token => Refused::usage(
                &format!("`{FORGE_TOKEN_VARIABLE}` holds a character that no header may hold, as a control character or a line's end, and a token holds none."),
                &format!("Set `{FORGE_TOKEN_VARIABLE}` to the token alone, with no line's end after it, or unset it to ask by no account."),
            ),
            Unbuilt::Address => Refused::bug(&format!("{unbuilt}.")),
        })
    }
}

impl DevRead for OnGitHub<'_> {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Refused>> {
        runtime(tokio::runtime::Builder::new_current_thread())?.block_on(async {
            let landing = Landing::new(self.forge()?);
            Ok(landing.ask(pulls).await)
        })
    }
}

#[cfg(test)]
mod tests;
