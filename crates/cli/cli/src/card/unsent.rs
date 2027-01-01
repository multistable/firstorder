// SPDX-License-Identifier: Apache-2.0
//! Why a line's call was not sent: what the line says wrong, or what its leaf reads of the card first and does not find; and what the line is answered then.

use client::Stop;
use wire::Envelope;

use crate::Refused;
use crate::answers::{Program, misread};
use crate::card::called;
use crate::commands::Command;
use crate::words::{Given, Unread};

/// Why a line's call was not sent.
pub(crate) enum Unsent {
    /// The line's form does not take a value, as an id that is none, which the program said before the leaf ran.
    Unread(Unread),
    /// The leaf does not take a value, as an empty name, by a refusal that says what to do about it.
    Refused(Box<Refused>),
    /// What the leaf reads of a card to make its command is refused, or does not hold what the line names: the card, as the line names it, and the refusal.
    Stopped(String, Box<Stop>),
}

impl Unsent {
    /// Returns what the line of `entry` is answered, of which the form read `given`. It prints the line's arguments as [`Command::args`] gives them, and no key or id that the run would have made; and it offers `describe` alone where nothing was called, and else what [`called`] says.
    pub(crate) fn envelope<R>(
        self,
        program: &Program<'_>,
        entry: &Command,
        given: &Given<'_>,
    ) -> Envelope<R> {
        match self {
            Self::Unread(unread) => misread(entry, &unread),
            Self::Refused(refused) => refused.envelope(entry, entry.args(given), None),
            Self::Stopped(card, stop) => {
                let (args, again) = (entry.args(given), entry.again(given));
                called(program, entry, &card, Err(stop), args, Vec::new(), again)
            }
        }
    }
}

impl From<Unread> for Unsent {
    fn from(unread: Unread) -> Self {
        Self::Unread(unread)
    }
}

impl From<Box<Refused>> for Unsent {
    fn from(refused: Box<Refused>) -> Self {
        Self::Refused(refused)
    }
}
