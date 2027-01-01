// SPDX-License-Identifier: Apache-2.0
//! What signing in needs of the store, on Postgres, in a unit that is its organisation's: the unit's time; whether the organisation is there; whom an identity and an address are, and one member by their actor, each with where their binding stands; and an invitation or a binding, kept in the one row that a member has of either. The statements of a request to sign in, and those of a browser's sign-in, are in files of their own.

mod requests;

use access_domain::Email;
use access_domain::sign_in::{
    Binding, Digest, Identity, Invitation, Issuer, Member, Request, SignIn, Subject,
};
use access_ports::{Failure, SignIns, Store, Taken};
use jiff::Timestamp;
use pg::Transaction;
use wire::Time;
use wire::board::ActorId;
use wire::policy;

use crate::failures::{of, read};
use crate::store::was_removed;
use crate::{PostgresStore, browsers, tokens};

impl SignIns for PostgresStore {
    async fn now(&self, mut unit: Transaction) -> Result<(Transaction, Time), Failure> {
        self.ours(&unit)?;
        let now = unit.time().await.map_err(read)?;
        let now = Timestamp::from_microsecond(now).map_err(|_| {
            Failure::Corrupt("The unit's clock reads past what a time holds.".to_owned())
        })?;
        Ok((unit, now.into()))
    }

    async fn organisation_is_there(
        &self,
        mut unit: Transaction,
    ) -> Result<(Transaction, bool), Failure> {
        let key = self.ours(&unit)?;
        let is_there = was_removed(&mut unit, &key).await? == Some(false);
        Ok((unit, is_there))
    }

    async fn signing_in(
        &self,
        mut unit: Transaction,
        identity: &Identity,
        address: Option<&Email>,
    ) -> Result<(Transaction, Vec<Member>), Failure> {
        let key = self.ours(&unit)?;
        if !tokens::held(&unit) {
            return Err(Failure::Misused(
                "`signing_in` came in a unit that has not locked the tokens by `lock_tokens`.",
            ));
        }
        // Each half is one look by a key of its own: the identity's in the bindings, and the
        // address's in the actors.
        let actors = sqlx::query_scalar!(
            "SELECT actor FROM members WHERE org = $1::text AND actor IN (
                SELECT member FROM member_bindings
                WHERE org = $1::text AND issuer = $2 AND subject = $3
                UNION SELECT id FROM actors WHERE org = $1::text AND email = $4
            ) ORDER BY actor",
            key,
            identity.issuer.as_str(),
            identity.subject.as_str(),
            address.map(Email::as_str)
        )
        .fetch_all(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let mut found = Vec::new();
        for actor in actors {
            found.extend(member(&mut unit, &key, ActorId::from_uuid(actor)).await?);
        }
        Ok((unit, found))
    }

    async fn of_member(
        &self,
        mut unit: Transaction,
        actor: ActorId,
    ) -> Result<(Transaction, Option<Member>), Failure> {
        let key = self.ours(&unit)?;
        if !tokens::held(&unit) {
            return Err(Failure::Misused(
                "`of_member` came in a unit that has not locked the tokens by `lock_tokens`.",
            ));
        }
        let found = member(&mut unit, &key, actor).await?;
        Ok((unit, found))
    }

    async fn keep_binding(
        &self,
        mut unit: Transaction,
        member: ActorId,
        binding: &Binding,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        if !tokens::held(&unit) {
            return Err(Failure::Misused(
                "`keep_binding` came in a unit that has not locked the tokens by `lock_tokens`.",
            ));
        }
        let (identity, invitation) = match binding {
            Binding::Bound(identity) => (Some(identity), None),
            Binding::Invited(invitation) => (None, Some(invitation)),
            Binding::Uninvited => {
                return Err(Failure::Misused(
                    "`keep_binding` came with neither an invitation nor a binding: what is kept of a member is replaced, and never taken away.",
                ));
            }
        };
        tokens::of_kind(&mut unit, &key, member, "person", "A binding").await?;
        let since = unit.time().await.map_err(read)?;
        // One statement writes all that the row says, so that whichever of the two is kept
        // ends the other.
        sqlx::query!(
            "INSERT INTO member_bindings (org, member, issuer, subject, code, ends, since) VALUES (
                $1::text, $2, $3, $4, $5,
                timestamptz 'epoch' + $6::bigint * interval '1 microsecond',
                timestamptz 'epoch' + $7::bigint * interval '1 microsecond'
            )
            ON CONFLICT (org, member) DO UPDATE SET
                issuer = EXCLUDED.issuer, subject = EXCLUDED.subject,
                code = EXCLUDED.code, ends = EXCLUDED.ends, since = EXCLUDED.since",
            key,
            member.as_uuid(),
            identity.map(|identity| identity.issuer.as_str()),
            identity.map(|identity| identity.subject.as_str()),
            invitation.map(|invitation| invitation.code.bytes().as_slice()),
            invitation.map(|invitation| Timestamp::from(invitation.ends).as_microsecond()),
            since
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok(unit)
    }

