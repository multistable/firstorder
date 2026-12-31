// SPDX-License-Identifier: Apache-2.0
//! The chain of an organisation's log: each line carries its digest, which covers what the line says and the digest of the line before it, so that a line changed after it was written is found.
//!
//! What a digest covers is what the store keeps of a line, and not what this program understands of it, so that a line of a kind that a newer program wrote is judged as any other. The list is closed: whatever else a store keeps beside a line is outside its digest. Each line and its salt come as values, and nothing here reads or draws one.

pub(crate) mod canonical;

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use sha2::{Digest as _, Sha256};
use wire::access::OrganisationId;
use wire::board::{ActorId, PolicyNumber, Seq, Spot};

use canonical::{Canonical, Name};

/// The digest (of a line): the SHA-256 of its canonical text, as 64 lower-case hexadecimal digits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LineDigest(String);

impl LineDigest {
    /// Reads a digest from `text`, as one is written; none where `text` is not 64 lower-case hexadecimal digits.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let hexadecimal = text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        (text.len() == 64 && hexadecimal).then(|| Self(text.to_owned()))
    }

    /// Returns the digest as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The salt (of a line): 16 bytes that its caller drew at random for the one line. Its digest covers them, so that whoever holds the digest and every other value of the line cannot confirm a guess of its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Salt(pub [u8; 16]);

/// What a digest covers of a line, as the store keeps it, beside the digest of the line before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptLine<'a> {
    /// The organisation whose log it is a line of.
    pub organisation: &'a OrganisationId,
    /// Its number in the log.
    pub seq: Seq,
    /// Its card and the card's revision after it. Absent from a line that names no card.
    pub spot: Option<Spot>,
    /// When it was written, in microseconds since 1970 began, in UTC.
    pub at_micros: i64,
    /// Who did what it says.
    pub actor: ActorId,
    /// The door that the act came through, by its name.
    pub via: &'a str,
    /// Its event's kind.
    pub kind: &'a str,
    /// The shape of its kind that it was written in.
    pub v: NonZeroU16,
    /// The text of its payload's JSON.
    pub payload: &'a str,
    /// The number of the policy that judged it.
    pub policy: PolicyNumber,
    /// The number of the line that led to it, where one did.
    pub cause: Option<Seq>,
    /// Its salt.
    pub salt: Salt,
}

/// A line as a chain holds it: what its digest covers, and the two digests that it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainedLine<'a> {
    /// What it says.
    pub line: KeptLine<'a>,
    /// The digest that it carries of the line before it. Absent from an organisation's first line.
    pub prev: Option<LineDigest>,
    /// The digest that it carries of itself.
    pub digest: LineDigest,
}

/// The tip (of a chain): the number and the digest of its last line. A run of lines is judged from the tip of the lines before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tip {
    /// The last line's number.
    pub seq: Seq,
    /// The last line's digest.
    pub digest: LineDigest,
}

/// What is said of a run of lines that holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Whole {
    /// The tip that the run reaches, from which the lines after it are judged. A run cannot show that a line was taken from its end: whoever asks holds the log's head to this tip, as [`verify_head`] does, or compares the tip with one that is kept elsewhere. Absent where the log has no line yet.
    pub tip: Option<Tip>,
    /// How many of the run's lines were redacted, whose digests were therefore not worked out again.
    pub redacted: usize,
}

/// The first line of a run that does not hold, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Broken {
    /// The line's number, as it carries it.
    pub seq: Seq,
    /// How it does not hold.
    pub how: How,
}

/// How a line of a run does not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Its number is not the one after the line before it: a line is missing before it, or it is written twice, or out of its order.
    Number,
    /// The digest that it carries of the line before it is not that line's.
    Prev,
    /// The digest that it carries of itself is not that of what it says, or what it says has no digest.
    Digest,
    /// Its row does not read as a line: a value of it is past the bounds of its type. [`verify`] takes lines alone and never says it: whoever reads a log's rows for it does.
    Unreadable,
    /// Every line that the log holds fits the one before it, and the log's head is not the number of the last. [`verify`] is given no head and never says it: [`verify_head`] does.
    Head,
}

/// That a line has no canonical text, and so no digest, for one of the reasons that law 50 of the board's page lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoCanonicalText;

