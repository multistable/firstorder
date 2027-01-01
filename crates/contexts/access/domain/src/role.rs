// SPDX-License-Identifier: Apache-2.0
//! The default roles: the seven named sets of permissions that the program carries, two of them the organisation's and five a board's.

use std::collections::BTreeSet;

use wire::access::{Permission, RoleId};

/// A role that the program carries, by its id. `admin` and the role `member` are the organisation's; the other five are a board's, and one granted at the organisation holds on every board, but a guest's on a closed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DefaultRole {
    /// The organisation's administrator: every permission.
    Admin,
    /// A member of the organisation: on each board that is open to the organisation, what a viewer holds, and the organisation's policy to read.
    Member,
    /// A board's maintainer: the board's own object, its channels, its webhooks and its grants, and all that an engineer holds.
    Maintainer,
    /// A board's engineer: every act on a card but what a relation alone gives, and the card's private words and transcripts.
    Engineer,
    /// A board's reporter: creates cards, comments, attaches files, answers what is put to them, and may be a card's owner.
    Reporter,
    /// A board's viewer: reads.
    Viewer,
    /// A guest of a board, admitted by a connector: creates cards, comments, attaches files and answers, on their own cards alone.
    Guest,
}

/// What a guest holds.
const GUEST: &[Permission] = &[
    Permission::CardCreate,
    Permission::CardComment,
    Permission::CardAnswer,
    Permission::CardAttach,
];

/// What a reporter holds.
const REPORTER: &[Permission] = &[
    Permission::CardRead,
    Permission::BoardRead,
    Permission::CardCreate,
    Permission::CardComment,
    Permission::CardAnswer,
    Permission::CardOwn,
    Permission::CardAttach,
];

/// What a viewer holds, and the role `member` on each board that is open to the organisation.
const VIEWER: &[Permission] = &[
    Permission::CardRead,
    Permission::BoardRead,
    Permission::LakeRead,
    Permission::PolicyRead,
];

/// What an engineer holds beside a reporter's and a viewer's: every other permission of a card and of a plan, but those that a relation alone gives, which no role but `admin` holds; and a card's private words, its transcripts and the lake's fenced tables.
const ENGINEER: &[Permission] = &[
    Permission::CardEdit,
    Permission::CardMove,
    Permission::CardTake,
    Permission::CardAssign,
    Permission::CardTag,
    Permission::CardClose,
    Permission::CardReopen,
    Permission::CardSplit,
    Permission::CardNote,
    Permission::CardLink,
    Permission::CardAsk,
    Permission::CardCheck,
    Permission::CardProof,
    Permission::CardRestart,
    Permission::CardAccept,
    Permission::CardDecline,
    Permission::CardWaive,
    Permission::CardRaise,
    Permission::CardStop,
    Permission::CardPause,
    Permission::CardRedact,
    Permission::CardTagGuarded,
    Permission::CardVerdict,
    Permission::CardPass,
    Permission::PlanBrief,
    Permission::PlanAccept,
    Permission::PrivateRead,
    Permission::TranscriptRead,
    Permission::LakeReadFenced,
];

/// What a maintainer holds beside an engineer's, on their board.
const MAINTAINER: &[Permission] = &[
    Permission::BoardManage,
    Permission::ChannelManage,
    Permission::ChannelPause,
    Permission::WebhookManage,
    Permission::GrantGive,
    Permission::GrantRevoke,
];

impl DefaultRole {
    /// Every default role, each once.
    pub const ALL: &[Self] = &[
        Self::Admin,
        Self::Member,
        Self::Maintainer,
        Self::Engineer,
        Self::Reporter,
        Self::Viewer,
        Self::Guest,
    ];

    /// Returns the role's id, as a grant names it.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Member => "member",
            Self::Maintainer => "maintainer",
            Self::Engineer => "engineer",
            Self::Reporter => "reporter",
            Self::Viewer => "viewer",
            Self::Guest => "guest",
        }
    }

    /// Returns the role whose id is `id`, as a grant names it; none where no default role has that id.
    #[must_use]
    pub fn read(id: &RoleId) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|role| role.id() == id.as_str())
    }

    /// Returns whether the role is the organisation's, given at the organisation alone: `admin` and the role `member`. Every other is a board's.
    #[must_use]
    pub const fn organisations(self) -> bool {
        match self {
            Self::Admin | Self::Member => true,
            Self::Maintainer | Self::Engineer | Self::Reporter | Self::Viewer | Self::Guest => {
                false
            }
        }
    }

    /// Returns how wide the role is beside the others, for whoever is told one of the several that they hold: a role that holds all that another does is the wider; a reporter's, which acts, is wider than a viewer's; and a viewer's, a board's own, than the role `member`, which gives the same there.
    pub(crate) const fn width(self) -> u8 {
        match self {
            Self::Guest => 0,
            Self::Member => 1,
            Self::Viewer => 2,
            Self::Reporter => 3,
            Self::Engineer => 4,
            Self::Maintainer => 5,
            Self::Admin => 6,
        }
    }

    /// Returns the permissions that the role holds.
    #[must_use]
    pub fn permissions(self) -> BTreeSet<Permission> {
        let parts: &[&[Permission]] = match self {
            Self::Admin => &[Permission::ALL],
            Self::Member | Self::Viewer => &[VIEWER],
            Self::Maintainer => &[REPORTER, VIEWER, ENGINEER, MAINTAINER],
            Self::Engineer => &[REPORTER, VIEWER, ENGINEER],
            Self::Reporter => &[REPORTER],
            Self::Guest => &[GUEST],
        };
        parts.iter().copied().flatten().copied().collect()
    }
}
