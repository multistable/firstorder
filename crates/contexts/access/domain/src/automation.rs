// SPDX-License-Identifier: Apache-2.0
//! What an automation may do: the one grant that it holds by being one, and the ceiling of its credential, a list of the program's own until an automation's object says which it is.

use wire::access::{At, Permission};

use crate::DefaultRole;
use crate::check::Grant;

/// Returns the one grant of an automation, `admin` at the organisation, which its being one implies and no row keeps. What it may do of all that `admin` gives, [`automation_holds`] says.
#[must_use]
pub const fn automations_grant() -> Grant {
    Grant {
        role: DefaultRole::Admin,
        at: At::Organisation,
    }
}

/// Returns whether the ceiling of an automation's credential holds `permission`: each that changes the organisation's configuration, and the reads of the nouns that those configure at the organisation; none on a card, none that is a person's own act, and no read of a board, of the lake or of the audit. The list is matched in full, so that a permission that is added later is an automation's only once it is written here.
#[must_use]
pub const fn automation_holds(permission: Permission) -> bool {
    match permission {
        Permission::LakeManage
        | Permission::BoardManage
        | Permission::ChannelManage
        | Permission::ChannelPause
        | Permission::WebhookManage
        | Permission::GrantGive
        | Permission::GrantRevoke
        | Permission::PolicyRead
        | Permission::PolicyWrite
        | Permission::RepositoryRead
        | Permission::RepositoryManage
        | Permission::PoolRead
        | Permission::PoolManage
        | Permission::InstallationRead
        | Permission::InstallationManage
        | Permission::ExtensionRead
        | Permission::ExtensionManage
        | Permission::AutomationRead
        | Permission::AutomationManage
        | Permission::CredentialRead
        | Permission::CredentialManage
        | Permission::SecretRead
        | Permission::SecretManage
        | Permission::MemberRead
        | Permission::MemberManage
        | Permission::TokenRead
        | Permission::TokenManage
        | Permission::SettingsRead
        | Permission::SettingsManage => true,
        Permission::CardRead
        | Permission::CardCreate
        | Permission::CardComment
        | Permission::CardEdit
        | Permission::CardMove
        | Permission::CardTake
        | Permission::CardAssign
        | Permission::CardTag
        | Permission::CardClose
        | Permission::CardReopen
        | Permission::CardOwn
        | Permission::CardAnswer
        | Permission::CardSplit
        | Permission::CardNote
        | Permission::CardLink
        | Permission::CardAttach
        | Permission::CardAsk
        | Permission::CardCheck
        | Permission::CardProof
        | Permission::CardRestart
        | Permission::CardAccept
        | Permission::CardDecline
        | Permission::CardWaive
        | Permission::CardRaise
        | Permission::CardStop
        | Permission::CardPause
        | Permission::CardRedact
        | Permission::CardTagGuarded
        | Permission::CardVerdict
        | Permission::CardQuarantine
        | Permission::CardClear
        | Permission::CardPass
        | Permission::CardSignoff
        | Permission::CardWithdraw
        | Permission::PlanBrief
        | Permission::PlanAccept
        | Permission::PlanSign
        | Permission::PrivateRead
        | Permission::TranscriptRead
        | Permission::LakeRead
        | Permission::LakeReadFenced
        | Permission::BoardRead
        | Permission::OrgPause
        | Permission::OrgMerges
        | Permission::AuditRead => false,
    }
}
