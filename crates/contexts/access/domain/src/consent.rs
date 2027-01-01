// SPDX-License-Identifier: Apache-2.0
//! What came of a consent, which a member brought back from an outside service: each outcome, one of a closed set, whose words a store's row writes.

/// The outcome (of a consent): what came of it, kept once and never changed. It names no other organisation, so that whoever reads that an installation is bound elsewhere learns nothing of where.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConsentOutcome {
    /// The installation is the organisation's: it was bound as the consent ended, or stood bound to it before.
    Bound,
    /// The installation is bound already, and not to the organisation.
    Elsewhere,
    /// The member may not manage the organisation's installations.
    NoRight,
    /// The service does not say that the installation's account is the person's, or one that they own.
    NotTheirs,
    /// The service did not let the program's app read who the account's members are, for the person who came back, so that nobody can say whether they own it: an owner of the account has to let it, or, where the account's organisation signs its people in by itself, the person has to do that at the service first.
    MembersUnread,
    /// The service gives nothing for the code until the person has shown it that their email address is theirs.
    Unverified,
    /// The code was worth nothing when it was used, or was used and nothing came of it, or was never used in time: the person begins again.
    Lost,
}

impl ConsentOutcome {
    /// Every outcome.
    pub const ALL: [Self; 7] = [
        Self::Bound,
        Self::Elsewhere,
        Self::NoRight,
        Self::NotTheirs,
        Self::MembersUnread,
        Self::Unverified,
        Self::Lost,
    ];

    /// Returns the outcome's word, which a store's row writes.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Bound => "bound",
            Self::Elsewhere => "elsewhere",
            Self::NoRight => "no_right",
            Self::NotTheirs => "not_theirs",
            Self::MembersUnread => "members_unread",
            Self::Unverified => "unverified",
            Self::Lost => "lost",
        }
    }

    /// Returns the outcome that `word` writes; none where it is no outcome's.
    #[must_use]
    pub fn read(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|each| each.word() == word)
    }
}
