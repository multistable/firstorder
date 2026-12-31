// SPDX-License-Identifier: Apache-2.0
//! What the making of an automation needs of the store, on Postgres, in a unit that is its organisation's: its actor and its row, kept as the migrations' database role, which alone may write either.

use access_ports::{Automation, Automations, Failure};
use pg::Transaction;
use wire::board::ActorId;
use wire::object::Id;

use crate::failures::of;
use crate::store::was_removed;
use crate::{PostgresStore, tokens};

impl Automations for PostgresStore {
    async fn automation(
        &self,
        mut unit: Transaction,
        id: &Id,
        actor: ActorId,
    ) -> Result<(Transaction, Automation), Failure> {
        let key = self.ours(&unit)?;
        if !tokens::held(&unit) {
            return Err(Failure::Misused(
                "`automation` came in a unit that has not locked the tokens by `lock_tokens`.",
            ));
        }
        if was_removed(&mut unit, &key).await? != Some(false) {
            return Ok((unit, Automation::NoOrganisation));
        }
        let kept = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                SELECT FROM automations WHERE org = $1::text AND id = $2
            ) AS "kept!""#,
            key,
            id.as_str()
        )
        .fetch_one(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if kept {
            return Ok((unit, Automation::Kept));
        }
        sqlx::query!(
            "INSERT INTO actors (org, id, kind) VALUES ($1::text, $2, 'automation')",
            key,
            actor.as_uuid()
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        sqlx::query!(
            "INSERT INTO automations (org, id, actor) VALUES ($1::text, $2, $3)",
            key,
            id.as_str(),
            actor.as_uuid()
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok((unit, Automation::New))
    }
}
