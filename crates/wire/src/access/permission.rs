// SPDX-License-Identifier: Apache-2.0
//! The permissions: each one thing that may be done, named once as a noun and a verb, with whether only a person's own act may do it, whether it changes the organisation's configuration, and whether a relation to a card may give it.

use std::fmt::{self, Display, Formatter};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::open::Grows;

/// One thing that may be done, named once as a noun and a verb, as `card.accept`. The program's list is closed, and every check of it is matched in full; it is published as a set that may grow. A reader that meets a permission that it does not know keeps it as it came, and decides nothing on it until a newer release knows it.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[schemars(transform = crate::open::open)]
pub enum Permission {
    /// Read a card, its log and its open words.
    #[serde(rename = "card.read")]
    CardRead,
    /// Create a card on a board. A create that takes the card asks `card.take` too, and one that names tags asks for each what adding that tag asks.
    #[serde(rename = "card.create")]
    CardCreate,
    /// Comment on a card.
    #[serde(rename = "card.comment")]
    CardComment,
    /// Edit a card's title, type or priority.
    #[serde(rename = "card.edit")]
    CardEdit,
    /// Move a card from one column to another. A move that means another act, by anyone but a turn, asks that act's permission in place of this one: the move of a card into dropped by its reporter or its owner, from any role, withdraws it and asks `card.withdraw`; any other move into dropped out of a role that waits for a yes declines it and asks `card.decline`; any other move into done or dropped closes it and asks `card.close`; a move into waiting to start out of a role that waits for a yes accepts it and asks `card.accept`. A turn's own move asks this one whatever its target, also into done, where it closes the card; one that cites a person's words asks `card.withdraw` into dropped, `card.accept` into waiting to start out of a role that waits for a yes, and this one for any other move.
    #[serde(rename = "card.move")]
    CardMove,
    /// Take a card from the program, and hand it back. Whoever holds it from a laptop hands back what that laptop's own person took, and nothing else.
    #[serde(rename = "card.take")]
    CardTake,
    /// Name a card's engineer or its owner.
    #[serde(rename = "card.assign")]
    CardAssign,
    /// Add or remove a tag that the policy does not declare, or remove one that the card carries and that is not in effect; and, from anywhere but a laptop, add or remove any other whose `set_by` names whoever does it; but for `paused`, which `card.pause` alone moves.
    #[serde(rename = "card.tag")]
    CardTag,
    /// Close a card, done or dropped with its reason.
    #[serde(rename = "card.close")]
    CardClose,
    /// Reopen a closed card. Whoever holds it from a laptop reopens what that laptop's own person closed, and nothing else.
    #[serde(rename = "card.reopen")]
    CardReopen,
    /// Be named a card's owner.
    #[serde(rename = "card.own")]
    CardOwn,
    /// Answer a question put on a card. An answer that settles another sort of ask asks that act's permission in place of this one.
    #[serde(rename = "card.answer")]
    CardAnswer,
    /// Split a card into pieces, each a card of its own.
    #[serde(rename = "card.split")]
    CardSplit,
    /// Write a note on a card.
    #[serde(rename = "card.note")]
    CardNote,
    /// Link a card to something outside it, or remove a link.
    #[serde(rename = "card.link")]
    CardLink,
    /// Attach a file to a card.
    #[serde(rename = "card.attach")]
    CardAttach,
    /// Put an ask on a card, or withdraw one.
    #[serde(rename = "card.ask")]
    CardAsk,
    /// Set a check on a card. The check `signoff` asks `card.signoff` in place of this one.
    #[serde(rename = "card.check")]
    CardCheck,
    /// Give a card's proof, one's word on what ran on its change.
    #[serde(rename = "card.proof")]
    CardProof,
    /// Begin a card's next turn fresh, from its brief.
    #[serde(rename = "card.restart")]
    CardRestart,
    /// Accept a card's brief, so that its work may begin.
    #[serde(rename = "card.accept")]
    CardAccept,
    /// Decline a card, so that it is not done.
    #[serde(rename = "card.decline")]
    CardDecline,
    /// Waive a check, with a reason.
    #[serde(rename = "card.waive")]
    CardWaive,
    /// Raise the spending limit of a card or a project.
    #[serde(rename = "card.raise")]
    CardRaise,
    /// Stop a card's running turn.
    #[serde(rename = "card.stop")]
    CardStop,
    /// Pause a card or a project, and resume it. Whoever holds it from a laptop resumes what that laptop's own person alone paused, and nothing else.
    #[serde(rename = "card.pause")]
    CardPause,
    /// Blank a text everywhere it was copied.
    #[serde(rename = "card.redact")]
    CardRedact,
    /// Add or remove a tag that the policy declares, but for `paused`, which `card.pause` alone moves, where its `set_by` does not name whoever does it, or from a laptop; but to remove one that the card carries and that is not in effect asks `card.tag`.
    #[serde(rename = "card.tag_guarded")]
    CardTagGuarded,
    /// Give a trial's verdict.
    #[serde(rename = "card.verdict")]
    CardVerdict,
    /// Quarantine a card.
    #[serde(rename = "card.quarantine")]
    CardQuarantine,
    /// Clear a card's quarantine.
    #[serde(rename = "card.clear")]
    CardClear,
    /// Send on an agent's words that were held for a member.
    #[serde(rename = "card.pass")]
    CardPass,
    /// Sign off a card's change.
    #[serde(rename = "card.signoff")]
    CardSignoff,
    /// Withdraw a card.
    #[serde(rename = "card.withdraw")]
    CardWithdraw,
    /// Write a new revision of a card's brief or of a project's plan.
    #[serde(rename = "plan.brief")]
    PlanBrief,
    /// Accept a revision of a project's plan.
    #[serde(rename = "plan.accept")]
    PlanAccept,
    /// Sign a project's milestone.
    #[serde(rename = "plan.sign")]
    PlanSign,
    /// Read a card's private words.
    #[serde(rename = "private.read")]
    PrivateRead,
    /// Read a session's transcript.
    #[serde(rename = "transcript.read")]
    TranscriptRead,
    /// Read the lake's tables.
    #[serde(rename = "lake.read")]
    LakeRead,
    /// Read the lake's tables that are fenced.
    #[serde(rename = "lake.read_fenced")]
    LakeReadFenced,
    /// Configure the organisation's lake.
    #[serde(rename = "lake.manage")]
    LakeManage,
    /// Read a board and the cards on it.
    #[serde(rename = "board.read")]
    BoardRead,
    /// Configure a board's own object.
    #[serde(rename = "board.manage")]
    BoardManage,
    /// Configure a board's channels.
    #[serde(rename = "channel.manage")]
    ChannelManage,
    /// Pause a channel, and resume it.
    #[serde(rename = "channel.pause")]
    ChannelPause,
    /// Configure a board's webhooks.
    #[serde(rename = "webhook.manage")]
    WebhookManage,
    /// Give a grant.
    #[serde(rename = "grant.give")]
    GrantGive,
    /// Revoke a grant.
    #[serde(rename = "grant.revoke")]
    GrantRevoke,
    /// Read the organisation's policy.
    #[serde(rename = "policy.read")]
    PolicyRead,
    /// Write the organisation's policy.
    #[serde(rename = "policy.write")]
    PolicyWrite,
    /// Read the organisation's repositories.
    #[serde(rename = "repository.read")]
    RepositoryRead,
    /// Configure the organisation's repositories.
    #[serde(rename = "repository.manage")]
    RepositoryManage,
    /// Read the organisation's pools.
    #[serde(rename = "pool.read")]
    PoolRead,
    /// Configure the organisation's pools.
    #[serde(rename = "pool.manage")]
    PoolManage,
    /// Read the organisation's installations.
    #[serde(rename = "installation.read")]
    InstallationRead,
    /// Configure the organisation's installations.
    #[serde(rename = "installation.manage")]
    InstallationManage,
    /// Read the organisation's extensions.
    #[serde(rename = "extension.read")]
    ExtensionRead,
    /// Configure the organisation's extensions.
    #[serde(rename = "extension.manage")]
    ExtensionManage,
    /// Read the organisation's automations.
    #[serde(rename = "automation.read")]
    AutomationRead,
    /// Configure the organisation's automations.
    #[serde(rename = "automation.manage")]
    AutomationManage,
    /// Read the organisation's model credentials.
    #[serde(rename = "credential.read")]
    CredentialRead,
    /// Configure the organisation's model credentials.
    #[serde(rename = "credential.manage")]
    CredentialManage,
    /// Read the organisation's secrets, never their values.
    #[serde(rename = "secret.read")]
    SecretRead,
    /// Configure the organisation's secrets.
    #[serde(rename = "secret.manage")]
    SecretManage,
    /// Read the organisation's members.
    #[serde(rename = "member.read")]
    MemberRead,
    /// Configure the organisation's members.
    #[serde(rename = "member.manage")]
    MemberManage,
    /// Read the organisation's tokens, never their texts.
    #[serde(rename = "token.read")]
    TokenRead,
    /// Make and revoke the organisation's tokens.
    #[serde(rename = "token.manage")]
    TokenManage,
    /// Read the organisation's settings.
    #[serde(rename = "settings.read")]
    SettingsRead,
    /// Configure the organisation's settings.
    #[serde(rename = "settings.manage")]
    SettingsManage,
    /// Pause the whole organisation, and resume it.
    #[serde(rename = "org.pause")]
    OrgPause,
    /// Say whether the organisation's changes need a person's sign-off to merge.
    #[serde(rename = "org.merges")]
    OrgMerges,
    /// Read the organisation's audit.
    #[serde(rename = "audit.read")]
    AuditRead,
}

