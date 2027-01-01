// SPDX-License-Identifier: Apache-2.0
//! What the program reads of one issuer, whoever it is trusted to speak of: its description, its keys, and which of them signed a token. An issuer that signs people in and one that vouches for workloads are read by the same rules, and differ in what their descriptions must give.

use std::sync::Arc;

use access_domain::sign_in;
use access_ports::{Away, Untrusted};
use http::Uri;
use tokio::time::Instant;

use super::description::well_known;
use super::keys::Keys;
use super::reading::Kept;
use super::token::{Members, Token};
use super::{Asker, Unbuilt};

/// The reader of one issuer, with what it holds of it: `D`, what is needed of its description, and its keys.
#[derive(Debug)]
pub(super) struct Reader<D> {
    /// The issuer's name, which its description must give, character by character.
    name: sign_in::Issuer,
    /// The address at which it describes itself.
    well_known: Uri,
    /// What asks it.
    pub(super) asker: Asker,
    /// Reads what its well-known address answered; none where that is no description of the issuer's, or lacks what is needed of one.
    described: fn(&[u8], &sign_in::Issuer) -> Option<D>,
    /// Its description.
    description: Kept<D>,
    /// Its keys.
    keys: Kept<Keys>,
}

impl<D: Send + Sync + 'static> Reader<D> {
    /// Returns the reader of the issuer `name`, whose description `described` reads. The issuer is asked nothing yet.
    ///
    /// # Errors
    ///
    /// The case of [`Unbuilt`] that holds.
    pub(super) fn new(
        name: sign_in::Issuer,
        described: fn(&[u8], &sign_in::Issuer) -> Option<D>,
    ) -> Result<Self, Unbuilt> {
        Ok(Self {
            well_known: well_known(&name).ok_or(Unbuilt::Address)?,
            name,
            asker: Asker::new()?,
            described,
            description: Kept::nothing(),
            keys: Kept::nothing(),
        })
    }

    /// Returns the issuer's description, by the reading that others wait for or by one of its own, where the program does not hold it yet.
    ///
    /// # Errors
    ///
    /// How the reading found the issuer away.
    pub(super) async fn description(&self) -> Result<Arc<D>, Away> {
        self.description
            .first(|by| {
                let (asker, described) = (self.asker.clone(), self.described);
                let (at, name) = (self.well_known.clone(), self.name.clone());
                async move {
                    let body = asker.read(&at, by).await?;
                    described(&body, &name).ok_or(Away::Unreadable)
                }
            })
            .await
    }

    /// Returns the members of what `token` says, where one of the keys that the issuer publishes at `keys_at` signed it. Where none of those that the program holds is known to be the token's, they are read again, or were within the minute, and the token is judged by what was read then, once more and no further.
    ///
    /// # Errors
    ///
    /// How a reading found the issuer away, or why the token is not believed.
    pub(super) async fn signed<E: From<Away> + From<Untrusted>>(
        &self,
        keys_at: &Uri,
        token: &Token<'_>,
    ) -> Result<Members, E> {
        let keys = self.keys.first(|by| self.published(keys_at, by)).await?;
        match token.signed_by(&keys) {
            Err(why) if token.may_be_of_a_later_key(why) => {
                let keys = self.keys.again(|by| self.published(keys_at, by)).await?;
                Ok(token.signed_by(&keys)?)
            }
            told => Ok(told?),
        }
    }

    /// Returns the reading, which ends by `by`, of the keys that the issuer publishes now, at `keys_at`. It holds nothing of this reader's own, since it may outlast whoever asked for it.
    fn published(
        &self,
        keys_at: &Uri,
        by: Instant,
    ) -> impl Future<Output = Result<Keys, Away>> + Send + use<D> {
        let (asker, at) = (self.asker.clone(), keys_at.clone());
        async move {
            let body = asker.read(&at, by).await?;
            Keys::read(&body).ok_or(Away::Unreadable)
        }
    }
}
