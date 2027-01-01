// SPDX-License-Identifier: Apache-2.0
//! The effect that binds an installation (of the forge's app) to its organisation, by the consent of a member, which owes it: whether the consent waits and its member may bind, and what the kind gives of its own, as [`Kind`] says: the consent's lock, the one asking of the forge, by the consent's code, whose the installation is, and what the answer makes of the consent, which every end leaves with an outcome and no code. It is never repeated once the code may have been sent, since a code is good once; and a consent too old ends by the clock alone.

use std::future::ready;

use access_application::{
    App, Bound, Consent, ConsentCode, ConsentOutcome, Installation, Installations, Installed,
    Selection, bind_installation, may_bind,
};
use board_application::{Judging, Store, append_bound, begin, finish, now};
use flow_domain::KeptEffect;
use flow_ports::Effects;
use landing_application::{AppExchange, Covers, Failed, ForgeCode, InstallationId, Owned, Unowned};
use wire::Time;
use wire::access::{ConsentId, InstallationBound, OrganisationId};
use wire::board::ActorId;

use super::kind::{Kind, Rest};
use crate::advance::unwritten;
use crate::{EngineParts, Failure, read_code};

/// How long, in seconds, the forge takes the code of a consent, from when the consent was kept: the ten minutes that it gives a code, from a moment before that.
const CODE_SECONDS: u32 = 600;

/// How long, in seconds, a consent waits at the most before the engine ends it, whatever keeps it from being judged: an hour, past which its code is long worth nothing.
const CONSENT_SECONDS: u32 = 3_600;

/// The kind (of an effect) that binds the installation that one consent is of, over what it runs on in the consent's organisation.
pub(super) struct BindInstallation<'a, B, A> {
    /// The consent that owes the binding.
    consent: ConsentId,
    /// The board's store, whose log is owed the line of a binding.
    board: &'a B,
    /// Access's store, which keeps the consent, and the installation once it is bound.
    access: &'a A,
    /// Landing's exchange (of a code), which asks the forge; none where the program was told nothing of its app.
    exchange: Option<&'a AppExchange>,
    /// The organisation.
    organisation: &'a OrganisationId,
}

impl<'a, B, A> BindInstallation<'a, B, A> {
    /// Returns the kind over `parts`, those of the organisation that keeps `consent`, which owes the binding.
    pub(super) fn over<F, T, E, S>(
        parts: &'a EngineParts<B, F, T, E, A, S>,
        consent: ConsentId,
    ) -> Self {
        Self {
            consent,
            board: &parts.board,
            access: &parts.access,
            exchange: parts.exchange.as_deref(),
            organisation: &parts.organisation,
        }
    }
}

/// What a look at a consent that waits finds: what the forge is asked with, and by when.
pub(super) struct Look {
    /// The member who brought it back.
    member: ActorId,
    /// The installation that it is of.
    installation: Installation,
    /// Its code.
    code: ConsentCode,
    /// When it was kept.
    kept: Time,
}

impl Look {
    /// Returns what `consent` holds while it waits: none where it has ended.
    fn of(consent: Consent) -> Option<Self> {
        match consent {
            Consent::Waiting {
                member,
                installation,
                code,
                kept,
            } => Some(Self {
                member,
                installation,
                code,
                kept,
            }),
            Consent::Ended { outcome: _, at: _ } => None,
        }
    }

    /// Returns what the forge is asked: the code, and the installation by the forge's own number. None where the installation has no number of the forge's, which the forge then lists for nobody.
    fn asked(&self) -> Option<(ForgeCode, InstallationId)> {
        let number = match self.installation.app() {
            App::GitHub => self.installation.id().parse().ok()?,
        };
        let code = ForgeCode::read(self.code.written())?;
        Some((code, InstallationId::numbered(number)))
    }
}

