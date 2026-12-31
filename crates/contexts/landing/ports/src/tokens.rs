// SPDX-License-Identifier: Apache-2.0
//! The forge as the program's app asks it, as a port: a forge token (of an installation), minted and revoked.

use landing_domain::{ForgeRights, ForgeToken, InstallationId, TokenRepositories};
use wire::Time;

use crate::Failed;

/// The forge tokens (of an installation) of the program's app. An adapter puts one question to the forge for each call, and none a second time by itself, so that whoever calls it decides when to ask again.
pub trait ForgeTokens: Send + Sync {
    /// Mints a token of `installation` that opens `repositories` with `rights`, and nothing else, by a proof (of the app) that is made at `at`, the time now.
    ///
    /// # Errors
    ///
    /// The case of [`Unminted`] that holds. Whichever it is, a token that the forge may have made all the same is told to nobody.
    fn mint(
        &self,
        installation: InstallationId,
        repositories: &TokenRepositories,
        rights: ForgeRights,
        at: Time,
    ) -> impl Future<Output = Result<ForgeToken, Unminted>> + Send;

    /// Revokes `token`, so that it opens nothing from then on. One that opens nothing already, since it ended or was revoked before, is no failure. It asks for no proof (of the app), so a program with no key (of the app) revokes one too.
    ///
    /// # Errors
    ///
    /// The forge's own failure: the token may still open what it opened, and asking again may answer. It is never [`Failed::Refused`], which is how the forge says that it takes the token no more.
    fn revoke(&self, token: &ForgeToken) -> impl Future<Output = Result<(), Failed>> + Send;
}

/// Why there is no token, each case for what whoever asked does next. It holds nothing that the forge wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unminted {
    /// The program was given no key (of the app), so it asked the forge nothing: the same meets the same until it is given one.
    NoKey,
    /// The key (of the app) signed no proof, so the forge was asked nothing: the same may be asked again.
    Unsigned,
    /// The forge gives no such token: it holds no such installation, or one that is suspended, or the installation covers not all of the repositories, or the app not all of the rights. The same meets the same until a person changes it at the forge.
    NotGiven,
    /// The forge gave a token that opens something else than what was asked for, or did not say what it opens. It was dropped.
    NotAsAsked,
    /// The forge itself failed, as the case says: refused, where it did not take the proof (of the app).
    Failed(Failed),
}
