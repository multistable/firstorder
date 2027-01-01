// SPDX-License-Identifier: Apache-2.0
//! What a caller who asks who they are is told by the store, on Postgres, outside any unit: the address of the actor whose their token or their browser's sign-in is, found by that actor's id alone, and when the one that they showed ends.

use access_domain::Hash;
use access_domain::sign_in::{Digest, SignIn};
use access_ports::{CallerFacts, Callers, Failure};
use jiff::Timestamp;
use wire::policy::Email;

use crate::PostgresStore;
use crate::failures::{of, read};

impl Callers for PostgresStore {
    async fn of_token(&self, hash: &Hash) -> Result<Option<CallerFacts>, Failure> {
        let (mut reading, key) = self.reading().await?;
        let row = sqlx::query_as!(
            Row,
            r#"SELECT actors.email, (extract(epoch FROM tokens.ends) * 1000000)::bigint AS "ends!"
            FROM tokens
            JOIN actors ON actors.org = tokens.org AND actors.id = tokens.actor
            WHERE tokens.org = $1::text AND tokens.hash = $2"#,
            key,
            &hash.bytes()[..]
        )
        .fetch_optional(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        reading.finish().await.map_err(read)?;
        row.map(Row::facts).transpose()
    }

    async fn of_sign_in(&self, secret: Digest) -> Result<Option<CallerFacts>, Failure> {
        let (mut reading, key) = self.reading().await?;
        let row = sqlx::query_as!(
            Row,
            r#"SELECT actors.email, (extract(epoch FROM LEAST(
                sign_ins.used + $3::bigint * interval '1 second',
                sign_ins.made + $4::bigint * interval '1 second'
            )) * 1000000)::bigint AS "ends!"
            FROM sign_ins
            JOIN actors ON actors.org = sign_ins.org AND actors.id = sign_ins.member
            WHERE sign_ins.org = $1::text AND sign_ins.secret = $2"#,
            key,
            secret.bytes().as_slice(),
            i64::from(SignIn::LASTS_UNUSED),
            i64::from(SignIn::LASTS)
        )
        .fetch_optional(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        reading.finish().await.map_err(read)?;
        row.map(Row::facts).transpose()
    }
}

/// What the store keeps of a caller, as the reading of a token or of a sign-in finds it beside its actor.
struct Row {
    /// The actor's address, where they have one.
    email: Option<String>,
    /// When the token or the sign-in ends, in microseconds since the Unix epoch.
    ends: i64,
}

impl Row {
    /// Returns what the row says.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where its address or its time does not read, by a sentence that says neither.
    fn facts(self) -> Result<CallerFacts, Failure> {
        let address = self.email.map(|address| {
            let read = Email::try_from(address);
            read.map_err(|_| Failure::Corrupt("A caller's own address does not read.".to_owned()))
        });
        let ends = Timestamp::from_microsecond(self.ends).map_err(|_| {
            Failure::Corrupt("A caller's credential ends past what a time holds.".to_owned())
        })?;
        Ok(CallerFacts {
            address: address.transpose()?,
            ends: ends.into(),
        })
    }
}