    async fn keep_request(
        &self,
        mut unit: Transaction,
        request: &Request,
    ) -> Result<(Transaction, bool), Failure> {
        let key = self.ours(&unit)?;
        if !self.is_of(&request.organisation) {
            return Err(Failure::Misused(
                "`keep_request` came with a request to sign in to another organisation than the store's.",
            ));
        }
        requests::take_ended(&mut unit, &key).await?;
        let kept = requests::keep(&mut unit, &key, request).await?;
        Ok((unit, kept))
    }

    async fn take_request(
        &self,
        mut unit: Transaction,
        state: Digest,
        secret: Option<Digest>,
    ) -> Result<(Transaction, Option<Taken>), Failure> {
        let key = self.ours(&unit)?;
        let taken = requests::take(&mut unit, &key, state, secret).await?;
        Ok((unit, taken))
    }

    async fn keep_sign_in(
        &self,
        mut unit: Transaction,
        sign_in: &SignIn,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        if !tokens::held(&unit) {
            return Err(Failure::Misused(
                "`keep_sign_in` came in a unit that has not locked the tokens by `lock_tokens`.",
            ));
        }
        browsers::keep(&mut unit, &key, sign_in).await?;
        Ok(unit)
    }

    async fn sign_in(&self, secret: Digest) -> Result<Option<ActorId>, Failure> {
        let (mut reading, key) = self.reading().await?;
        // The use first: a sign-in that is live then is found, and one that has ended by then
        // is neither renewed nor found.
        browsers::renew(&mut reading, &key, secret).await?;
        let found = browsers::found(&mut reading, &key, secret).await?;
        reading.finish().await.map_err(read)?;
        Ok(found)
    }

    async fn end_sign_in(
        &self,
        mut unit: Transaction,
        secret: Digest,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        browsers::end(&mut unit, &key, secret).await?;
        Ok(unit)
    }

    async fn end_sign_ins(
        &self,
        mut unit: Transaction,
        member: ActorId,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        if !tokens::held(&unit) {
            return Err(Failure::Misused(
                "`end_sign_ins` came in a unit that has not locked the tokens by `lock_tokens`.",
            ));
        }
        browsers::end_each(&mut unit, &key, member).await?;
        Ok(unit)
    }
}

/// Returns the member of the organisation `key` who is `actor`, as `unit`, which has locked the tokens, reads them; none where that actor is no member, or the organisation was removed.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a row does not read; and the failure of a statement.
async fn member(
    unit: &mut Transaction,
    key: &str,
    actor: ActorId,
) -> Result<Option<Member>, Failure> {
    let address = sqlx::query_scalar!(
        "SELECT actors.email FROM members
        JOIN actors ON actors.org = members.org AND actors.id = members.actor
        JOIN organisations ON organisations.id = members.org
        WHERE members.org = $1::text AND members.actor = $2 AND organisations.removed IS NULL",
        key,
        actor.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(address) = address else {
        return Ok(None);
    };
    let address = address
        .and_then(|address| address.parse::<policy::Email>().ok())
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "The member {actor} has no address that reads: a member is a person."
            ))
        })?;
    // A second statement, which reads the row as it was at the first: it is written under the
    // tokens' lock alone, which `unit` holds.
    let row = sqlx::query_as!(
        Row,
        "SELECT issuer, subject, code, (extract(epoch FROM ends) * 1000000)::bigint AS ends
        FROM member_bindings WHERE org = $1::text AND member = $2",
        key,
        actor.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let binding = match row {
        None => Binding::Uninvited,
        Some(row) => row.binding().ok_or_else(|| {
            Failure::Corrupt(format!(
                "What is kept of the member {actor} reads as neither an invitation nor a binding."
            ))
        })?,
    };
    Ok(Some(Member {
        actor,
        address: Email::read(&address),
        binding,
    }))
}

/// A member's row, as its reading finds it.
struct Row {
    /// The issuer of the identity that they are bound to, where they are.
    issuer: Option<String>,
    /// Its subject for them, where they are bound.
    subject: Option<String>,
    /// The digest of the code of their invitation, where they are invited.
    code: Option<Vec<u8>>,
    /// When that invitation ends, in microseconds since the Unix epoch.
    ends: Option<i64>,
}

impl Row {
    /// Returns the invitation or the binding that the row says; none where it says both, neither or a part of one, which the table's check keeps out, or a value that does not read.
    fn binding(self) -> Option<Binding> {
        match (self.issuer, self.subject, self.code, self.ends) {
            (Some(issuer), Some(subject), None, None) => Some(Binding::Bound(Identity {
                issuer: Issuer::read(&issuer).ok()?,
                subject: Subject::read(&subject).ok()?,
            })),
            (None, None, Some(code), Some(ends)) => Some(Binding::Invited(Invitation {
                code: Digest::kept(code.try_into().ok()?),
                ends: Timestamp::from_microsecond(ends).ok()?.into(),
            })),
            (Some(_) | None, _, _, _) => None,
        }
    }
}
