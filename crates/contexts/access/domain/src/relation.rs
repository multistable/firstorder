// SPDX-License-Identifier: Apache-2.0
//! The relations: who a person is to one card, and what each gives on that card alone.

use std::collections::BTreeSet;

use wire::access::Permission;

/// Who a person is to one card: its owner, its engineer (of a card), its reporter (of a card) or its holder; or, for one ask on it, its addressee. A relation gives what [`Relation::gives`] says, on that card alone. Each word is the relation's, not the default role's of the same name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Relation {
    /// Answers for what is wanted, and whether the outcome is right.
    Owner,
    /// Answers for how it is done, and whether the change is safe; on a project, signs any of its milestones.
    Engineer,
    /// Asked for it.
    Reporter,
    /// Works it now.
    Holder,
    /// Is whom one ask on the card is put to.
    Addressee,
}

/// What a reporter is given.
const REPORTER: &[Permission] = &[
    Permission::CardRead,
    Permission::CardComment,
    Permission::CardAnswer,
    Permission::CardWithdraw,
];

/// What an engineer (of a card) is given: on a project, the signature of any of its milestones. A card that is no project has no milestone, so on it this gives nothing that can be asked.
const ENGINEER: &[Permission] = &[Permission::PlanSign];

/// What an addressee is given, of the one ask put to them: an answer; a sign-off, where the ask is one; a milestone's signature, where it is one.
const ADDRESSEE: &[Permission] = &[
    Permission::CardAnswer,
    Permission::CardSignoff,
    Permission::PlanSign,
];

impl Relation {
    /// Every relation, each once.
    pub const ALL: &[Self] = &[
        Self::Owner,
        Self::Engineer,
        Self::Reporter,
        Self::Holder,
        Self::Addressee,
    ];

    /// Returns what the relation gives on its card. An owner is given what a reporter is, and a trial's verdict. A card's engineer is given a milestone's signature, on a project, and is besides the addressee of the card's acceptance and its sign-off. Its holder is given nothing beyond their role: holding says who works a card, never who may.
    #[must_use]
    pub fn gives(self) -> BTreeSet<Permission> {
        let parts: &[&[Permission]] = match self {
            Self::Owner => &[REPORTER, &[Permission::CardVerdict]],
            Self::Reporter => &[REPORTER],
            Self::Addressee => &[ADDRESSEE],
            Self::Engineer => &[ENGINEER],
            Self::Holder => &[],
        };
        parts.iter().copied().flatten().copied().collect()
    }
}
