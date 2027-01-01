// SPDX-License-Identifier: Apache-2.0
//! The inbox's port: what arrives from outside for an organisation, each told thing kept once in a unit of the store, read in the order of the arrivals' numbers, and taken once.

use std::fmt::{self, Display, Formatter};
use std::future::Future;
use std::num::NonZeroU64;

use serde_json::json;
use wire::Open;
use wire::access::ConsentArrival;
use wire::board::GREATEST_EXACT;
use wire::flow::{Arrived, AttemptArrival, AttemptRef};
use wire::landing::DeliveryArrival;

use crate::{Failure, Store};

/// The board's store as it keeps its organisation's inbox, in the same units as its log.
///
/// A unit keeps arrivals after its time, where it reads one, and before the log's head: the organisation's newest number is locked from the first arrival that the unit keeps until the unit ends, so that whoever reads an arrival can read every one before it. A unit takes an arrival after any that it keeps, and before the head.
pub trait Inbox: Store {
    /// Keeps each of `arrivals`, in their order, at the next numbers of the organisation, but one whose key the inbox holds already, taken or not: the arrival that was kept first stands as it was kept, and the repeat draws no number. It does not say which were new. With no arrival, it locks nothing.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after an arrival is taken, after the head or after the receipt; [`Failure::Corrupt`] for a number past its bound; [`Failure::Busy`] where another unit held the organisation's newest number, or was taking an arrival of one of the keys, past the time that the store gives a wait; [`Failure::Lost`] as anywhere.
    fn keep_arrivals(
        &self,
        unit: Self::Unit,
        arrivals: &[Arrival],
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns the first arrival past `past`, from the first where it is absent, that no unit has taken, in the order of the numbers. None where the inbox holds none. It locks nothing.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where what the inbox holds does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn next_arrival(
        &self,
        unit: Self::Unit,
        past: Option<ArrivalNumber>,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptArrival>), Failure>> + Send;

    /// Marks the arrival numbered `number` taken at the unit's time, and empties its body: the inbox keeps its number, its kind, its key, its trace and that time, so that the same thing told again is still known. A unit that is dropped leaves it whole.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before the time was read, after an arrival of a greater number is taken, after the head or after the receipt, for a number that the inbox does not hold, and for an arrival taken already; [`Failure::Busy`] where another unit was taking it past the time that the store gives a wait; [`Failure::Lost`] as anywhere.
    fn take_arrival(
        &self,
        unit: Self::Unit,
        number: ArrivalNumber,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;
}

/// The number of an arrival in its organisation's inbox, from 1 to [`GREATEST_EXACT`]. An arrival with a greater number was kept later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArrivalNumber(NonZeroU64);

impl ArrivalNumber {
    /// Returns the number `n`, which is none where `n` is 0 or past [`GREATEST_EXACT`].
    #[must_use]
    pub const fn new(n: u64) -> Option<Self> {
        if n > GREATEST_EXACT {
            return None;
        }
        match NonZeroU64::new(n) {
            Some(n) => Some(Self(n)),
            None => None,
        }
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }
}

/// An arrival's number as a store's column holds it, a signed number of 64 bits: a number up to [`GREATEST_EXACT`] is the same number there.
impl From<ArrivalNumber> for i64 {
    fn from(number: ArrivalNumber) -> Self {
        number.0.get().cast_signed()
    }
}

/// What an arrival tells, from a set that may grow: a reader keeps a kind that a newer program wrote as [`Open::Unknown`]. The words of what is told of an attempt are flow's, in the sense of flow's page, `docs/spec/flow.md`: a pool, its claim of an attempt, an attempt that was heard to run, one that has ended, one that is gone, and a return; those of a delivery (of the forge) are landing's, in the sense of `docs/spec/landing.md`; and a consent is access's, in the sense of `docs/spec/access.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ArrivalKind {
    /// A pool claimed an attempt.
    Claimed,
    /// An attempt was heard to run.
    Started,
    /// An attempt has ended, as what ran it says.
    Ended,
    /// An attempt is gone from the pool that claimed it.
    Gone,
    /// A pool gave an attempt back.
    Return,
    /// The forge sent a delivery. An engine of a release before this kind takes no such arrival, and none that arrived after it, as it leaves each kind that it does not know. So whoever deploys a cell gives its front the secret of the forge's app, without which it keeps none, only once every engine of the cell knows the kind.
    Delivery,
    /// A member brought a consent back. An engine of a release before this kind takes no such arrival either, nor any after it: no front keeps one before an endpoint takes a consent.
    Consent,
}

impl ArrivalKind {
    /// Every kind that this program knows.
    pub const ALL: [Self; 7] = [
        Self::Claimed,
        Self::Started,
        Self::Ended,
        Self::Gone,
        Self::Return,
        Self::Delivery,
        Self::Consent,
    ];

    /// Returns the kind of an arrival that tells `arrived`.
    #[must_use]
    pub const fn of(arrived: &Arrived) -> Self {
        match arrived {
            Arrived::Attempt(AttemptArrival::Claimed(_)) => Self::Claimed,
            Arrived::Attempt(AttemptArrival::Started(_)) => Self::Started,
            Arrived::Attempt(AttemptArrival::Ended(_)) => Self::Ended,
            Arrived::Attempt(AttemptArrival::Gone(_)) => Self::Gone,
            Arrived::Attempt(AttemptArrival::Return(_)) => Self::Return,
            Arrived::Delivery(_) => Self::Delivery,
            Arrived::Consent(_) => Self::Consent,
        }
    }

