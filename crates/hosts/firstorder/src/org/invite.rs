// SPDX-License-Identifier: Apache-2.0
//! What `org invite` does on an organisation's database: it finds the member, has access make their code in one unit of the board's store, and writes the code to its new file before that unit is finished, and nowhere else.

use access_application::{
    Email, Failure, Invited, Store as _, Uninvitable, admins, invite_unjudged,
};
use board_application::{Store, begin, finish};
use cli::{Inviting, ORG_INVITE, Refused};
use pg::{Address, Bound, Transaction};
use serde_json::Value;
use wire::access::OrgInvited;
use wire::board::ActorId;

use crate::credentials::{self, Held, removed};
use crate::machine::random;
use crate::refusals::{unkept, unstored};

#[cfg(test)]
mod tests;

/// Invites whom `inviting` says on `bound`, the organisation's database, which `address` names, in one unit of the board's store that `board` builds. The file is on the disk before the unit is finished, so that no code is kept that nobody was given, and is removed where the unit was not kept, or its answer was lost: the same line then makes another code, in place of whichever was kept.
///
/// # Errors
///
/// `usage` where nobody is found, where the member is bound, and where the file exists or cannot be made, or its folder cannot be synced; `bug` where randomness is not given or the file is not written or not removed; and what [`unkept`] and [`unstored`] read of a store's failure. In each case but a lost answer, nothing is kept, and the code that the member had is good for as long as it was.
pub(super) async fn invited<B: Store<Unit = Transaction>>(
    bound: Bound,
    address: &Address,
    inviting: &Inviting,
    board: impl FnOnce(Bound) -> B,
) -> Result<OrgInvited, Box<Refused>> {
    let (doing, command) = ("The member's invitation", ORG_INVITE.words);
    let unkept = |failure| unkept(failure, address, doing, command);
    let unstored = |failure| unstored(failure, address, doing, command);
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let board = board(bound);

    let member = whom(&access, inviting).await.map_err(unkept)?;
    let member = member.ok_or_else(|| nobody(inviting, address))?;
    let random = random()?;
    let unit = begin(&board).await.map_err(unstored)?;
    let answer = invite_unjudged(&access, unit, member, &random).await;
    let (unit, made) = match answer.map_err(unkept)? {
        Ok(made) => made,
        Err(Uninvitable::NoMember) => return Err(nobody(inviting, address)),
        Err(Uninvitable::Bound) => return Err(signs_in_already(inviting, address)),
    };
    let Invited {
        code,
        address: theirs,
        ends,
    } = made;
    let invited = OrgInvited {
        organisation: inviting.organisation.clone(),
        member,
        address: theirs.as_str().parse().map_err(|_| {
            Refused::bug("The address that access keeps of the member does not read as one.")
        })?,
        file: inviting.file.display().to_string(),
        ends,
    };
    credentials::given(&inviting.file, Held::Code(&code), || there(inviting))?;
    if let Err(failure) = finish(&board, unit).await {
        removed(&inviting.file)?;
        return Err(unstored(failure));
    }
    Ok(invited)
}

/// Returns the member whom `inviting` names by an address or, where it names none, the organisation's first admin: the first of those who hold `admin` at it by a grant that is not revoked. None where there is none.
///
/// # Errors
///
/// The store's failure.
async fn whom(
    access: &access_infrastructure::PostgresStore,
    inviting: &Inviting,
) -> Result<Option<ActorId>, Failure> {
    match &inviting.member {
        None => Ok(admins(access).await?.first().copied()),
        Some(address) => {
            let kept = access.actors(&[Email::read(address)]).await?;
            Ok(kept.into_values().next())
        }
    }
}

/// Returns whom `inviting` says, as a refusal's sentence begins.
fn said(inviting: &Inviting) -> String {
    let organisation = &inviting.organisation;
    match &inviting.member {
        None => format!("The first admin of the organisation `{organisation}`"),
        Some(address) => format!("The member of the organisation `{organisation}` at `{address}`"),
    }
}

/// The refusal `usage` of an invitation of whoever is not found on the database at `address`.
fn nobody(inviting: &Inviting, address: &Address) -> Box<Refused> {
    let (why, fix) = match &inviting.member {
        None => (
            "or none of its members holds the role `admin` at it",
            "where it lists that one, name whom to invite by their address, in `--member`.",
        ),
        Some(_) => (
            "or none of its members has that address",
            "where it lists that one, give `--member` the address of a member, or leave it out to invite its first admin.",
        ),
    };
    let refused = Refused::usage(
        &format!(
            "{} is not found on the database at `{address}`: it keeps no such organisation, or the organisation was removed, {why}.",
            said(inviting)
        ),
        &format!(
            "Run `org list` on the same database, and name an organisation that it lists; {fix}"
        ),
    );
    refused.told(of(inviting, address))
}

/// The refusal `usage` of an invitation of a member of the database at `address` who is bound. It names no command that unbinds them, since there is none.
fn signs_in_already(inviting: &Inviting, address: &Address) -> Box<Refused> {
    let refused = Refused::usage(
        &format!(
            "{} is not invited: they signed in before, and are bound to the identity that they sign in by, so that a code is of no use to them.",
            said(inviting)
        ),
        "Have them sign in as they did before. Where they cannot, as where they lost that identity, an admin of the organisation unbinds their sign-in first, and only then can they be invited again.",
    );
    refused.told(of(inviting, address))
}

/// The refusal `usage` of the new file of `inviting`, which exists already.
fn there(inviting: &Inviting) -> Box<Refused> {
    let shown = inviting.file.display().to_string();
    let refused = Refused::usage(
        &format!(
            "The file `{shown}` exists already, and the code goes to a new file alone, so nobody is invited, and a code made before is good for as long as it was."
        ),
        "Give `--code` a file that does not exist.",
    );
    refused.told([("file", Value::from(shown))])
}

/// Returns the details of a refusal of `inviting` on the database at `address`.
fn of(inviting: &Inviting, address: &Address) -> [(&'static str, Value); 2] {
    [
        ("database", Value::from(address.to_string())),
        (
            "organisation",
            Value::from(inviting.organisation.to_string()),
        ),
    ]
}
