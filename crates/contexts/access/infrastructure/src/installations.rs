// SPDX-License-Identifier: Apache-2.0
//! What the binding of an installation (of an app) needs of the store, on Postgres, in a unit that is its organisation's: a consent, kept as the callers' database role, which writes its code and is granted no read of it; and the same consent locked, its installation bound, and its outcome kept in its code's place, as the platform's.

use access_domain::ConsentOutcome;
use access_ports::{
    App, Consent, ConsentCode, Failure, Installation, Installations, Installed, NewConsent, Route,
};
use jiff::Timestamp;
use pg::Transaction;
use uuid::Uuid;
use wire::access::ConsentId;
use wire::board::ActorId;

use crate::PostgresStore;
use crate::failures::{of, read};

/// The rank of a consent's lock among a unit's steps: after the grants' lock and before the tokens'. Its key is the consent's id.
const CONSENT: u16 = 650;

impl Installations for PostgresStore {
    async fn keep_consent(
        &self,
        mut unit: Transaction,
        consent: &NewConsent,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        let kept = unit.time().await.map_err(read)?;
        sqlx::query!(
            "INSERT INTO consents (org, id, member, app, installation, code, kept) VALUES (
                $1::text, $2, $3, $4, $5, $6,
                timestamptz 'epoch' + $7::bigint * interval '1 microsecond'
            )",
            key,
            consent.id.as_uuid(),
            consent.member.as_uuid(),
            consent.installation.app().word(),
            consent.installation.id(),
            consent.code.written(),
            kept
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok(unit)
    }

    async fn lock_consent(
        &self,
        mut unit: Transaction,
        id: ConsentId,
    ) -> Result<(Transaction, Consent), Failure> {
        let key = self.ours(&unit)?;
        // A unit that holds the lock reads the row again after any other: it waits for nobody
        // by it, so the order of the locks has nothing to say.
        if !held(&unit, id) {
            unit.take(CONSENT, id.as_uuid().as_bytes()).map_err(|_| {
                Failure::Misused("`lock_consent` came after a lock that comes after a consent's.")
            })?;
        }
        let row = sqlx::query_as!(
            Row,
            r#"SELECT member, app, installation, code,
                (extract(epoch FROM kept) * 1000000)::bigint AS "kept!",
                outcome, (extract(epoch FROM ended) * 1000000)::bigint AS ended
            FROM consents WHERE org = $1::text AND id = $2 FOR UPDATE"#,
            key,
            id.as_uuid()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(|| {
            Failure::Corrupt(format!("The store keeps no consent {id} of `{key}`'s."))
        })?;
        let consent = row.consent().ok_or_else(|| {
            Failure::Corrupt(format!(
                "What is kept of the consent {id} reads as neither one that waits nor one that has ended."
            ))
        })?;
        Ok((unit, consent))
    }

    async fn bind_installation(
        &self,
        mut unit: Transaction,
        id: ConsentId,
        installed: &Installed,
    ) -> Result<(Transaction, Route), Failure> {
        let key = self.ours(&unit)?;
        if !held(&unit, id) {
            return Err(Failure::Misused(
                "`bind_installation` came in a unit that has not locked the consent by `lock_consent`.",
            ));
        }
        // What is bound is what the consent's own row says, and nothing that a caller names. A
        // row that another unit is keeping is waited for, until that unit ends.
        let kept = sqlx::query!(
            "INSERT INTO routes (app, installation, organisation)
            SELECT app, installation, org FROM consents
            WHERE org = $1::text AND id = $2 AND outcome IS NULL
            ON CONFLICT (app, installation) DO NOTHING",
            key,
            id.as_uuid()
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if kept.rows_affected() == 0 {
            let route = standing(&mut unit, &key, id).await?;
            return Ok((unit, route));
        }
        let bound = unit.time().await.map_err(read)?;
        sqlx::query!(
            "INSERT INTO installations
                (org, app, installation, account, selection, member, bound)
            SELECT org, app, installation, $3::text, $4::text, member,
                timestamptz 'epoch' + $5::bigint * interval '1 microsecond'
            FROM consents WHERE org = $1::text AND id = $2",
            key,
            id.as_uuid(),
            installed.account,
            installed.selection.word(),
            bound
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok((unit, Route::New))
    }

    async fn end_consent(
        &self,
        mut unit: Transaction,
        id: ConsentId,
        outcome: ConsentOutcome,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        if !held(&unit, id) {
            return Err(Failure::Misused(
                "`end_consent` came in a unit that has not locked the consent by `lock_consent`.",
            ));
        }
        let at = unit.time().await.map_err(read)?;
        let ended = sqlx::query!(
            "UPDATE consents SET code = NULL, outcome = $3,
                ended = timestamptz 'epoch' + $4::bigint * interval '1 microsecond'
            WHERE org = $1::text AND id = $2 AND outcome IS NULL",
            key,
            id.as_uuid(),
            outcome.word(),
            at
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if ended.rows_affected() == 0 {
            return Err(Failure::Corrupt(format!(
                "The consent {id} has an outcome already, and was to be given another."
            )));
        }
        Ok(unit)
    }
}

/// Returns whether `unit` has locked the consent `id`.
fn held(unit: &Transaction, id: ConsentId) -> bool {
    unit.taken(CONSENT, id.as_uuid().as_bytes())
}

/// Returns whose the route is that stands for the installation of the consent `id`, of the organisation `key`, as far as `key` may know it: the database compares the two, so that no other organisation's id comes into the program. It is a statement after the one that met the route, so that it reads a route whose unit that one waited for.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the consent does not wait; and the failure of the statement.
async fn standing(unit: &mut Transaction, key: &str, id: ConsentId) -> Result<Route, Failure> {
    let ours = sqlx::query_scalar!(
        r#"SELECT routes.organisation = $1::text AS "ours!" FROM consents
        JOIN routes USING (app, installation)
        WHERE consents.org = $1::text AND consents.id = $2 AND consents.outcome IS NULL"#,
        key,
        id.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    match ours {
        Some(true) => Ok(Route::Ours),
        Some(false) => Ok(Route::Anothers),
        None => Err(Failure::Corrupt(format!(
            "The consent {id} has an outcome already, and its installation was to be bound by it."
        ))),
    }
}

/// A consent's row, as its reading finds it.
struct Row {
    /// The member who brought it back.
    member: Uuid,
    /// The word of the app.
    app: String,
    /// The app's service's own id for the installation.
    installation: String,
    /// The code, until there is an outcome.
    code: Option<String>,
    /// When it was kept, in microseconds since the Unix epoch.
    kept: i64,
    /// The outcome's word, once there is one.
    outcome: Option<String>,
    /// When it came, in microseconds since the Unix epoch.
    ended: Option<i64>,
}

impl Row {
    /// Returns the consent that the row says; none where it says both that it waits and that it has ended, or neither, which the table's check keeps out, or a value that does not read.
    fn consent(self) -> Option<Consent> {
        match (self.code, self.outcome, self.ended) {
            (Some(code), None, None) => Some(Consent::Waiting {
                member: ActorId::from_uuid(self.member),
                installation: Installation::numbered(
                    App::read(&self.app)?,
                    self.installation.parse().ok()?,
                ),
                code: ConsentCode::read(&code)?,
                kept: Timestamp::from_microsecond(self.kept).ok()?.into(),
            }),
            (None, Some(outcome), Some(ended)) => Some(Consent::Ended {
                outcome: ConsentOutcome::read(&outcome)?,
                at: Timestamp::from_microsecond(ended).ok()?.into(),
            }),
            (Some(_) | None, _, _) => None,
        }
    }
}