/// Ends as lost the consent `id` of the organisation of `parts`, which owes `owed`, where it was kept [`CONSENT_SECONDS`] ago or more and no try of `owed` runs, and removes the effect, in one unit of its own; and returns whether it did. It reads no policy, and judges nobody: so a consent ends, and its code goes, also where nothing can be judged, as by a policy that does not read. The unit is finished where it ends nothing too, so that the consent is free for the unit after it.
///
/// # Errors
///
/// The store's failure, as each of its calls says.
pub(super) async fn aged<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    id: ConsentId,
    owed: &KeptEffect,
) -> Result<bool, Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
    A: Installations<Unit = B::Unit>,
{
    let (board, effects, access) = (&parts.board, &parts.effects, &parts.access);
    let unit = begin(board).await.map_err(Failure::Board)?;
    let locked = access.lock_consent(unit, id).await;
    let (unit, consent) = locked.map_err(Failure::Access)?;
    let locked = effects.lock_effect(unit, owed.key).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let old = |look: Look| look.kept.plus_seconds(CONSENT_SECONDS) <= at;
    let old = Look::of(consent).is_some_and(old);
    let (unit, aged) = match kept {
        Some(effect) if old && effect.id == owed.id && effect.next() <= at => {
            let ended = access.end_consent(unit, id, ConsentOutcome::Lost).await;
            let unit = ended.map_err(Failure::Access)?;
            let removed = effects.remove_effect(unit, &effect).await;
            (removed.map_err(Failure::Flow)?, true)
        }
        Some(_) | None => (unit, false),
    };
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(aged)
}

impl<B, A> BindInstallation<'_, B, A>
where
    B: Store,
    A: Installations<Unit = B::Unit>,
{
    /// Ends the consent by `outcome` in `unit`, which holds its lock.
    ///
    /// # Errors
    ///
    /// The store's failure.
    async fn ended(&self, unit: B::Unit, outcome: ConsentOutcome) -> Result<B::Unit, Failure> {
        let ended = self.access.end_consent(unit, self.consent, outcome).await;
        ended.map_err(Failure::Access)
    }

    /// Binds the installation in `unit` as the forge says it is, `owned`, where the member may bind it still and no organisation has it, ends the consent by what came of it, and writes the log's line of an installation that the unit bound.
    ///
    /// # Errors
    ///
    /// [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; and the store's failure.
    async fn bound(
        &self,
        unit: B::Unit,
        judging: &Judging,
        owned: &Owned,
    ) -> Result<B::Unit, Failure> {
        let installed = Installed {
            account: owned.account.name.as_str().to_owned(),
            selection: match owned.covers {
                Covers::All => Selection::All,
                Covers::Chosen => Selection::Chosen,
            },
        };
        let bound = bind_installation(
            self.access,
            unit,
            self.organisation,
            self.consent,
            &installed,
            &judging.listed,
        )
        .await;
        let (unit, bound) = bound.map_err(Failure::Access)?;
        let line = match bound {
            Bound::Now {
                member,
                installation,
            } => InstallationBound {
                member,
                installation: installation.id().to_owned(),
            },
            Bound::NotNow(_) => return Ok(unit),
        };
        let appended = append_bound(self.board, unit, judging, line).await;
        appended.map_err(unwritten)
    }

    /// Writes the one log line of an asking that says nothing of the person, `answer`, and no line of any other: the event `flow.binding`, with the organisation, the consent's id and the case, and neither the code nor whose the installation is. It is at `error` where what whoever runs the program set for the app is not taken, or nothing was set, which stays so until they mend it; and at `warn` where the forge itself failed.
    fn told(&self, answer: &Result<Owned, Unowned>) {
        let failed = match answer {
            Ok(_)
            | Err(
                Unowned::NotTheirs
                | Unowned::NotListed
                | Unowned::Lost
                | Unowned::MembersUnread
                | Unowned::Unverified,
            ) => return,
            Err(Unowned::Misconfigured) => {
                tracing::error!(
                    event = "flow.binding",
                    outcome = "failed",
                    org = %self.organisation,
                    consent = %self.consent,
                    code = "forge_app_misconfigured"
                );
                return;
            }
            Err(Unowned::Failed(failed) | Unowned::Spent(failed)) => *failed,
        };
        tracing::warn!(
            event = "flow.binding",
            outcome = "failed",
            org = %self.organisation,
            consent = %self.consent,
            code = read_code(failed)
        );
    }
}