impl Grows for Permission {}

/// Writes the permission's name as it is published, `card.accept`, from the one place that names it, its serialized form.
impl Display for Permission {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.serialize(formatter)
    }
}

impl Permission {
    /// Every permission, each once, in the order of the list.
    pub const ALL: &[Self] = &[
        Self::CardRead,
        Self::CardCreate,
        Self::CardComment,
        Self::CardEdit,
        Self::CardMove,
        Self::CardTake,
        Self::CardAssign,
        Self::CardTag,
        Self::CardClose,
        Self::CardReopen,
        Self::CardOwn,
        Self::CardAnswer,
        Self::CardSplit,
        Self::CardNote,
        Self::CardLink,
        Self::CardAttach,
        Self::CardAsk,
        Self::CardCheck,
        Self::CardProof,
        Self::CardRestart,
        Self::CardAccept,
        Self::CardDecline,
        Self::CardWaive,
        Self::CardRaise,
        Self::CardStop,
        Self::CardPause,
        Self::CardRedact,
        Self::CardTagGuarded,
        Self::CardVerdict,
        Self::CardQuarantine,
        Self::CardClear,
        Self::CardPass,
        Self::CardSignoff,
        Self::CardWithdraw,
        Self::PlanBrief,
        Self::PlanAccept,
        Self::PlanSign,
        Self::PrivateRead,
        Self::TranscriptRead,
        Self::LakeRead,
        Self::LakeReadFenced,
        Self::LakeManage,
        Self::BoardRead,
        Self::BoardManage,
        Self::ChannelManage,
        Self::ChannelPause,
        Self::WebhookManage,
        Self::GrantGive,
        Self::GrantRevoke,
        Self::PolicyRead,
        Self::PolicyWrite,
        Self::RepositoryRead,
        Self::RepositoryManage,
        Self::PoolRead,
        Self::PoolManage,
        Self::InstallationRead,
        Self::InstallationManage,
        Self::ExtensionRead,
        Self::ExtensionManage,
        Self::AutomationRead,
        Self::AutomationManage,
        Self::CredentialRead,
        Self::CredentialManage,
        Self::SecretRead,
        Self::SecretManage,
        Self::MemberRead,
        Self::MemberManage,
        Self::TokenRead,
        Self::TokenManage,
        Self::SettingsRead,
        Self::SettingsManage,
        Self::OrgPause,
        Self::OrgMerges,
        Self::AuditRead,
    ];

