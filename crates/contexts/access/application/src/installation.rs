// SPDX-License-Identifier: Apache-2.0
//! An installation (of an app) bound to an organisation by the consent that a member brought back: the consent locked, the member's own right asked, the installation bound or found bound already, and the consent ended by what came of it, all in one unit. Whether the installation is the person's at the service is asked there, and not here.

use std::collections::BTreeMap;

use access_domain::check::{Resource, Target};
use access_domain::{ConsentOutcome, role};
use access_ports::{Consent, Failure, Installation, Installations, Installed, Route};
use wire::access::{Caller, ConsentId, OrganisationId, Permission, Role, Surface};
use wire::board::ActorId;

use crate::check::{Asker, Refused, permitted};

/// What [`bind_installation`] made of a consent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bound {
    /// The unit bound the installation, so that its caller owes the log the line that says it.
    Now {
        /// The member who bound it, by bringing the consent back.
        member: ActorId,
        /// The installation.
        installation: Installation,
    },
    /// The unit bound nothing, and the log is owed nothing: the consent ended by this outcome, now or before. It is [`ConsentOutcome::Bound`] too, where the installation was the organisation's already.
    NotNow(ConsentOutcome),
}

/// Binds the installation that the consent `id` is of to `organisation`, the organisation of `store`, in `unit`, a unit of the board's store that its caller began, and which its caller finishes, with the line that it owes. Under the consent's lock, the member who brought the consent back is asked for `installation.manage` at the organisation, by [`permitted`], as the person that they are at the page, on their grants as `unit` reads them and on `listed`, the people of the policy in force: one who may not binds nothing. Then the installation is bound, as `installed` says it is, or is the organisation's already, or is another's, which is as much as is told of it. The consent ends by what came of it, and its code goes, in the same unit; one that has ended already is left as it is, and nothing is asked.
///
/// The caller answers for what the service says: that the installation is the person's, or an account's of theirs, and `installed`; and for whether the consent is too old.
///
/// # Errors
///
/// [`Failure::Misused`] where `organisation` is not `store`'s, before the unit is asked anything; and the store's failure, as each of its calls says. The unit is then dropped, and keeps nothing.
pub async fn bind_installation<S: Installations>(
    store: &S,
    unit: S::Unit,
    organisation: &OrganisationId,
    id: ConsentId,
    installed: &Installed,
    listed: &BTreeMap<ActorId, Role>,
) -> Result<(S::Unit, Bound), Failure> {
    if !store.is_of(organisation) {
        return Err(Failure::Misused(
            "An installation was to be bound to another organisation than the store's: a consent binds one to the organisation that keeps it.",
        ));
    }
    let (unit, consent) = store.lock_consent(unit, id).await?;
    let (member, installation) = match consent {
        Consent::Waiting {
            member,
            installation,
            code: _,
            kept: _,
        } => (member, installation),
        Consent::Ended { outcome, at: _ } => return Ok((unit, Bound::NotNow(outcome))),
    };
    let (unit, may) = may_bind(store, unit, organisation, member, listed).await?;
    if may.is_err() {
        let outcome = ConsentOutcome::NoRight;
        let unit = store.end_consent(unit, id, outcome).await?;
        return Ok((unit, Bound::NotNow(outcome)));
    }
    let (unit, route) = store.bind_installation(unit, id, installed).await?;
    let (outcome, bound) = match route {
        Route::New => (
            ConsentOutcome::Bound,
            Bound::Now {
                member,
                installation,
            },
        ),
        Route::Ours => (ConsentOutcome::Bound, Bound::NotNow(ConsentOutcome::Bound)),
        Route::Anothers => (
            ConsentOutcome::Elsewhere,
            Bound::NotNow(ConsentOutcome::Elsewhere),
        ),
    };
    let unit = store.end_consent(unit, id, outcome).await?;
    Ok((unit, bound))
}

/// Returns whether `member` may bind an installation to `organisation`, as `unit` reads their grants, beside what `listed` implies for them: the check's refusal, whose one log line is written, where they may not. A caller asks it too before it spends the consent's code at the service, which [`bind_installation`] comes after, and asks again.
///
/// # Errors
///
/// As [`permitted`]'s.
pub async fn may_bind<S: Installations>(
    store: &S,
    unit: S::Unit,
    organisation: &OrganisationId,
    member: ActorId,
    listed: &BTreeMap<ActorId, Role>,
) -> Result<(S::Unit, Result<(), Refused>), Failure> {
    // Whoever comes back with a consent comes back to a page, so they are judged as they are
    // there, though the unit is the platform's.
    let caller = Caller::Person {
        actor: member,
        role: role(listed, member),
        surface: Surface::Page,
    };
    let asker = Asker {
        organisation,
        caller: &caller,
        listed,
        board: None,
    };
    let at = Resource {
        organisation: organisation.clone(),
        target: Target::Organisation,
    };
    permitted(store, unit, &asker, &[Permission::InstallationManage], &at).await
}
