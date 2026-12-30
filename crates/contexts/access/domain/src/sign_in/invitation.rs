// SPDX-License-Identifier: Apache-2.0
//! An invitation of a member: what lets them sign in for the first time, by a code that whoever invites them is given once, as an answer or in a new file, and passes on by hand.
//!
//! The code stands beside the address that the issuer verified, since an address alone may have been given to someone else by the time that it is used. It is no token: it acts as nobody, and opens nothing without that address.

use wire::Time;

use crate::drawn::{Digest, Drawn, value};

value!(
    /// The code (of an invitation): what the person who was invited shows as they ask to sign in. It is given once, to whoever invites them, as an answer or in a new file, and the program keeps its digest alone.
    InvitationCode
);

impl InvitationCode {
    /// Returns its digest, by which alone the program keeps it.
    #[must_use]
    pub fn digest(&self) -> Digest {
        Digest::of(self.written())
    }
}

/// An invitation (of a member), as the program keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    /// The digest of its code.
    pub code: Digest,
    /// When it ends: from this instant on it is not taken.
    pub ends: Time,
}

impl Invitation {
    /// How many seconds an invitation lasts from when it is made: 7 days.
    pub const LASTS: u32 = 7 * 24 * 60 * 60;

    /// Returns an invitation made at `at`, to keep, and its code, to give once, written from `random`, 32 bytes that its caller drew at random.
    #[must_use]
    pub fn made(random: &[u8; 32], at: Time) -> (Self, InvitationCode) {
        let code = InvitationCode(Drawn::made(random));
        let invitation = Self {
            code: code.digest(),
            ends: at.plus_seconds(Self::LASTS),
        };
        (invitation, code)
    }
}
