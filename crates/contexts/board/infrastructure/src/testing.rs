// SPDX-License-Identifier: Apache-2.0
//! What the tests of the board's store, of the contexts above and of the host take of it, under the feature `testing`: an empty database of the board's shape, or of none, made by the test database of `firstorder-pg` with the board's two database roles and held to the port's suite, whose store runs as the migrations' role or as the callers' database role, and which either database role takes too; and the means to end a process of the tests in the middle of a unit ([`ended`]).
//!
//! The statements here are the tests' own, sent as text and not checked as the crate is built, as those of the store's own tests are.

mod ended;

use std::future::Future;
use std::process::Command;

use board_ports::suite::{ByHand, Stores};
use jiff::Timestamp;
use pg::{Bound, Failure as Postgres, Key, NotMade, TestDatabase, Timeouts, Transaction, Unmade};
use sqlx::AssertSqlSafe;
use wire::Time;
use wire::access::OrganisationId;

pub use self::ended::{Child, Held, Lock, Run, run};
use crate::{HISTORY, PostgresCell, PostgresStore, migrate};

/// A line kept by hand about the card `$2`, or about the organisation where `$2` is null, of the kind `$3` in its shape `$4`, in the organisation `$1`: it moves the organisation's head, or makes its row at 1, and the card's revision, and says the card's board, as the store's append does; a line about the organisation names no card, no revision and no board.
const LINE: &str = "WITH head AS (INSERT INTO head AS kept (org, seq) VALUES ($1, 1)
        ON CONFLICT (org) DO UPDATE SET seq = kept.seq + 1 RETURNING seq),
    card AS (UPDATE cards SET revision = revision + 1 WHERE org = $1 AND id = $2::uuid
        RETURNING id, revision, board)
    INSERT INTO events (org, seq, card, revision, board, at, actor, via, kind, v, body, policy, cause)
    SELECT $1, head.seq, card.id, card.revision, card.board, now(),
        coalesce(card.id, '00000000-0000-0000-0000-000000000000'), 'engine', $3, $4, '{}', 1, NULL
    FROM head LEFT JOIN card ON true
    WHERE $2::uuid IS NULL OR card.id IS NOT NULL";

/// An empty database of its own on the tests' server, brought to the board's shape or, made [`Empty::unshaped`], to none, with the store on it, which runs as the migrations' role or as the callers' database role.
pub struct Empty {
    /// The database.
    test: TestDatabase,
    /// The database as the database role that the store runs as takes it.
    served: pg::Database,
    /// The database as the database role that the cell's side of the store runs as takes it.
    across: pg::Database,
}

/// Which database role a store runs as: the callers', which a row rule binds, or the migrations' role, the test database's owner, which no row rule binds. A clause that holds organisations apart runs as each, as access's do: as the first, it holds that the grants serve the store's calls and that the rule keeps the rows apart; as the second, that the store's own statements do, which name their organisation, since there no rule does.
#[derive(Clone, Copy, Debug)]
pub enum DatabaseRole {
    /// The callers', which serves every caller but the platform, and keeps and reads all that the clauses of organisations kept apart keep and read; a clause that keeps a line of the engine's kinds is refused it. The platform's keeps no card or policy, and so runs no clause that makes one; it runs the cell's side beside such a store, which reads every organisation's head by the row rule's read across organisations.
    Callers,
    /// The migrations' role, the test database's owner, as which the cell's side runs too.
    Migrations,
}

