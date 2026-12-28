// SPDX-License-Identifier: Apache-2.0
//! The check (of a permission) as access's use cases ask it: the check's one caller outside access's domain in what the program runs, which writes the one log line of a refused check, and hands up a refusal of its own.

use access_domain::DefaultRole;
use access_domain::check::{self, CallerGrants, Denied, Missing, Permit, Resource, Step};
use wire::access::Permission;

/// What is asked of the check.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Asked {
    /// Whether the caller may do one permission.
    Permission(Permission),
    /// Whether the caller may give a grant of one role.
    Give(DefaultRole),
    /// Whether the caller may revoke a grant of one role.
    Revoke(DefaultRole),
}

/// A refusal of the check, made from its parts, whose one log line is written already: whoever answers it to a caller writes no second one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The step that refused.
    pub step: Step,
    /// The permission that was asked, or that a grant would exceed.
    pub permission: Permission,
    /// What is missing.
    pub missing: Missing,
    /// The roles whose holders can give a grant that would allow it; none where no grant would.
    pub ask: Vec<DefaultRole>,
}

/// Returns whether `asker` may do `what` it asks on `resource`: the check's permit; or its refusal, once one log line at `info` is written of it, the event `access.decision`, which names the caller's organisation and actor, and the permission and the step of the refusal, and nothing else. An allowed check writes no log line.
///
/// # Errors
///
/// The refusal, as the check, or the judgement of a grant's giving or revoking, says.
pub(crate) fn check(
    asker: &CallerGrants,
    what: Asked,
    resource: &Resource,
) -> Result<Permit, Refused> {
    let judged = match what {
        Asked::Permission(permission) => check::check(asker, permission, resource),
        Asked::Give(role) => check::give(asker, role, resource),
        Asked::Revoke(role) => check::revoke(asker, role, resource),
    };
    judged.map_err(|denied| {
        let Denied {
            step,
            permission,
            missing,
            ask,
        } = denied;
        tracing::info!(
            event = "access.decision",
            outcome = "refused",
            org = %asker.organisation,
            actor = %asker.caller.actor(),
            permission = %permission,
            step = %step
        );
        Refused {
            step,
            permission,
            missing,
            ask,
        }
    })
}