    /// Returns the kind's text.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claimed => "claimed",
            Self::Started => "started",
            Self::Ended => "ended",
            Self::Gone => "gone",
            Self::Return => "return",
            Self::Delivery => "delivery",
            Self::Consent => "consent",
        }
    }

    /// Reads the kind that `text` writes, and keeps the text where this program does not know it.
    #[must_use]
    pub fn read(text: &str) -> Open<Self> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .map_or_else(|| Open::Unknown(text.into()), Open::Known)
    }

    /// Reads what an arrival of this kind tells from its `body`, through the published language's shape of the kind.
    ///
    /// # Errors
    ///
    /// The reader's, where the body is not of the kind's shape.
    pub fn arrived(self, body: &str) -> serde_json::Result<Arrived> {
        Ok(match self {
            Self::Claimed => Arrived::Attempt(AttemptArrival::Claimed(serde_json::from_str(body)?)),
            Self::Started => Arrived::Attempt(AttemptArrival::Started(serde_json::from_str(body)?)),
            Self::Ended => Arrived::Attempt(AttemptArrival::Ended(serde_json::from_str(body)?)),
            Self::Gone => Arrived::Attempt(AttemptArrival::Gone(serde_json::from_str(body)?)),
            Self::Return => Arrived::Attempt(AttemptArrival::Return(serde_json::from_str(body)?)),
            Self::Delivery => Arrived::Delivery(serde_json::from_str(body)?),
            Self::Consent => Arrived::Consent(serde_json::from_str(body)?),
        })
    }
}

impl Display for ArrivalKind {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// The trace that an arrival is part of: the one line `traceparent` of the W3C's Trace Context, a version, a trace's id, a parent's id and flags, in lower-case hexadecimal, joined by hyphens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceContext(String);

impl TraceContext {
    /// How many digits each of the line's four parts has.
    const PARTS: [usize; 4] = [2, 32, 16, 2];

    /// Reads `line`, which is none where it is not in that form.
    #[must_use]
    pub fn read(line: &str) -> Option<Self> {
        let hexadecimal = |part: &str| {
            part.bytes()
                .all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
        };
        let parts: Vec<&str> = line.split('-').collect();
        let formed = parts.iter().map(|part| part.len()).eq(Self::PARTS)
            && parts.iter().all(|part| hexadecimal(part));
        formed.then(|| Self(line.to_owned()))
    }

    /// Returns the line.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One thing told from outside, to keep in an organisation's inbox: its kind, its key, its body as it came and the trace that it is part of. The key names it among its organisation's arrivals, so that the same thing told again is the same arrival.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrival {
    /// What it tells.
    kind: ArrivalKind,
    /// Its key.
    key: String,
    /// Its body, as it came.
    body: String,
    /// The trace that it is part of, where its teller gave one.
    trace: Option<TraceContext>,
}

impl Arrival {
    /// The most characters that a key holds.
    const LONGEST_KEY: usize = 255;

    /// Returns what `told` tells of its attempt, by a pool's runner or by what runs it, whose key is its kind and the attempt: so one thing of one attempt is told once, whatever body comes with it the second time.
    #[must_use]
    pub fn of_attempt(told: AttemptArrival, trace: Option<TraceContext>) -> Self {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = told.attempt_ref();
        let arrived = Arrived::Attempt(told);
        let kind = ArrivalKind::of(&arrived);
        Self {
            kind,
            key: format!("{kind} {}", json!([card, turn, attempt])),
            body: arrived.body(),
            trace,
        }
    }

    /// Returns the delivery (of the forge) that the forge names `id`, whose key is its kind and `id`: so one that the forge sends again is told once, whatever comes with it the second time. None where `id` is the empty text, or so long that the key would be past 255 characters.
    #[must_use]
    pub fn of_delivery(
        id: &str,
        delivery: DeliveryArrival,
        trace: Option<TraceContext>,
    ) -> Option<Self> {
        let arrived = Arrived::Delivery(delivery);
        let kind = ArrivalKind::of(&arrived);
        let key = format!("{kind} {id}");
        if id.is_empty() || key.chars().count() > Self::LONGEST_KEY {
            return None;
        }
        Some(Self {
            kind,
            key,
            body: arrived.body(),
            trace,
        })
    }

    /// Returns what tells of the consent that `told` names, whose key is its kind and the consent's id: so one consent is told of once.
    #[must_use]
    pub fn of_consent(told: ConsentArrival, trace: Option<TraceContext>) -> Self {
        let arrived = Arrived::Consent(told);
        let kind = ArrivalKind::of(&arrived);
        Self {
            kind,
            key: format!("{kind} {}", told.consent),
            body: arrived.body(),
            trace,
        }
    }

    /// Returns what it tells.
    #[must_use]
    pub const fn kind(&self) -> ArrivalKind {
        self.kind
    }

    /// Returns its key, from 1 to 255 characters.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Returns its body.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Returns the trace that it is part of, where its teller gave one.
    #[must_use]
    pub const fn trace(&self) -> Option<&TraceContext> {
        self.trace.as_ref()
    }
}

/// An arrival that the inbox holds and no unit has taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptArrival {
    /// Its number.
    pub number: ArrivalNumber,
    /// What it tells: a kind that this program knows, or one that a newer program wrote.
    pub kind: Open<ArrivalKind>,
    /// Its body, as it came.
    pub body: String,
    /// The trace that it is part of, where its teller gave one.
    pub trace: Option<TraceContext>,
}