/// Returns the canonical text of `line` after the line whose digest is `prev`: one JSON object in the form of RFC 8785 with the members `actor`, `at_micros`, `card`, `cause`, `kind`, `organisation`, `payload`, `policy`, `prev`, `revision`, `salt`, `seq`, `v` and `via`, each of them always there, and null where the line holds nothing. The payload is there as its value, so that a store that writes its JSON another way changes no digest.
///
/// # Errors
///
/// [`NoCanonicalText`] where the line has none. Nothing is rounded.
pub fn canonical_text(
    line: &KeptLine<'_>,
    prev: Option<&LineDigest>,
) -> Result<String, NoCanonicalText> {
    let KeptLine {
        organisation,
        seq,
        spot,
        at_micros,
        actor,
        via,
        kind,
        v,
        payload,
        policy,
        cause,
        salt: Salt(salt),
    } = *line;
    let payload = serde_json::from_str(payload).map_err(|_| NoCanonicalText)?;
    let card = spot.map(|spot| spot.card.to_string());
    let revision = spot.map(|spot| spot.revision.get());
    let members = [
        ("actor", Canonical::Text(actor.to_string())),
        ("at_micros", whole(at_micros)?),
        ("card", or_null(card.map(Canonical::Text))),
        ("cause", or_null(cause.map(whole).transpose()?)),
        ("kind", Canonical::Text(kind.to_owned())),
        ("organisation", Canonical::Text(organisation.to_string())),
        ("payload", payload),
        ("policy", whole(policy.get().get())?),
        (
            "prev",
            or_null(prev.map(|LineDigest(prev)| Canonical::Text(prev.clone()))),
        ),
        ("revision", or_null(revision.map(whole).transpose()?)),
        ("salt", Canonical::Text(hex::encode(salt))),
        ("seq", whole(seq)?),
        ("v", whole(v.get())?),
        ("via", Canonical::Text(via.to_owned())),
    ];
    let members = members.map(|(name, value)| (Name(name.to_owned()), value));
    Ok(Canonical::Object(members.into()).to_string())
}

/// Returns `number` as a value of the canonical text.
fn whole(number: impl TryInto<i64>) -> Result<Canonical, NoCanonicalText> {
    let number = number.try_into().map_err(|_| NoCanonicalText)?;
    Canonical::whole(number).ok_or(NoCanonicalText)
}

/// Returns `value`, or null in its place where there is none.
fn or_null(value: Option<Canonical>) -> Canonical {
    value.unwrap_or(Canonical::Null)
}

/// Returns the digest of `line` after the line whose digest is `prev`, none being given for an organisation's first line: the SHA-256 of its [`canonical_text`] in UTF-8, with no newline after it.
///
/// # Errors
///
/// [`NoCanonicalText`] where the line has no canonical text, and so no digest.
pub fn digest(
    line: &KeptLine<'_>,
    prev: Option<&LineDigest>,
) -> Result<LineDigest, NoCanonicalText> {
    canonical_text(line, prev).map(|text| LineDigest(hex::encode(Sha256::digest(text))))
}

/// Judges `run`, lines of one organisation's log in the order in which they are kept, that follow the line whose tip is `after`, none being given for a run that starts the log. Each line is asked, in this order: whether its number is the one after the line before it, whether it carries that line's digest, and whether its own digest is that of what it says. The last is not asked of a line whose number is in `redacted`: its words were blanked after they were written, and its digest was left as it was. A log is judged a part at a time by handing each part's tip to the next.
///
/// # Errors
///
/// [`Broken`], with the first line that does not hold and how.
pub fn verify(
    after: Option<Tip>,
    run: &[ChainedLine<'_>],
    redacted: &BTreeSet<Seq>,
) -> Result<Whole, Broken> {
    let mut whole = Whole {
        tip: after,
        redacted: 0,
    };
    for ChainedLine {
        line,
        prev,
        digest: carried,
    } in run
    {
        let broken = |how| Broken { seq: line.seq, how };
        let before = whole.tip.as_ref();
        if line.seq.get().get() != before.map_or(0, |tip| tip.seq.get().get()) + 1 {
            return Err(broken(How::Number));
        }
        if prev.as_ref() != before.map(|tip| &tip.digest) {
            return Err(broken(How::Prev));
        }
        if redacted.contains(&line.seq) {
            whole.redacted += 1;
        } else if digest(line, prev.as_ref()).as_ref() != Ok(carried) {
            return Err(broken(How::Digest));
        }
        whole.tip = Some(Tip {
            seq: line.seq,
            digest: carried.clone(),
        });
    }
    Ok(whole)
}

/// Holds `head`, the number that an organisation's log keeps as its last line's, none where it keeps none, to `tip`, the tip that all of its lines reach, both as they were at one moment. A line taken from the log's end, or a head that was moved, is found so, unless both were changed alike.
///
/// Returns none where the head is the tip's number; and where it is not, the first number that only one of the two reaches, broken by [`How::Head`].
#[must_use]
pub fn verify_head(tip: Option<&Tip>, head: Option<Seq>) -> Option<Broken> {
    let number = |last: Option<Seq>| last.map_or(0, |seq| seq.get().get());
    let (reached, kept) = (number(tip.map(|tip| tip.seq)), number(head));
    if reached == kept {
        return None;
    }
    // The lesser of the two is below the other, so the number after it is a line's.
    let seq = Seq::new(reached.min(kept).saturating_add(1))?;
    Some(Broken {
        seq,
        how: How::Head,
    })
}