    /// Returns whether only a person's own act may do it: taken on a page, at a desk, under the person's own token, or by an agent that cites the words in which the person gave it. A laptop's token never holds one.
    #[must_use]
    pub const fn personal(self) -> bool {
        match self.sort() {
            Sort::Personal | Sort::PersonalByRelation => true,
            Sort::Plain | Sort::ByRelation | Sort::Configuration => false,
        }
    }

    /// Returns whether it changes the organisation's configuration. A laptop's token never holds one, but where its person may make the organisation's first pool.
    #[must_use]
    pub const fn configuration(self) -> bool {
        match self.sort() {
            Sort::Configuration => true,
            Sort::Plain | Sort::ByRelation | Sort::Personal | Sort::PersonalByRelation => false,
        }
    }

    /// Returns whether a person's relation to one card may give it on that card, as the table of what each relation gives says.
    #[must_use]
    pub const fn by_relation(self) -> bool {
        match self.sort() {
            Sort::ByRelation | Sort::PersonalByRelation => true,
            Sort::Plain | Sort::Personal | Sort::Configuration => false,
        }
    }

    /// Returns which of the five sorts it is, which `personal`, `configuration` and `by_relation` read.
    const fn sort(self) -> Sort {
        match self {
            Self::CardRead | Self::CardComment | Self::CardAnswer => Sort::ByRelation,
            Self::CardVerdict | Self::CardSignoff | Self::CardWithdraw | Self::PlanSign => {
                Sort::PersonalByRelation
            }
            Self::CardAccept
            | Self::CardDecline
            | Self::CardWaive
            | Self::CardRaise
            | Self::CardStop
            | Self::CardRedact
            | Self::CardTagGuarded
            | Self::CardQuarantine
            | Self::CardClear
            | Self::CardPass
            | Self::PlanAccept
            | Self::OrgPause
            | Self::OrgMerges => Sort::Personal,
            Self::LakeManage
            | Self::BoardManage
            | Self::ChannelManage
            | Self::ChannelPause
            | Self::WebhookManage
            | Self::GrantGive
            | Self::GrantRevoke
            | Self::PolicyWrite
            | Self::RepositoryManage
            | Self::PoolManage
            | Self::InstallationManage
            | Self::ExtensionManage
            | Self::AutomationManage
            | Self::CredentialManage
            | Self::SecretManage
            | Self::MemberManage
            | Self::TokenManage
            | Self::SettingsManage => Sort::Configuration,
            Self::CardCreate
            | Self::CardEdit
            | Self::CardMove
            | Self::CardTake
            | Self::CardAssign
            | Self::CardTag
            | Self::CardClose
            | Self::CardReopen
            | Self::CardOwn
            | Self::CardSplit
            | Self::CardNote
            | Self::CardLink
            | Self::CardAttach
            | Self::CardAsk
            | Self::CardCheck
            | Self::CardProof
            | Self::CardRestart
            | Self::CardPause
            | Self::PlanBrief
            | Self::PrivateRead
            | Self::TranscriptRead
            | Self::LakeRead
            | Self::LakeReadFenced
            | Self::BoardRead
            | Self::PolicyRead
            | Self::RepositoryRead
            | Self::PoolRead
            | Self::InstallationRead
            | Self::ExtensionRead
            | Self::AutomationRead
            | Self::CredentialRead
            | Self::SecretRead
            | Self::MemberRead
            | Self::TokenRead
            | Self::SettingsRead
            | Self::AuditRead => Sort::Plain,
        }
    }
}

/// Which answers a permission gives of the three, as one value, so that no permission is written in three lists that could disagree.
#[derive(Clone, Copy)]
enum Sort {
    /// Neither personal, of the configuration, nor given by a relation.
    Plain,
    /// Given by a relation, and not personal.
    ByRelation,
    /// Personal, and given by no relation.
    Personal,
    /// Personal, and given by a relation.
    PersonalByRelation,
    /// Of the configuration.
    Configuration,
}
