// SPDX-License-Identifier: Apache-2.0
//! A browser's sign-in: what the program keeps of one browser whose person signed in, by which it is known as their member at each request that it makes from then on; and the secret that the browser alone holds, by which its sign-in is found.
//!
//! How long one lasts is here, and nothing here compares a time: whether one has ended is the store's to say, by the database's clock, as it is of a token.

use wire::access::OrganisationId;
use wire::board::ActorId;

use super::binding::Admitted;
use crate::drawn::{Digest, Drawn, NotDrawn, value};

value!(
    /// The secret (of a sign-in): the text that only a browser that is signed in holds, by which its sign-in is found. It is answered once, for that browser, and the program keeps its digest alone.
    SignInSecret
);

impl SignInSecret {
    /// Returns its digest, by which alone the program keeps it and finds its sign-in.
    #[must_use]
    pub fn digest(&self) -> Digest {
        Digest::of(self.written())
    }

    /// Returns what the browser holds of its sign-in at `organisation`: the organisation's id, `_` and the secret, so that the organisation whose store keeps the sign-in is known before anything is read.
    #[must_use]
    pub fn beside(&self, organisation: &OrganisationId) -> String {
        self.0.written_beside(organisation)
    }

    /// Reads, from `text`, what a browser holds of its sign-in, as [`beside`](Self::beside) writes it: the organisation that it names, and the secret.
    ///
    /// # Errors
    ///
    /// [`NotDrawn`] where `text` is not an organisation's id, `_` and 43 characters of the URL-safe alphabet.
    pub fn read_beside(text: &str) -> Result<(OrganisationId, Self), NotDrawn> {
        let (organisation, drawn) = Drawn::read_beside_its_organisation(text)?;
        Ok((organisation, Self(drawn)))
    }
}

/// A sign-in (of a browser), as the program keeps it: whose it is, and its secret by the digest alone. When it was made and when it was last used are its store's, by the times that it reads.
///
/// Only [`SignIn::made`] makes one, for an [`Admitted`]: no code outside it can build it, so none is kept for whoever was not judged. Of these two, the first compiles, since it gives back the one that it is given, and the second, which forges another from it by filling in its fields, is refused, since every field is private:
///
/// ```
/// use firstorder_access_domain::sign_in::SignIn;
///
/// fn given(one: SignIn) -> SignIn {
///     one
/// }
/// ```
///
/// ```compile_fail,E0451
/// use firstorder_access_domain::sign_in::SignIn;
///
/// fn given(one: SignIn) -> SignIn {
///     SignIn { ..one }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignIn {
    /// The digest of its secret.
    secret: Digest,
    /// The member whose it is.
    member: ActorId,
}

impl SignIn {
    /// How many seconds a sign-in lasts from the last use that is kept of it: 12 hours. A use is kept once [`SignIn::RENEWED_AFTER`] seconds have passed since the one before, so one may end that much before 12 hours have passed since it was used, and never after.
    pub const LASTS_UNUSED: u32 = 12 * 60 * 60;

    /// How many seconds a sign-in lasts from when it was made, however it is used: 30 days.
    pub const LASTS: u32 = 30 * 24 * 60 * 60;

    /// How many seconds pass after the last use that is kept before a later one is written in its place: a minute, so that a page, which asks for its sign-in at each request, does not write at each.
    pub const RENEWED_AFTER: u32 = 60;

    /// Returns a sign-in for whoever `admitted` says is signed in, to keep, and its secret, for the browser that they signed in from and for nothing else, written from `random`, 32 bytes that its caller drew at random.
    #[must_use]
    pub fn made(random: &[u8; 32], admitted: &Admitted) -> (Self, SignInSecret) {
        let secret = SignInSecret(Drawn::made(random));
        let sign_in = Self {
            secret: secret.digest(),
            member: admitted.member(),
        };
        (sign_in, secret)
    }

    /// Returns the digest of its secret.
    #[must_use]
    pub const fn secret(&self) -> Digest {
        self.secret
    }

    /// Returns the member whose it is.
    #[must_use]
    pub const fn member(&self) -> ActorId {
        self.member
    }
}
