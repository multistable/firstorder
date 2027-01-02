// SPDX-License-Identifier: Apache-2.0
//! An effect (an act owed outside) as its row holds it, and what a try makes of it: when a try may begin and when it ends by the row alone, whether what comes back from one still stands, when the effect is due again, whether its try did what it was to do, failed, was never settled or could not begin, which kinds may be tried while the forge rests, and what its card's log is told of one whose tries have failed for an hour.

use wire::access::ConsentId;
use wire::board::CardId;
use wire::flow::{EffectFailed, OwedAct};
use wire::{Open, Time};

use super::again_at;

/// How long one try of an effect may take, in seconds, from the time of the unit that begins it: 3 minutes, more than one asking of the forge for a card's few pulls takes, or for whose an installation is. Nothing of a try is kept from its end on, and one that nothing settled by then failed there, so that an effect whose program died falls due by itself.
pub const TRY_SECONDS: u32 = 180;

/// How long the tries of an effect fail, in seconds, before its card's log is told so: an hour, past what a forge that is away for a while takes.
pub const TOLD_AFTER_SECONDS: u32 = 3_600;

/// The id of an effect's row, which names it alone: one that is owed anew, once its row was removed, has another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectId(u128);

impl EffectId {
    /// Returns the id whose 128 bits are `number`, as the store reads it or a test names it.
    #[must_use]
    pub const fn numbered(number: u128) -> Self {
        Self(number)
    }

    /// Returns the id's 128 bits.
    #[must_use]
    pub const fn number(self) -> u128 {
        self.0
    }
}

/// What an effect does outside. Each kind says what makes a repeat of it safe, since a try whose answer was lost is made again; and what makes an ask that comes late safe, since a program that froze once it kept that a try began, and before it asked, asks when it wakes, though a newer try still runs or was settled by then, or the act is owed no more. So two asks of one effect may be outside at once, and a look outside before the act does not tell either of the other. Nor is what a try answered enough to know what it did: one that its caller cut at its end is answered as late, though the act was done outside, and though the unit that settled it may have been kept just before. The effect's row and the log say what was kept, and the outside alone says what was done.
///
/// Whether the act is owed is one judgement of the kind's, asked by the unit that begins a try, before the outside is, and by the unit that settles the try. That of the reading leaves a card that is closed owing it until the advance that retires the card's run: a kind that writes outside adds to its own what its act asks of the card, as that it is open, since a try may begin before that advance comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    /// It reads the card's pulls from the forge. A repeat is safe, and so is an ask that comes late, since a read changes nothing there, and only a state that the log does not hold is written.
    ReadPulls,
    /// It asks the forge whose an installation is, by the code of the consent that owes it, and binds the installation to the organisation. It is never repeated once the code may have been sent, since a code is good once: a try that nothing settled ends the consent, and no newer one begins. An ask that comes late is safe, since the forge gives nothing for a code twice, and what it gives for it once is kept nowhere.
    BindInstallation,
}

impl EffectKind {
    /// Every kind that this program performs, each once. The store reads the rows of these alone, so an effect of a kind left out is never tried.
    pub const ALL: [Self; 2] = [Self::ReadPulls, Self::BindInstallation];

    /// Returns the number that the store keeps of the kind: a number, once given, is never another kind's.
    #[must_use]
    pub const fn number(self) -> i16 {
        match self {
            Self::ReadPulls => 1,
            Self::BindInstallation => 2,
        }
    }

    /// Returns the kind that `number` is kept of, or none where a newer program gave it.
    #[must_use]
    pub fn of(number: i16) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.number() == number)
    }

    /// Returns each kind of which a try may begin at `at`, given `rest`, when the forge's rest ends, where it rests: every one; and, while it rests, those alone that do not wait for it.
    #[must_use]
    pub fn tried_at(at: Time, rest: Option<Time>) -> Vec<Self> {
        let resting = rest.is_some_and(|ends| at < ends);
        let free = |kind: &Self| !resting || !kind.waits_for_the_forge();
        Self::ALL.into_iter().filter(free).collect()
    }

    /// Returns whether an effect of the kind waits while the forge rests. The reading does: the forge answers it, and limits it, as the program's own asking. The binding does not: the forge answers it as the person's who came back, and their code is worth nothing ten minutes after the forge gave it.
    const fn waits_for_the_forge(self) -> bool {
        match self {
            Self::ReadPulls => true,
            Self::BindInstallation => false,
        }
    }

    /// Returns the word of what the kind does, by which whoever runs the program reads of it: that by which a line (of the log) says it, where a card owes it, and a word of its own where none does.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ReadPulls => "read_pulls",
            Self::BindInstallation => "bind_installation",
        }
    }

    /// Returns what the kind does, as a line (of the log) says it of a card that owes it: no two kinds say one act, so that of two effects of a card that fail from one time neither is taken for the other's line. None of a kind that no card owes, of which no line is written.
    const fn said(self) -> Option<OwedAct> {
        match self {
            Self::ReadPulls => Some(OwedAct::ReadPulls),
            Self::BindInstallation => None,
        }
    }
}

/// What an effect is known by among those that its organisation owes: what it does, and who owes it. Each kind has one case, which holds who owes an effect of it, so that none names an owner that its kind does not have. It stays as tries of the effect come and go; and an effect that is owed anew, once its row was removed, has the key that it had, and another [`EffectId`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKey {
    /// The reading of the pulls of this card, which owes it.
    ReadPulls(CardId),
    /// The binding of the installation that this consent is of, which owes it.
    BindInstallation(ConsentId),
}

