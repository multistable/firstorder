// SPDX-License-Identifier: Apache-2.0
//! What is told of a card and stands neither in its run nor in its situation: what the store (of the flow) alone knows of it, and what of its board's reading no step reads.

use wire::board::{Addressee, AskId, CardType, TagId};
use wire::flow::{Doing, Since};
use wire::{Open, Time};

use crate::attempt::KeptAttempt;
use crate::pool::{Slots, silent};

/// What no line (of the log) says of a card and the store (of the flow) alone knows: its attempts, what the turn host of the last one reported, the pool that an offer (of an attempt) of its goes to, whether its organisation is paused, since when the program fails at it, and until when an engine has the lease (of the engine).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unlogged {
    /// The attempts that the store keeps of the card.
    pub kept: Vec<KeptAttempt>,
    /// When the last of them was offered. None where it keeps none.
    pub offered: Option<Time>,
    /// When the claim of that same one lapsed. None where it did not, or where none is kept.
    pub lapsed: Option<Time>,
    /// What the turn host of that same one reported. None where nothing that counts as heard was, or where none is kept.
    pub reported: Option<Reported>,
    /// The pool that the attempt offered last went to, else the one that an offer (of an attempt) would go to now. None where the organisation has none.
    pub pool: Option<PoolHeard>,
    /// Since when a pause of the organisation stands, and by which line (of the log). None where none does.
    pub paused_since: Option<Since>,
    /// Since when the program's step of the card fails. None where the last one did not.
    pub failing_since: Option<Time>,
    /// When the lease (of the engine) runs out, or ran out. None where no engine ever claimed it.
    pub leased_until: Option<Time>,
}

/// What the turn host of an attempt reported, as far as its reports count as heard: as law 133 of the flow's page says, one that comes once the attempt's claim lapsed does not, and none of an attempt that was stopped before the first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reported {
    /// When the last of its reports came.
    pub at: Time,
    /// What the turn does. None where no report has said it.
    pub doing: Option<KeptDoing>,
}

/// What a turn does, as its reports say it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptDoing {
    /// What the last report that says it says.
    pub says: Doing,
    /// Since when they say it in the same words.
    pub since: Time,
}

/// What a card's offer (of an attempt) waits for of a pool: a slot of its kind, and a runner (of a pool) that calls for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PoolHeard {
    /// Its slots, whether or not a turn takes them.
    pub slots: Slots,
    /// When its active runner (of a pool) was last heard of. None where it has none.
    pub heard: Option<Time>,
}

impl PoolHeard {
    /// Returns whether nothing claims from the pool at `now`: it has no active runner (of a pool), or its active one is silent.
    pub(crate) fn offline(&self, now: Time) -> bool {
        self.heard.is_none_or(|heard| silent(heard, now))
    }
}

/// What the board reads of a card that no step of it reads, and that is told of it: its asks, the tags that bar its yes or would, the tags that would hold its turns, and what gates it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Detail {
    /// Its asks that are not settled and that an agent waits for, each with whom it is for.
    pub asks: Vec<(AskId, Open<Addressee>)>,
    /// Its asks that are settled and that an agent waited for.
    pub settled: Vec<AskId>,
    /// Those of its settled asks that asked for a yes. A yes settles such an ask with no line (of the log) of the ask's own.
    pub asked_for_a_yes: Vec<AskId>,
    /// The first of its tags in effect that says that nobody accepts it.
    pub barred_by: Option<TagId>,
    /// The tags of the policy that say that nobody accepts a card that carries one, whether or not it does.
    pub bars: Vec<TagId>,
    /// The tags of the policy whose hold stops the turns of a card that carries one, whether or not it does: by the taking off of one of them the card may be let go.
    pub holds: Vec<TagId>,
    /// Its type. None where it has none.
    pub card_type: Option<CardType>,
}
