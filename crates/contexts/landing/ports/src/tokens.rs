// SPDX-License-Identifier: Apache-2.0
//! The forge as the program's app asks it, as a port: a forge token (of an installation), minted and revoked, and whether an installation covers a repository, which the forge says by a token of that one.

use landing_domain::{
    AskedRepository, CoveredRepository, ForgeRights, ForgeToken, InstallationId, TokenRepositories,
};
use wire::Time;
use wire::landing::Login;

use crate::Failed;

/// The forge tokens (of an installation) of the program's app. An adapter puts one question to the forge for each call, and for [`ForgeTokens::covers`] one more, which ends the token of the first; and none a second time by itself, so that whoever calls it decides when to ask again.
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

    /// Revokes `token`, so that it opens nothing from then on; `at` is the time now. One that opens nothing already, since it ended or was revoked before, is no failure. It asks for no proof (of the app), so a program with no key (of the app) revokes one too.
    ///
    /// # Errors
    ///
    /// The case of [`Unrevoked`] that holds. Whichever it is, the token may still open what it opened, and asking again may answer.
    fn revoke(
        &self,
        token: &ForgeToken,
        at: Time,
    ) -> impl Future<Output = Result<(), Unrevoked>> + Send;

    /// Asks whether `installation`, which stands on the account named `account`, covers `repository`, and returns that repository as the forge says it now; `at` is the time now. The forge says it by a token that opens that repository alone, with the right to read its metadata and no other, which ends in this call and is told to nobody.
    ///
    /// # Errors
    ///
    /// The case of [`Uncovered`] that holds. That the token was not ended is none: it ends by itself within the hour, and what the forge said stands.
    fn covers(
        &self,
        installation: InstallationId,
        account: &Login,
        repository: &AskedRepository,
        at: Time,
    ) -> impl Future<Output = Result<CoveredRepository, Uncovered>> + Send;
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

/// Why a token was not revoked. It holds nothing that the forge wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unrevoked {
    /// The forge does not know the token yet: it does not take it, and made it so lately that the token may work a moment later. Where the token is gone all the same, asking again says so once it is older.
    NotKnownYet,
    /// The forge itself failed, as the case says. It is never [`Failed::Refused`]: that the forge does not take a token says that it is gone, or not known yet.
    Failed(Failed),
}

/// Why the forge does not say that an installation covers a repository, each case for what whoever asked does next: [`Uncovered::NotCovered`] alone says something of the repository. It holds nothing that the forge wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uncovered {
    /// The program was given no key (of the app), so it asked the forge nothing: the same meets the same until it is given one.
    NoKey,
    /// The key (of the app) signed no proof, so the forge was asked nothing: the same may be asked again.
    Unsigned,
    /// The installation does not cover the repository: it was not chosen at the forge, or is not there, or is named under another account's name. The forge may say the same where it was asked too often, so that asking again may answer. One that is named under another account's name meets the same until the name or the account's is changed.
    NotCovered,
    /// The forge no longer lets the app use the installation: it was suspended, or taken away. The same meets the same until a person changes it at the forge.
    InstallationRefused,
    /// The forge's token opens something else than what was asked for, or more, or the forge did not say what it opens. Nothing of the answer was believed.
    NotAsAsked,
    /// The forge itself failed, as the case says: refused, where it did not take the proof (of the app).
    Failed(Failed),
}