impl EffectKey {
    /// Returns what the effect does.
    #[must_use]
    pub const fn kind(self) -> EffectKind {
        match self {
            Self::ReadPulls(_) => EffectKind::ReadPulls,
            Self::BindInstallation(_) => EffectKind::BindInstallation,
        }
    }
}

/// An effect that is owed, as its row holds it: one of each key at the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptEffect {
    /// Its row's id.
    pub id: EffectId,
    /// What it does, and who owes it.
    pub key: EffectKey,
    /// How many tries of it have begun, which is the number of the last.
    pub tries: u32,
    /// When it is due, as its last try left it, or as it was owed: while a try of it runs, when it is due where nothing settles that try.
    pub due: Time,
    /// When the try that began last ends, where nothing settled that try.
    pub ends: Option<Time>,
    /// Since when its tries fail, with none that did what it was to do since.
    pub failing_since: Option<Time>,
}

/// Whether what a try of an effect brings back still stands, by the effect's row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The try is the row's last, and has not ended: what it brings is kept.
    Stands,
    /// The try ended before it came back: nothing of it is kept, and it failed at its end.
    Late,
    /// A newer try began, or the effect is owed no more: nothing of it is kept.
    Overtaken,
}

impl KeptEffect {
    /// Returns when its next try may begin: once it is due, and never before the try that runs ends.
    #[must_use]
    pub fn next(&self) -> Time {
        self.ends.map_or(self.due, |ends| ends.max(self.due))
    }

    /// Begins its next try at `at`, and returns the effect with the try's number and its end, [`TRY_SECONDS`] on. A try that nothing settles failed at its end: so the one before this fails since then where it is such a one, and this one leaves the effect due after its own end by as long as its tries have been failing by then, as [`again_at`] says.
    ///
    /// # Errors
    ///
    /// When the next try may begin, where that is after `at`.
    pub fn tried(self, at: Time) -> Result<Self, Time> {
        let next = self.next();
        if next > at {
            return Err(next);
        }
        let ends = at.plus_seconds(TRY_SECONDS);
        let since = self.failing_since.or(self.ends);
        Ok(Self {
            tries: self.tries.saturating_add(1),
            due: again_at(since.unwrap_or(ends), ends),
            ends: Some(ends),
            failing_since: since,
            ..self
        })
    }

    /// Returns the effect as the failure at `at` to begin its next try leaves it: due again after as long as it has been failing, as [`again_at`] says, with the tries that it had. None where no try may begin by then, since one runs, whose own failure it then is, or since another call has put the effect off meanwhile.
    #[must_use]
    pub fn untried(self, at: Time) -> Option<Self> {
        let since = self.failing_since.or(self.ends).unwrap_or(at);
        let untried = Self {
            due: again_at(since, at),
            failing_since: Some(since),
            ..self
        };
        (self.next() <= at).then_some(untried)
    }

    /// Returns whether what its try brings back at `at` still stands, given `kept`, the row as it is then, none where it was removed.
    #[must_use]
    pub fn standing(&self, kept: Option<&Self>, at: Time) -> Standing {
        let ends = kept
            .filter(|kept| (kept.id, kept.tries) == (self.id, self.tries))
            .and_then(|kept| kept.ends);
        match ends {
            None => Standing::Overtaken,
            Some(ends) if at < ends => Standing::Stands,
            Some(_) => Standing::Late,
        }
    }

    /// Settles its try as one that did what it was to do, and returns the effect, due again at `due`.
    #[must_use]
    pub const fn done(self, due: Time) -> Self {
        Self {
            due,
            ends: None,
            failing_since: None,
            ..self
        }
    }

    /// Settles its try as one that failed at `at`, and returns the effect, due again after as long as it has been failing, as [`again_at`] says, and never before `rests`, when the outside takes a question again.
    #[must_use]
    pub fn failed(self, at: Time, rests: Time) -> Self {
        let since = self.failing_since.unwrap_or(at);
        Self {
            due: again_at(since, at).max(rests),
            ends: None,
            failing_since: Some(since),
            ..self
        }
    }

    /// Returns the effect due at `at`, where that is sooner than it is due and nothing else says when it is tried: none where a try of it runs or its last one failed, so that a card's line brings back nothing early that the outside refuses.
    #[must_use]
    pub fn hurried(self, at: Time) -> Option<Self> {
        let waits = self.ends.is_none() && self.failing_since.is_none() && at < self.due;
        waits.then_some(Self { due: at, ..self })
    }

    /// Returns the line (of the log) that the failure at `at` of a try owes the effect's card, given the effect as that failure leaves it: `effect.failed`, with the time from which its tries fail, once they have failed for [`TOLD_AFTER_SECONDS`]. None before that, none of an effect that does not fail, and none of one that no card owes. It is the same line at every later failure, until a try does what it was to do; so whoever writes it writes it once, by finding it in the card's log.
    #[must_use]
    pub fn told(&self, at: Time) -> Option<EffectFailed> {
        let (since, act) = (self.failing_since?, self.key.kind().said()?);
        let told = since.plus_seconds(TOLD_AFTER_SECONDS) <= at;
        told.then(|| EffectFailed {
            effect: Open::Known(act),
            since,
        })
    }
}
