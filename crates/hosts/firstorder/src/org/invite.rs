// SPDX-License-Identifier: Apache-2.0
//! What `org invite` does on an organisation's database: it finds the member, has access judge the organisation and then the member, and make their code, in one unit of the board's store, and writes the code to its new file before that unit is finished, and nowhere else.

use std::fs;

use access_application::{Email, Invited, Store as _, Uninvitable, admins, invite_unjudged};
use board_application::{Failure, Store, begin, finish};
use cli::{Inviting, ORG_INVITE, Refused};
use pg::{Address, Bound, Transaction};
use wire::access::OrgInvited;
use wire::board::ActorId;
use wire::{Code, Refusal};

use super::{Also, details, nowhere};
use crate::credentials::{self, Held};
use crate::machine::random;
use crate::refusals::{unkept, unstored};

#[cfg(test)]
mod tests;

/// What a refusal of a store's failure calls that which was asked of it.
const DOING: &str = "The member's invitation";

/// Invites whom `inviting` says on `bound`, the organisation's database, which `address` names, in one unit of the board's store that `board` builds. The file is on the disk before the unit is finished, so that no code is kept that nobody was given, and is removed where the unit was not kept, or its answer was lost: the same line then makes another code, in place of whichever was kept.
///
/// # Errors
///
/// `no_organisation` where the organisation is not there or was removed, which is judged first; `usage` where nobody is found in it, where the member is bound, and where the file exists or cannot be made, or its folder cannot be synced; `bug` where randomness is not given or the file is not written or not removed; what [`unkept`] and [`unstored`] read of a store's failure; and what [`unfinished`] says of a unit that did not end as kept. In each case but a lost answer, nothing is kept, and the code that the member had is good for as long as it was.
pub(super) async fn invited<B: Store<Unit = Transaction>>(
    bound: Bound,
    address: &Address,
    inviting: &Inviting,
    board: impl FnOnce(Bound) -> B,
) -> Result<OrgInvited, Box<Refused>> {
    let unkept = |failure| unkept(failure, address, DOING, ORG_INVITE.words);
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let board = board(bound);

    let member = whom(&access, inviting).await.map_err(unkept)?;
    let random = random()?;
    let unit = begin(&board)
        .await
        .map_err(|failure| unstored(failure, address, DOING, ORG_INVITE.words))?;
    let answer = invite_unjudged(&access, unit, member, &random).await;
    let (unit, made) = match answer.map_err(unkept)? {
        Ok(made) => made,
        Err(Uninvitable::NoOrganisation) => {
            let so = "nobody is invited";
            return Err(nowhere(&inviting.organisation, address, so, &[]));
        }
        Err(Uninvitable::NoMember) => return Err(nobody(inviting, address)),
        Err(Uninvitable::Bound) => return Err(signs_in_already(inviting, address)),
    };
    let Invited {
        member,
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
    credentials::given(&inviting.file, Held::Code(&code), || {
        there(inviting, address)
    })?;
    finish(&board, unit)
        .await
        .map_err(|failure| unfinished(failure, inviting, address))?;
    Ok(invited)
}

/// Returns why nobody is known to be invited by `inviting`, whose unit ended on the database at `address` with `failure`, as [`super::unfinished`] says it: its file is removed in each case, and a lost answer is [`lost`]'s to say.
fn unfinished(failure: Failure, inviting: &Inviting, address: &Address) -> Box<Refused> {
    let (file, command) = (&inviting.file, ORG_INVITE.words);
    super::unfinished(failure, file, address, DOING, command, || {
        lost(inviting, address)
    })
}

/// Removes the file of `inviting`, and returns the refusal of an invitation that was sent to the database at `address` and whose answer was lost: `away`, with the reason `invitation_lost`, since the same line, run again, makes a code that is good, whichever was kept. Where the file is not removed it is `bug`, since the same line is refused while the file is there, and it says that the code in that file may be the good one.
fn lost(inviting: &Inviting, address: &Address) -> Box<Refused> {
    let shown = inviting.file.display().to_string();
    let sent = format!(
        "{} may be invited, or not: the invitation was sent to the database at `{address}`, and its answer was lost, so that it is not known whether it was kept.",
        said(inviting)
    );
    let refused = match fs::remove_file(&inviting.file) {
        Ok(()) => Refused::of(
            Refusal::new(
                Code::Away,
                &format!(
                    "{sent} The file `{shown}`, which held the new code, is removed, and a code made before may open nothing from now on."
                ),
            )
            .with_reason("invitation_lost"),
            "Run the same line again once this machine reaches the database, and hand on the code in the new file: it alone is good from then on.",
        ),
        Err(error) => Refused::new(
            Code::Bug,
            &format!(
                "{sent} The file `{shown}`, which holds the new code, was not removed: {error}. That code may be the one that is good, and a code made before may open nothing from now on."
            ),
            &format!(
                "Run the same line again once this machine reaches the database, with another new file for `--code`, and hand on the code in that one: it alone is good from then on. Then remove `{shown}` by hand."
            ),
        ),
    };
    with_file(refused, inviting, address)
}

/// Returns the member whom `inviting` names by an address or, where it names none, the organisation's first admin: the first of those who hold `admin` at it by a grant that is not revoked. None where there is none.
///
/// # Errors
///
/// The store's failure.
async fn whom(
    access: &access_infrastructure::PostgresStore,
    inviting: &Inviting,
) -> Result<Option<ActorId>, access_application::Failure> {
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

/// The refusal `usage` of an invitation of whoever is not found in the organisation of `inviting`, which the database at `address` keeps.
fn nobody(inviting: &Inviting, address: &Address) -> Box<Refused> {
    let (why, fix) = match &inviting.member {
        None => (
            "holds the role `admin`".to_owned(),
            "Name whom to invite by their address, in `--member`.",
        ),
        Some(member) => (
            format!("has the address `{member}`"),
            "Give `--member` the address of a member, or leave it out to invite its first admin.",
        ),
    };
    let organisation = &inviting.organisation;
    let refused = Refused::usage(
        &format!(
            "Nobody is invited: no member of the organisation `{organisation}`, on the database at `{address}`, {why}."
        ),
        fix,
    );
    details(refused, organisation, address, &[])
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
    details(refused, &inviting.organisation, address, &[])
}

/// The refusal `usage` of the new file of `inviting`, on the database at `address`, which exists already, as a run of `org invite` that ended between the file and its unit's end may have left it, with a code that was never kept.
fn there(inviting: &Inviting, address: &Address) -> Box<Refused> {
    let shown = inviting.file.display();
    let refused = Refused::usage(
        &format!(
            "The file `{shown}` exists already, and the code goes to a new file alone, so nobody is invited, and a code made before is good for as long as it was. An earlier `org invite` that was cut short may have left that file, with a code in it that opens nothing."
        ),
        "Hand on a code in that file only where the `org invite` that wrote it answered, and no later one made another; else give `--code` a file that does not exist.",
    );
    with_file(refused, inviting, address)
}

/// Returns `refused`, a refusal of `inviting` on the database at `address` that speaks of the code's file, with that file in its details.
fn with_file(refused: Box<Refused>, inviting: &Inviting, address: &Address) -> Box<Refused> {
    let file = [Also::File(&inviting.file)];
    details(refused, &inviting.organisation, address, &file)
}
