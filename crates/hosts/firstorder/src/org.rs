// SPDX-License-Identifier: Apache-2.0
//! What `migrate`, `org create` and `org list` work on a database with: the migrations of each context, the one act that makes an organisation whole, and access's list of the organisations. Each opens the database as the database role that its address names, the migrations', which owns the tables and which no row rule binds.

use access_application::{Founders, NewOrganisation};
use board_application::{MadeWhole, Making};
use cli::{Asked, Granted, MIGRATE, ORG_CREATE, ORG_LIST, Operate, Refused};
use flow_application::Failure;
use pg::{Address, Database, DatabaseRoles, Timeouts};
use serde_json::Value;
use wire::Code;
use wire::access::{Migrated, OrgCreated, OrganisationId, Organisations};

use crate::machine::{drawn, runtime};
use crate::refusals::{unflowed, unkept, unopened, unstored};
use crate::tables;

/// Those who run the program, with what its composition gives their commands.
pub(crate) struct Operator {
    /// What every connection to the database is set to: a lock waited for, and a transaction left idle, at most.
    pub(crate) timeouts: Timeouts,
}

impl Operator {
    /// Does `done` on the database whose address is `database`, opened for `command`, in a runtime of its own.
    ///
    /// # Errors
    ///
    /// `bug` where the runtime does not start, or the address, which the command line read, does not read again; what [`unopened`] reads of a failure to open the database; and what `done` refuses.
    fn on<R>(
        &self,
        database: &str,
        command: &str,
        done: impl AsyncFnOnce(Database, &Address) -> Result<R, Box<Refused>>,
    ) -> Result<R, Box<Refused>> {
        runtime(tokio::runtime::Builder::new_current_thread())?.block_on(async {
            let address = crate::database::address(database)?;
            let database = Database::open(&address, self.timeouts)
                .await
                .map_err(|failure| unopened(&failure, &address, command))?;
            done(database, &address).await
        })
    }
}

impl Operate for Operator {
    fn migrate(
        &self,
        database: &str,
        granted: Granted<'_>,
        asked: &[Asked],
    ) -> Result<Migrated, Box<Refused>> {
        let command = MIGRATE.words;
        let roles = DatabaseRoles {
            callers: granted.callers,
            platform: granted.platform,
        };
        self.on(database, command, async |database, address| {
            tables::migrated(&database, roles, address, command).await?;
            let mut migrated = Migrated::default();
            for asked in asked {
                match made(&database, asked, address, command).await? {
                    MadeWhole::New(made) => migrated.made.push(made.organisation),
                    MadeWhole::Kept => migrated.kept.push(asked.id.clone()),
                    MadeWhole::Removed => {
                        let fix = "Take the organisation out of the file of `--organisations`, or list it there by another id; then run `migrate` again.";
                        return Err(taken(&asked.id, REMOVED, fix, address));
                    }
                    MadeWhole::PolicyKept => {
                        let fix = "Take the organisation out of the file of `--organisations`, and run `migrate` again; `serve`, given a policy that names an owner, makes that organisation as it starts.";
                        return Err(taken(&asked.id, HOLDS_A_POLICY, fix, address));
                    }
                }
            }
            Ok(migrated)
        })
    }

    fn create(&self, database: &str, asked: &Asked) -> Result<OrgCreated, Box<Refused>> {
        let command = ORG_CREATE.words;
        self.on(database, command, async |database, address| {
            tables::fitting(&database, address, command).await?;
            let another = "Make the organisation under another id; `org list` lists those that the database keeps.";
            let (why, fix) = match made(&database, asked, address, command).await? {
                MadeWhole::New(made) => return Ok(made),
                MadeWhole::Kept => (KEPT, another),
                MadeWhole::Removed => (REMOVED, another),
                MadeWhole::PolicyKept => (
                    HOLDS_A_POLICY,
                    "Run `serve` with a policy that names an owner, which makes that organisation as it starts; or make one under another id.",
                ),
            };
            Err(taken(&asked.id, why, fix, address))
        })
    }

    fn list(
        &self,
        database: &str,
        after: Option<&OrganisationId>,
    ) -> Result<Organisations, Box<Refused>> {
        let command = ORG_LIST.words;
        self.on(database, command, async |database, address| {
            tables::fitting(&database, address, command).await?;
            // One more than an answer holds, which says whether any is left after it.
            let limit = i64::try_from(Organisations::MOST).map_or(i64::MAX, |most| most + 1);
            let kept = access_infrastructure::organisations(&database, after, limit)
                .await
                .map_err(|failure| {
                    unkept(failure, address, "The organisations' reading", command)
                })?;
            Ok(Organisations::of(kept))
        })
    }
}

/// Makes the organisation `asked` on `database`, which `address` names, whole and in one unit, by the flow's act, for `command`: the platform's actor, its first admin where access keeps none, and the admin's grant, each with an id drawn at random.
///
/// # Errors
///
/// `busy` where a lock or a connection was not given in time, or where another writer kept the organisation's first policy first; `away` where the database is not reached, or went as the unit was being kept, which leaves it unknown whether the organisation was made, and the same command again says; `bug` where randomness is not given, or a store fails otherwise.
pub(crate) async fn made(
    database: &Database,
    asked: &Asked,
    address: &Address,
    command: &str,
) -> Result<MadeWhole<OrgCreated>, Box<Refused>> {
    let doing = "The organisation's making";
    let making = Making {
        organisation: asked.id.clone(),
        new: NewOrganisation::new(&asked.admin),
        ids: Founders {
            platform: drawn()?,
            first: drawn()?,
        },
        grant: drawn()?,
    };
    let bound = access_infrastructure::bound(database.clone(), &asked.id);
    let unit = access_infrastructure::begin(database)
        .await
        .map_err(|failure| unkept(failure, address, doing, command))?;
    flow_application::make_organisation(
        &board_infrastructure::PostgresStore::new(bound.clone()),
        &access_infrastructure::PostgresStore::new(bound.clone()),
        &flow_infrastructure::PostgresStore::new(bound),
        unit,
        &making,
    )
    .await
    .map_err(|failure| match failure {
        Failure::Board(failure) => unstored(failure, address, doing, command),
        Failure::Flow(failure) => unflowed(failure, address, doing, command),
        Failure::HeadBusy
        | Failure::NoSuchCard(_)
        | Failure::Refused(_)
        | Failure::NoActor
        | Failure::Panicked => Refused::bug(&format!(
            "{doing} on the database at `{address}` did not run: it acts on no card, and failed as `{}`.",
            failure.code()
        )),
    })
}

/// What is said of an organisation whose id the database keeps already.
pub(crate) const KEPT: &str = "is there already";

/// What is said of an organisation that was removed.
pub(crate) const REMOVED: &str = "was removed, and its id is never given again";

/// What is said of an organisation that is not there, whose id holds a policy that a run of `serve` kept.
pub(crate) const HOLDS_A_POLICY: &str = "is not made: its id already holds a policy";

/// The refusal `already_exists` of the id `id`, which the database at `address` holds already, for an organisation or for a policy alone, saying `why` of its organisation, with `fix`.
pub(crate) fn taken(id: &OrganisationId, why: &str, fix: &str, address: &Address) -> Box<Refused> {
    Refused::new(
        Code::AlreadyExists,
        &format!("The organisation `{id}` {why}."),
        fix,
    )
    .told([
        ("database", Value::from(address.to_string())),
        ("organisation", Value::from(id.to_string())),
    ])
}