impl<B, A> Kind for BindInstallation<'_, B, A>
where
    B: Store,
    A: Installations<Unit = B::Unit>,
{
    type Unit = B::Unit;
    /// The consent, as its lock read it.
    type Held = Consent;
    type Look = Look;
    type Answer = Result<Owned, Unowned>;

    /// It waits for another unit that holds the consent, as [`hold`](Kind::hold) does, and never answers that one does: no unit holds a consent but the one that takes its arrival and those of a try, each for the length of a few statements.
    async fn hold_if_free(&self, unit: B::Unit) -> Result<Option<(B::Unit, Consent)>, Failure> {
        self.hold(unit).await.map(Some)
    }

    async fn hold(&self, unit: B::Unit) -> Result<(B::Unit, Consent), Failure> {
        let locked = self.access.lock_consent(unit, self.consent).await;
        locked.map_err(Failure::Access)
    }

    /// The code may have been sent by the try that nothing settled, and a code is good once: so a consent that waits still ends as lost, and is read again as it then is.
    async fn unsettled(&self, unit: B::Unit, held: Consent) -> Result<(B::Unit, Consent), Failure> {
        match held {
            Consent::Waiting {
                member: _,
                installation: _,
                code: _,
                kept: _,
            } => {
                let unit = self.ended(unit, ConsentOutcome::Lost).await?;
                self.hold(unit).await
            }
            Consent::Ended { outcome: _, at: _ } => Ok((unit, held)),
        }
    }

    /// A consent owes the binding while it waits and its member may bind an installation, as access's check says by the policy in force and their grants as the unit reads them. One whose member may not ends here, for want of the right: before the forge is asked, so that their code is never sent, or as the try settles, so that nothing is bound.
    async fn look(
        &self,
        unit: B::Unit,
        judging: &Judging,
        held: Consent,
    ) -> Result<(B::Unit, Option<Look>), Failure> {
        let Some(look) = Look::of(held) else {
            return Ok((unit, None));
        };
        let listed = &judging.listed;
        let judged = may_bind(self.access, unit, self.organisation, look.member, listed).await;
        let (unit, may) = judged.map_err(Failure::Access)?;
        if may.is_ok() {
            return Ok((unit, Some(look)));
        }
        let unit = self.ended(unit, ConsentOutcome::NoRight).await?;
        Ok((unit, None))
    }

    async fn call(&self, look: Look) -> Result<Owned, Unowned> {
        let answer = match (self.exchange, look.asked()) {
            (None, _) => Err(Unowned::Misconfigured),
            (Some(_), None) => Err(Unowned::NotListed),
            (Some(exchange), Some((code, installation))) => {
                exchange.owned(&code, installation).await
            }
        };
        self.told(&answer);
        answer
    }

    /// It begins none: the forge answers the person's asking, and not the program's own, whose limits the rest is of.
    fn rest(_: &Result<Owned, Unowned>, _: Time) -> Option<Rest> {
        None
    }

    /// Binds the installation where the forge says that its account is the person's, and ends the consent by what came of it, with the log's line of an installation that it bound; and else ends the consent by what the forge said. A consent whose code the forge did not take is owed the binding still, where it can be asked again before its code is worth nothing; and where it cannot, it ends as lost.
    async fn record(
        &self,
        unit: B::Unit,
        judging: &Judging,
        look: Look,
        tried: &KeptEffect,
        answer: &Result<Owned, Unowned>,
        at: Time,
    ) -> Result<(B::Unit, Option<(Look, KeptEffect)>), Failure> {
        let unowned = match answer {
            Ok(owned) => return Ok((self.bound(unit, judging, owned).await?, None)),
            Err(unowned) => *unowned,
        };
        let (outcome, rests) = match unowned {
            Unowned::NotTheirs | Unowned::NotListed => (ConsentOutcome::NotTheirs, None),
            Unowned::MembersUnread => (ConsentOutcome::MembersUnread, None),
            Unowned::Unverified => (ConsentOutcome::Unverified, None),
            Unowned::Lost | Unowned::Spent(_) => (ConsentOutcome::Lost, None),
            Unowned::Failed(Failed::Limited { until }) => (ConsentOutcome::Lost, Some(until)),
            Unowned::Misconfigured
            | Unowned::Failed(Failed::Refused | Failed::Unreachable | Failed::Unreadable) => {
                (ConsentOutcome::Lost, Some(at))
            }
        };
        let good_until = look.kept.plus_seconds(CODE_SECONDS);
        let again = rests.map(|rests| tried.failed(at, rests));
        if let Some(again) = again.filter(|again| again.due < good_until) {
            return Ok((unit, Some((look, again))));
        }
        Ok((self.ended(unit, outcome).await?, None))
    }

    /// It tells nothing: no card owes the binding, and a consent that fails ends with its code, long before an hour.
    fn tell(
        &self,
        unit: B::Unit,
        _: &Judging,
        _: &Look,
        _: &KeptEffect,
        _: Time,
    ) -> impl Future<Output = Result<B::Unit, Failure>> + Send {
        ready(Ok(unit))
    }
}
