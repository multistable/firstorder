// SPDX-License-Identifier: Apache-2.0
//! A database bound to one key, whose transactions each set it first.

use crate::{Database, Failure, Key, Transaction};

/// A database bound to one [`Key`] when it is made. It gives transactions alone, never a connection of its own, and each transaction's first statement sets the key as the setting [`Bound::SETTING`], for that transaction and no longer. A table's row rule compares its rows with that setting, so that, for a role that the rule binds (one that owns no table under it, is a member of no role that does, is no superuser and may not pass it by), a transaction of a bound database reaches the rows of its key alone, and one of a [`Database`], which is bound to none, reaches none of a table under such a rule, but where a policy of the table lets that role read across keys, as [`Across`](crate::Across) says. The table's owner, a member of its role and a superuser reach every row, bound or not, since the rule is not forced.
///
/// A clone is another handle on the same connections and the same key.
#[derive(Clone)]
pub struct Bound {
    /// The database, bound to none, whose connections and clock its transactions take.
    database: Database,
    /// The key that each of its transactions sets first.
    key: Key,
}

impl Bound {
    /// The setting that a bound database's transactions give their key, and that a table's row rule reads: `current_setting` answers the key in such a transaction, and, with its second argument true, the empty text or none outside one.
    pub const SETTING: &str = "firstorder.key";

    /// Returns `database` bound to `key`: its connections, and its clock, are `database`'s.
    #[must_use]
    pub const fn new(database: Database, key: Key) -> Self {
        Self { database, key }
    }

    /// Returns its key.
    #[must_use]
    pub const fn key(&self) -> &Key {
        &self.key
    }

    /// Returns whether `transaction` is bound to its key, by its first statement or by [`Transaction::bind_to`]: what a store built from it asks of a transaction that its caller began, before it writes or reads in it.
    #[must_use]
    pub fn binds(&self, transaction: &Transaction) -> bool {
        transaction.key() == Some(&self.key)
    }

    /// Returns another handle on the same connections and the same key, whose transactions each answer `micros` as their one time, as [`Database::fixed`] says.
    #[must_use]
    pub fn fixed(&self, micros: i64) -> Self {
        Self {
            database: self.database.fixed(micros),
            key: self.key.clone(),
        }
    }

    /// Begins a transaction, on a connection of its own until it ends, whose first statement sets the key for it alone: once it ends, kept or not, its connection holds no key, as Postgres reads an emptied setting. Its [`Transaction::key`] is the key.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of [`Database::begin`], or of the statement that sets the key.
    pub async fn begin(&self) -> Result<Transaction, Failure> {
        self.database
            .begin_for(Some(&self.key))
            .await?
            .bind_to(self.key.clone())
            .await
    }
}
