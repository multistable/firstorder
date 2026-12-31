// SPDX-License-Identifier: Apache-2.0
//! The calls that the loop makes of its engine, as the stand-in keeps them.

use std::num::NonZeroU16;

use flow_application::{EffectId, LeaseNumber};
use wire::board::CardId;

/// A call that the loop made of the engine, with what it gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Call {
    /// `hold`, for the lease numbered as given, or none.
    Hold(Option<LeaseNumber>),
    /// `renew`, for the lease.
    Renew(LeaseNumber),
    /// `organisations_followed`.
    Places,
    /// `make_unsigned_due`, for the lease.
    Look(LeaseNumber),
    /// `organisations_with_work`.
    Working,
    /// `take`, for the lease.
    Take(LeaseNumber),
    /// `keep_untaken`, for the lease.
    Untaken(LeaseNumber),
    /// `follow`, for the lease, at most the lines given.
    Follow(LeaseNumber, NonZeroU16),
    /// `due`, at most the cards given.
    Due(NonZeroU16),
    /// `advance` of the card, for the lease.
    Advance(LeaseNumber, CardId),
    /// `keep_failure` of the card, for the lease.
    Keep(LeaseNumber, CardId),
    /// `owed`, at most the effects given.
    Owed(NonZeroU16),
    /// `perform` of the effect, which the card owes.
    Perform(EffectId, CardId),
    /// `keep_untried` of the effect.
    Untried(EffectId),
    /// `give_back`, for the lease.
    GiveBack(LeaseNumber),
}

impl Call {
    /// Returns whether the call is a `hold`.
    pub(crate) const fn is_hold(self) -> bool {
        match self {
            Self::Hold(_) => true,
            Self::Renew(_)
            | Self::Places
            | Self::Look(_)
            | Self::Working
            | Self::Take(_)
            | Self::Untaken(_)
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Advance(_, _)
            | Self::Keep(_, _)
            | Self::Owed(_)
            | Self::Perform(_, _)
            | Self::Untried(_)
            | Self::GiveBack(_) => false,
        }
    }

    /// Returns whether the call is a `make_unsigned_due`.
    pub(crate) const fn is_look(self) -> bool {
        match self {
            Self::Look(_) => true,
            Self::Hold(_)
            | Self::Renew(_)
            | Self::Places
            | Self::Working
            | Self::Take(_)
            | Self::Untaken(_)
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Advance(_, _)
            | Self::Keep(_, _)
            | Self::Owed(_)
            | Self::Perform(_, _)
            | Self::Untried(_)
            | Self::GiveBack(_) => false,
        }
    }

    /// Returns whether a beat makes the call before its portions: it holds or renews the lease, reads where to look, looks, or reads which organisations have work.
    pub(crate) const fn is_before_portions(self) -> bool {
        match self {
            Self::Hold(_) | Self::Renew(_) | Self::Places | Self::Look(_) | Self::Working => true,
            Self::Take(_)
            | Self::Untaken(_)
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Advance(_, _)
            | Self::Keep(_, _)
            | Self::Owed(_)
            | Self::Perform(_, _)
            | Self::Untried(_)
            | Self::GiveBack(_) => false,
        }
    }

    /// Returns whether the call is a `follow`.
    pub(crate) const fn is_follow(self) -> bool {
        match self {
            Self::Follow(_, _) => true,
            Self::Hold(_)
            | Self::Renew(_)
            | Self::Places
            | Self::Look(_)
            | Self::Working
            | Self::Take(_)
            | Self::Untaken(_)
            | Self::Due(_)
            | Self::Advance(_, _)
            | Self::Keep(_, _)
            | Self::Owed(_)
            | Self::Perform(_, _)
            | Self::Untried(_)
            | Self::GiveBack(_) => false,
        }
    }

    /// Returns whether the call is an `advance`.
    pub(crate) const fn is_advance(self) -> bool {
        match self {
            Self::Advance(_, _) => true,
            Self::Hold(_)
            | Self::Renew(_)
            | Self::Places
            | Self::Look(_)
            | Self::Working
            | Self::Take(_)
            | Self::Untaken(_)
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Keep(_, _)
            | Self::Owed(_)
            | Self::Perform(_, _)
            | Self::Untried(_)
            | Self::GiveBack(_) => false,
        }
    }

    /// Returns whether the call is a `give_back`.
    pub(crate) const fn is_give_back(self) -> bool {
        match self {
            Self::GiveBack(_) => true,
            Self::Hold(_)
            | Self::Renew(_)
            | Self::Places
            | Self::Look(_)
            | Self::Working
            | Self::Take(_)
            | Self::Untaken(_)
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Advance(_, _)
            | Self::Keep(_, _)
            | Self::Owed(_)
            | Self::Perform(_, _)
            | Self::Untried(_) => false,
        }
    }

    /// Returns whether the call is a `keep_failure`.
    pub(crate) const fn is_keep(self) -> bool {
        match self {
            Self::Keep(_, _) => true,
            Self::Hold(_)
            | Self::Renew(_)
            | Self::Places
            | Self::Look(_)
            | Self::Working
            | Self::Take(_)
            | Self::Untaken(_)
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Advance(_, _)
            | Self::Owed(_)
            | Self::Perform(_, _)
            | Self::Untried(_)
            | Self::GiveBack(_) => false,
        }
    }

    /// Returns the card whose effect the call performs, or none where it is no `perform`.
    pub(crate) const fn performed(self) -> Option<CardId> {
        match self {
            Self::Perform(_, card) => Some(card),
            Self::Hold(_)
            | Self::Renew(_)
            | Self::Places
            | Self::Look(_)
            | Self::Working
            | Self::Take(_)
            | Self::Untaken(_)
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Advance(_, _)
            | Self::Keep(_, _)
            | Self::Owed(_)
            | Self::Untried(_)
            | Self::GiveBack(_) => None,
        }
    }
}
