// SPDX-License-Identifier: Apache-2.0
//! The forge tokens (of an installation) of the program's app, as one value over the port that the host built it with.

use std::pin::Pin;

use landing_domain::{CardWrites, ForgeRights, ForgeToken, InstallationId, TokenRepositories};
use landing_ports::{ForgeTokens, Unminted, Unrevoked};
use wire::access::Kind;
use wire::{Open, Time};

/// What a call of the port answers, boxed.
type Answered<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The forge tokens, as [`AppTokens`] holds them: [`ForgeTokens`], its answers boxed, so that the value names no forge's type.
trait HeldTokens: Send + Sync {
    /// Mints a token, as [`ForgeTokens::mint`] does.
    fn minted<'a>(
        &'a self,
        installation: InstallationId,
        repositories: &'a TokenRepositories,
        rights: ForgeRights,
        at: Time,
    ) -> Answered<'a, Result<ForgeToken, Unminted>>;

    /// Revokes `token`, as [`ForgeTokens::revoke`] does.
    fn revoked<'a>(
        &'a self,
        token: &'a ForgeToken,
        at: Time,
    ) -> Answered<'a, Result<(), Unrevoked>>;
}

impl<T: ForgeTokens> HeldTokens for T {
    fn minted<'a>(
        &'a self,
        installation: InstallationId,
        repositories: &'a TokenRepositories,
        rights: ForgeRights,
        at: Time,
    ) -> Answered<'a, Result<ForgeToken, Unminted>> {
        Box::pin(self.mint(installation, repositories, rights, at))
    }

    fn revoked<'a>(
        &'a self,
        token: &'a ForgeToken,
        at: Time,
    ) -> Answered<'a, Result<(), Unrevoked>> {
        Box::pin(self.revoke(token, at))
    }
}

/// The forge tokens (of an installation) of the program's app, as a context above asks for them: by the kind of the session that a token is for, and never by its rights.
pub struct AppTokens {
    /// The port that mints and revokes them.
    tokens: Box<dyn HeldTokens>,
}

impl AppTokens {
    /// Returns the forge tokens over `tokens`.
    #[must_use]
    pub fn new(tokens: impl ForgeTokens + 'static) -> Self {
        Self {
            tokens: Box::new(tokens),
        }
    }

    /// Mints a token of `installation` that opens `repositories`, for a session of the kind `kind` on a card whose tags say `writes` of its writes, with the rights that law 30 gives such a session; `at` is the time now.
    ///
    /// # Errors
    ///
    /// The case of [`Unminted`] that holds.
    pub async fn mint(
        &self,
        installation: InstallationId,
        repositories: &TokenRepositories,
        kind: &Open<Kind>,
        writes: CardWrites,
        at: Time,
    ) -> Result<ForgeToken, Unminted> {
        let rights = ForgeRights::of(kind, writes);
        self.tokens
            .minted(installation, repositories, rights, at)
            .await
    }

    /// Revokes `token`, so that it opens nothing from then on; `at` is the time now. One that opens nothing already is no failure.
    ///
    /// # Errors
    ///
    /// The case of [`Unrevoked`] that holds: the token may still open what it opened, and asking again may answer.
    pub async fn revoke(&self, token: &ForgeToken, at: Time) -> Result<(), Unrevoked> {
        self.tokens.revoked(token, at).await
    }
}
