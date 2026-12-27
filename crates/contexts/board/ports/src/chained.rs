// SPDX-License-Identifier: Apache-2.0
//! A run of an organisation's log as the store keeps it, with the digests and the salt of each line, for the check of its chain.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use board_domain::chain::{
    Broken, ChainedLine, How, KeptLine, LineDigest, Salt, Tip, Whole, verify,
};
use wire::access::OrganisationId;
use wire::board::{ActorId, PolicyNumber, Seq, Spot};

/// A run of an organisation's lines, in the order of their numbers, as [`Store::chained`](crate::Store::chained) reads them. Each is there as its row keeps it, whether this program knows its kind or not, up to the first row that is no line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chained {
    /// The organisation whose log it is a run of.
    pub organisation: OrganisationId,
    /// Its lines, up to the first row that does not read as one.
    pub lines: Vec<LineAsKept>,
    /// The number of the first row that does not read as a line, where there is one: a value of it is past the bounds of its type. No row after it is read.
    pub unreadable: Option<Seq>,
}

/// A line of the log as its row keeps it: what its digest covers, and the two digests that it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineAsKept {
    /// Its number in the log.
    pub seq: Seq,
    /// Its card and the card's revision after it. Absent from a line that names no card.
    pub spot: Option<Spot>,
    /// When it was written, in microseconds since 1970 began, in UTC.
    pub at_micros: i64,
    /// Who did what it says.
    pub actor: ActorId,
    /// The door that the act came through, by its name.
    pub via: String,
    /// Its event's kind.
    pub kind: String,
    /// The shape of its kind that it was written in.
    pub v: NonZeroU16,
    /// The text of its payload's JSON.
    pub payload: String,
    /// The number of the policy that judged it.
    pub policy: PolicyNumber,
    /// The number of the line that led to it, where one did.
    pub cause: Option<Seq>,
    /// Its salt.
    pub salt: Salt,
    /// The digest that it carries of the line before it. Absent from an organisation's first line.
    pub prev: Option<LineDigest>,
    /// The digest that it carries of itself.
    pub digest: LineDigest,
}

impl LineAsKept {
    /// Returns the line as the domain's check takes it, a line of `organisation`'s log.
    #[must_use]
    pub fn chained<'a>(&'a self, organisation: &'a OrganisationId) -> ChainedLine<'a> {
        ChainedLine {
            line: KeptLine {
                organisation,
                seq: self.seq,
                spot: self.spot,
                at_micros: self.at_micros,
                actor: self.actor,
                via: &self.via,
                kind: &self.kind,
                v: self.v,
                payload: &self.payload,
                policy: self.policy,
                cause: self.cause,
                salt: self.salt,
            },
            prev: self.prev.clone(),
            digest: self.digest.clone(),
        }
    }
}

impl Chained {
    /// Judges the run from the tip `after` of the lines before it, none being given for a run that starts the log, as the domain's `verify` does, the lines whose numbers are in `redacted` held by their place alone. A row that does not read as a line breaks the run at its number, once every line before it holds.
    ///
    /// # Errors
    ///
    /// [`Broken`], with the first line that does not hold and how.
    pub fn verify(&self, after: Option<Tip>, redacted: &BTreeSet<Seq>) -> Result<Whole, Broken> {
        let lines: Vec<_> = self
            .lines
            .iter()
            .map(|line| line.chained(&self.organisation))
            .collect();
        let whole = verify(after, &lines, redacted)?;
        match self.unreadable {
            Some(seq) => Err(Broken {
                seq,
                how: How::Unreadable,
            }),
            None => Ok(whole),
        }
    }
}
