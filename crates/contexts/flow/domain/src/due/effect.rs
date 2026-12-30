// SPDX-License-Identifier: Apache-2.0
//! An effect (an act owed outside) as its row holds it, and what a try makes of it: when a try may begin and when it ends by the row alone, whether what comes back from one still stands, and when the effect is due again, whether its try did what it was to do or failed.

use wire::Time;
use wire::board::CardId;

use super::again_at;

/// How long one try of an effect may take, in seconds, from the time of the unit that begins it: 3 minutes, more than one asking of the forge for a card's few pulls takes. Nothing of a try is kept from its end on, and the next may then begin, so that an effect whose program died falls due by itself.
pub const TRY_SECONDS: u32 = 180;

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

/// What an effect does outside. Each kind says what makes a repeat of it safe, since a try whose answer was lost is made again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    /// It reads the card's pulls from the forge. A repeat is safe, since a read changes nothing there, and only a state that the log does not hold is written.
    ReadPulls,
}

impl EffectKind {
    /// Every kind that this program performs.
    pub const ALL: [Self; 1] = [Self::ReadPulls];

    /// Returns the number that the store keeps of the kind: a number, once given, is never another kind's.
    #[must_use]
    pub const fn number(self) -> i16 {
        match self {
            Self::ReadPulls => 1,
        }
    }

    /// Returns the kind that `number` is kept of, or none where a newer program gave it.
    #[must_use]
    pub fn of(number: i16) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.number() == number)
    }
}

/// An effect that is owed, as its row holds it. A card owes one of each kind at the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptEffect {
    /// Its row's id.
    pub id: EffectId,
    /// The card that owes it.
    pub card: CardId,
    /// What it does.
    pub kind: EffectKind,
    /// How many tries of it have begun, which is the number of the last.
    pub tries: u32,
    /// When it is due, as its last try left it, or as it was owed.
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
    /// The try ended before it came back: nothing of it is kept, and the effect is due.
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

    /// Begins its next try at `at`, and returns the effect with the try's number and its end, [`TRY_SECONDS`] on. A try before it that nothing settled failed, at its end.
    ///
    /// # Errors
    ///
    /// When the next try may begin, where that is after `at`.
    pub fn tried(self, at: Time) -> Result<Self, Time> {
        let next = self.next();
        if next > at {
            return Err(next);
        }
        Ok(Self {
            tries: self.tries.saturating_add(1),
            ends: Some(at.plus_seconds(TRY_SECONDS)),
            failing_since: self.failing_since.or(self.ends),
            ..self
        })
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
}