impl Empty {
    /// Makes an empty database on the tests' server, and runs the board's migrations on it as the migrations' role, told the board's two database roles; the store runs as the migrations' role.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create() -> Result<Self, Unmade<board_ports::Failure>> {
        Self::create_as(DatabaseRole::Migrations).await
    }

    /// Makes an empty database on the tests' server, and runs the board's migrations on it as the migrations' role, told the board's two database roles; the store runs as `role`, its units, those of the store of another organisation and those bound to none alike, and the cell's side as [`DatabaseRole`] says.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    ///
    /// # Panics
    ///
    /// Never: the test database is made with both of the board's database roles.
    #[expect(
        clippy::expect_used,
        reason = "the test database is made with the board's two database roles, so it gives the database as each"
    )]
    pub async fn create_as(role: DatabaseRole) -> Result<Self, Unmade<board_ports::Failure>> {
        let mut empty = Self::unshaped(TestDatabase::TIMEOUTS)
            .await
            .map_err(Unmade::Server)?;
        migrate(empty.database(), TestDatabase::ROLES)
            .await
            .map_err(Unmade::Shape)?;
        if let DatabaseRole::Callers = role {
            let taken = |role| {
                empty
                    .as_role(role)
                    .expect("The test database is made with the board's two database roles.")
            };
            let roles = TestDatabase::ROLES;
            (empty.served, empty.across) = (taken(roles.callers), taken(roles.platform));
        }
        Ok(empty)
    }

    /// Makes an empty database on the tests' server, with the board's two database roles, whose units wait for a lock and sit idle as `timeouts` say, and runs none of the board's migrations on it. The test database makes the roles before it is handed out, so that a migration's grant to them comes after them.
    ///
    /// # Errors
    ///
    /// Where the tests' server is not named or fails, as the sentence of `firstorder-pg` says.
    pub async fn unshaped(timeouts: Timeouts) -> Result<Self, NotMade> {
        let roles = TestDatabase::ROLES;
        let test = TestDatabase::create_with(timeouts, &[roles.callers, roles.platform]).await?;
        let (served, across) = (test.database().clone(), test.database().clone());
        Ok(Self {
            test,
            served,
            across,
        })
    }

    /// Returns the database, for what only Postgres shows.
    #[must_use]
    pub const fn database(&self) -> &pg::Database {
        self.test.database()
    }

    /// Returns the database bound to the tests' key, as the store is built from it, as the database role that the store runs as: for a store whose units take a time that the test fixes.
    #[must_use]
    pub fn bound(&self) -> Bound {
        bound_on(self.served.clone(), TestDatabase::key())
    }

    /// Returns the store on the database, whose units read the server's clock.
    #[must_use]
    pub fn store(&self) -> PostgresStore {
        PostgresStore::new(self.bound())
    }

    /// Returns the database as the database role `role` takes it, bound to no organisation, as [`TestDatabase::as_role`] does: none where the database was not made with that role, as one of the board's two, which `TestDatabase::ROLES` names.
    #[must_use]
    pub fn as_role(&self, role: &str) -> Option<pg::Database> {
        self.test.as_role(role)
    }

    /// Gives `command` the database's whole address as the variable `variable` of the program's environment, as [`TestDatabase::hand_to`] does, so that a program that a test starts opens it.
    pub fn hand_to(&self, command: &mut Command, variable: &str) {
        self.test.hand_to(command, variable);
    }

    /// Runs `statements`, the test's own, in one transaction, and keeps it, as [`TestDatabase::kept`] does: what a test writes by hand that no unit of the store writes.
    ///
    /// # Errors
    ///
    /// The server's failure, where a statement failed or the transaction was not kept.
    pub async fn kept(&self, statements: &'static str) -> Result<(), Postgres> {
        self.test.kept(statements).await
    }

    /// Returns the names of the database's tables, in order, as [`TestDatabase::tables`] reads them.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn tables(&self) -> Result<Vec<String>, Postgres> {
        self.test.tables().await
    }

    /// Begins a transaction that holds the lock that a run of the board's migrations takes first, as [`TestDatabase::hold`] takes it, until the transaction ends.
    ///
    /// # Errors
    ///
    /// The server's failure, [`Postgres::Busy`] among them where another session holds the lock past the unit's wait.
    pub async fn hold_migrations(&self) -> Result<pg::Transaction, Postgres> {
        self.test.hold(HISTORY).await
    }

    /// Returns the version of each of the board's migrations that the database's history holds, in order, as [`TestDatabase::versions`] reads them.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn versions(&self) -> Result<Vec<i64>, Postgres> {
        self.test.versions(HISTORY).await
    }

    /// Keeps in the database's history a migration one past the last that it holds, as a newer release that ran one would.
    ///
    /// # Errors
    ///
    /// The server's failure, as where the database keeps no history of the board's.
    pub async fn keep_a_later_migration(&self) -> Result<(), Postgres> {
        self.changed_history(format!(
            "INSERT INTO {HISTORY} (version, description, success, checksum, execution_time)
            SELECT max(version) + 1, 'a later one', true, '\\x00', 0 FROM {HISTORY}"
        ))
        .await
    }

    /// Takes the migration `version` out of the database's history, as an older release that had not run it would have left it.
    ///
    /// # Errors
    ///
    /// The server's failure, as where the database keeps no history of the board's.
    pub async fn take_out_the_migration(&self, version: i64) -> Result<(), Postgres> {
        self.changed_history(format!("DELETE FROM {HISTORY} WHERE version = {version}"))
            .await
    }

    /// Runs `statement`, which changes the board's history, as the migrations' role, in a transaction of its own, and keeps it.
    async fn changed_history(&self, statement: String) -> Result<(), Postgres> {
        let mut transaction = self.test.database().begin().await?;
        sqlx::raw_sql(AssertSqlSafe(statement))
            .execute(transaction.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        transaction.finish().await
    }

    /// Drops the database from the server.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not drop it.
    pub async fn remove(self) -> Result<(), Postgres> {
        self.test.remove().await
    }

    /// Begins a transaction that passes the tables' references, since a write by hand stands for what a store that lost a row would hold.
    async fn by_hand(&self) -> Result<pg::Transaction, Postgres> {
        let mut transaction = self.test.database().begin().await?;
        // Only this setting lets a test's database hold a row that breaks a reference, as one that lost a row does. It ends with the transaction, and is not the organisation's.
        // ast-grep-ignore: ORG-003
        sqlx::raw_sql("SET LOCAL session_replication_role = replica")
            .execute(transaction.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        Ok(transaction)
    }

    /// Writes `row` in a transaction that passes the tables' references, as [`Empty::by_hand`] begins it, and keeps it.
    async fn written(&self, row: ByHand) -> Result<(), Postgres> {
        let mut transaction = self.by_hand().await?;
        let connection = transaction.connection();
        // Each row is the organisation's that the store's database is bound to, its first parameter.
        let org = TestDatabase::key().as_str().to_owned();
        let of = |sql| sqlx::query(sql).bind(org.clone());
        match row {
            ByHand::Head(seq) => of("INSERT INTO head (org, seq) VALUES ($1, $2)
                ON CONFLICT (org) DO UPDATE SET seq = EXCLUDED.seq")
            .bind(bigint(seq))
            .execute(connection),
            ByHand::NextNumber(board, next) => {
                of("UPDATE boards SET next_number = $3 WHERE org = $1 AND id = $2")
                    .bind(board.to_string())
                    .bind(bigint(next))
                    .execute(connection)
            }
            ByHand::Revision(card, revision) => {
                of("UPDATE cards SET revision = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(bigint(revision))
                    .execute(connection)
            }
            ByHand::Board(card, board) => {
                of("UPDATE cards SET board = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(board.to_string())
                    .execute(connection)
            }
            ByHand::Number(card, number) => {
                of("UPDATE cards SET number = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(bigint(number))
                    .execute(connection)
            }
            ByHand::Locator(card, locator) => {
                of("UPDATE links SET locator = $3 WHERE org = $1 AND card = $2::uuid")
                    .bind(card.to_string())
                    .bind(locator)
                    .execute(connection)
            }
            ByHand::Unlinked(card) => of("DELETE FROM links WHERE org = $1 AND card = $2::uuid")
                .bind(card.to_string())
                .execute(connection),
            ByHand::Unkept(card) => of(
                "WITH unlinked AS (DELETE FROM links WHERE org = $1 AND card = $2::uuid)
                DELETE FROM cards WHERE org = $1 AND id = $2::uuid",
            )
            .bind(card.to_string())
            .execute(connection),
            ByHand::Kept {
                actor,
                key,
                card,
                command,
                receipt,
            } => of(
                "INSERT INTO keys (org, actor, key, card, command, receipt, at)
                VALUES ($1, $2::uuid, $3, $4::uuid, $5, $6, now())",
            )
            .bind(actor.to_string())
            .bind(key.as_str().to_owned())
            .bind(card.to_string())
            .bind(command)
            .bind(receipt)
            .execute(connection),
            ByHand::Line { card, kind, v } => of(LINE)
                .bind(card.map(|card| card.to_string()))
                .bind(kind)
                .bind(i32::from(v.get()))
                .execute(connection),
        }
        .await
        .map_err(|error| Postgres::of(&error))?;
        transaction.finish().await
    }
}

/// What the port's suite asks of the store's tests, on the empty database. A clause has no failure of its own to give, so where the server fails, the clause fails where it stands.
#[expect(
    clippy::expect_used,
    reason = "a clause of the suite fails where the server under it fails, as a test does"
)]
impl Stores for Empty {
    type Store<'a> = PostgresStore;
    type Cell = PostgresCell;

    fn store(&self) -> PostgresStore {
        Empty::store(self)
    }

    /// Returns the store of the organisation `id` on the database, as the database role that the store runs as takes it, bound to `id` by its id as its key, as `store_on` binds it.
    fn store_of(&self, id: &OrganisationId) -> PostgresStore {
        store_on(self.served.clone(), key_of(id))
    }

    /// Returns the cell's side on the database, as the database role that it runs as takes it, bound to no organisation.
    fn cell(&self) -> PostgresCell {
        PostgresCell::new(self.across.clone())
    }

    /// Begins a unit on the database, as the database role that the store runs as takes it, bound to no organisation.
    async fn unbound(&self) -> Transaction {
        self.served
            .begin()
            .await
            .expect("The server did not begin a unit bound to none.")
    }

    fn fixed(&self, at: Time) -> PostgresStore {
        fixed_on(&self.bound(), at)
    }

    /// Returns the store of the organisation `id`, bound as `store_of` binds it, its clock fixed at `at`.
    fn fixed_of(&self, id: &OrganisationId, at: Time) -> PostgresStore {
        fixed_on(&bound_to(self.served.clone(), id), at)
    }

    fn both<A: Future, B: Future>(
        &self,
        first: A,
        second: B,
    ) -> impl Future<Output = (A::Output, B::Output)> {
        TestDatabase::both(first, second)
    }

    fn waiting(&self) -> impl Future<Output = ()> {
        self.test.waiting()
    }

    /// Writes `row` in a transaction that passes the tables' references, as [`Empty::by_hand`] begins it.
    async fn write_by_hand(&self, row: ByHand) {
        self.written(row)
            .await
            .expect("The server did not keep the row written by hand.");
    }
}

/// Returns the store on `database`, bound to `key`, as [`bound_on`] binds it.
fn store_on(database: pg::Database, key: Key) -> PostgresStore {
    PostgresStore::new(bound_on(database, key))
}

/// Returns the store on `bound`, whose units each take `at`, to the microsecond, as their time.
fn fixed_on(bound: &Bound, at: Time) -> PostgresStore {
    PostgresStore::new(bound.fixed(Timestamp::from(at).as_microsecond()))
}

/// Returns `database` bound to `key`: the one place where the board's tests bind a database themselves. The test database of `firstorder-pg` binds the database that it made, to its own key alone, which [`Empty::store`] takes; and the map lets no crate of the board name access's, whose `bound` binds an organisation's database for the program. So the store of another organisation, a child's store on the database that its parent made, and the database as a database role takes it, bound to an organisation, are bound here.
fn bound_on(database: pg::Database, key: Key) -> Bound {
    Bound::new(database, key)
}

/// Returns `database` bound to the organisation `id`, as the store of that organisation is built from it: for the database as a database role takes it, which [`Empty::as_role`] returns.
#[must_use]
pub fn bound_to(database: pg::Database, id: &OrganisationId) -> Bound {
    bound_on(database, key_of(id))
}

/// Returns the key of the organisation `id`, as the store of that organisation is bound to it.
#[expect(
    clippy::expect_used,
    reason = "every organisation's id is a key, and a test fails where one is not"
)]
fn key_of(id: &OrganisationId) -> Key {
    Key::read(id.as_str()).expect("An organisation's id is a key.")
}

/// Returns `number` as a column of Postgres's `bigint` holds it: a number that a clause writes by hand and that no such column holds fails the clause where it stands.
#[expect(
    clippy::expect_used,
    reason = "a clause of the suite that writes a number past the column's bound fails, as a test does"
)]
fn bigint(number: u64) -> i64 {
    i64::try_from(number).expect("A number written by hand fits a column of Postgres's bigint.")
}
