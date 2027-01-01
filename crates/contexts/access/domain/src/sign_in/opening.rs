// SPDX-License-Identifier: Apache-2.0
//! An opening of `up`'s pages: what lets whoever ran `up` sign in from a browser on their own machine, with no issuer, by a code that `up` says once, as it begins to serve.
//!
//! The code says who signs in by itself, since whoever reads what `up` prints is taken for the person who ran it. So it is good once, and for a minute.

use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;

use super::binding::Admitted;
use super::request::Use;
use crate::drawn::{Digest, Drawn, value};

value!(
    /// The code (of an opening): what `up` says once, in the address that it has its person open, and what their browser shows to be signed in. The program keeps its digest alone.
    OpeningCode
);

impl OpeningCode {
    /// Returns its digest, by which alone the program keeps it.
    #[must_use]
    pub fn digest(&self) -> Digest {
        Digest::of(self.written())
    }
}

/// An opening (of `up`'s pages), as the `up` that made it keeps it: whom it signs in, by what, and until when. Whether it was taken is kept beside it, by whoever hands it out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// The organisation that it signs its member in to.
    organisation: OrganisationId,
    /// The member whom it signs in: the person who ran `up`.
    member: ActorId,
    /// The digest of its code.
    code: Digest,
    /// When it ends: from this instant on it is not taken.
    ends: Time,
}

/// Why nobody is signed in by an opening, in the order in which it is judged. No case holds a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotOpened {
    /// The code is not this opening's, or was shown for another organisation than its own.
    Code,
    /// The opening was taken before.
    Used,
    /// The opening has ended.
    Ended,
}

impl Opening {
    /// How many seconds an opening lasts from when it is made: a minute.
    pub const LASTS: u32 = 60;

    /// Returns an opening made at `at`, to keep, which signs `member` in to `organisation`, and its code, to say once, written from `random`, 32 bytes that its caller drew at random.
    #[must_use]
    pub fn made(
        random: &[u8; 32],
        organisation: OrganisationId,
        member: ActorId,
        at: Time,
    ) -> (Self, OpeningCode) {
        let code = OpeningCode(Drawn::made(random));
        let opening = Self {
            organisation,
            member,
            code: code.digest(),
            ends: at.plus_seconds(Self::LASTS),
        };
        (opening, code)
    }

    /// Returns the organisation that it signs its member in to.
    #[must_use]
    pub const fn organisation(&self) -> &OrganisationId {
        &self.organisation
    }

    /// Returns when it ends.
    #[must_use]
    pub const fn ends(&self) -> Time {
        self.ends
    }

    /// Returns its member as signed in, where `code` is its own, at `at`, and `used` says that nobody took it before.
    ///
    /// That it was used is said before that it has ended, so that a person whose address somebody else took learns it however late they come; and only whoever shows the code is told either.
    ///
    /// # Errors
    ///
    /// The first case of [`NotOpened`] that holds.
    pub fn taken(&self, used: Use, code: &OpeningCode, at: Time) -> Result<Admitted, NotOpened> {
        if code.digest() != self.code {
            return Err(NotOpened::Code);
        }
        match used {
            Use::Used => return Err(NotOpened::Used),
            Use::Unused => {}
        }
        if at >= self.ends {
            return Err(NotOpened::Ended);
        }
        Ok(Admitted::by_opening(self.member))
    }
}
