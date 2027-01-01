// SPDX-License-Identifier: Apache-2.0
//! What the commands of organisations work on a database with: the migrations of each context, the one act that makes an organisation whole, with the policy files and the first token that `org create` may be given, a member invited, by [`invite`], an automation made, by [`automation`], and access's list of the organisations. Each opens the database by the program's one opener, as the database role that its address names: the migrations', which owns the tables and which no row rule binds; or, for `org invite`, the callers' as well, which may write the same rows already.

use std::path::Path;

use access_application::{Founders, NewOrganisation};
use board_application::{MadeWhole, Making, Store, access_failed};
use board_infrastructure::PostgresStore;
use cli::{
    AUTOMATION_CREATE, Asked, Automating, DatabaseGiven, FirstToken, Granted, Inviting, KeptWith,
    MIGRATE, ORG_CREATE, ORG_INVITE, ORG_LIST, Operate, Refused, Uncreated,
};
use flow_application::{Failure, Unmade};
use pg::{Address, Bound, Database, DatabaseRoles, Transaction};
use serde_json::Value;
use wire::access::{
    AutomationMade, Migrated, OrgCreated, OrgInvited, OrganisationId, Organisations,
};
use wire::object::Id;
use wire::policy::Email;
use wire::{Code, Refusal};

use crate::credentials::{self, Held, removed};
use crate::database::Opener;
use crate::machine::{drawn, runtime};
use crate::refusals::{unflowed, unkept, unstored};
use crate::tables;

mod automation;
mod invite;
#[cfg(test)]
mod tests;

impl Opener {
    /// Does `done` on the database that `database` names, opened for `command`, in a runtime of its own.
    ///
    /// # Errors
    ///
    /// `bug` where the runtime does not start; what [`Opener::open`] refuses; and what `done` refuses.
    fn on<R, E: From<Box<Refused>>>(
        &self,
        database: &DatabaseGiven,
        command: &str,
        done: impl AsyncFnOnce(Database, &Address) -> Result<R, E>,
    ) -> Result<R, E> {
        runtime(tokio::runtime::Builder::new_current_thread())?.block_on(async {
            let (address, database) = self.open(database, command).await?;
            done(database, &address).await
        })
    }
}

impl Operate for Opener {
    fn migrate(
        &self,
        database: &DatabaseGiven,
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
            let fix = "Take the organisation out of the file of `--organisations`, or list it there by another id; then run `migrate` again.";
            for asked in asked {
                match made(&database, asked, address, command).await? {
                    MadeWhole::New(made) => migrated.made.push(made.organisation),
                    MadeWhole::Kept => migrated.kept.push(asked.id.clone()),
                    MadeWhole::Removed => {
                        return Err(taken(&asked.id, REMOVED, fix, address));
                    }
                    MadeWhole::PolicyKept => {
                        return Err(taken(&asked.id, HOLDS_A_POLICY, fix, address));
                    }
                }
            }
            Ok(migrated)
        })
    }

    fn create(
        &self,
        database: &DatabaseGiven,
        asked: &Asked,
        with: &KeptWith,
    ) -> Result<OrgCreated, Uncreated> {
        self.on(database, ORG_CREATE.words, async |database, address| {
            created(&database, address, asked, with, PostgresStore::new).await
        })
    }

    fn invite(
        &self,
        database: &DatabaseGiven,
        inviting: &Inviting,
    ) -> Result<OrgInvited, Box<Refused>> {
        let command = ORG_INVITE.words;
        self.on(database, command, async |database, address| {
            tables::fitting(&database, address, command).await?;
            let bound = access_infrastructure::bound(database, &inviting.organisation);
            invite::invited(bound, address, inviting, PostgresStore::new).await
        })
    }

    fn automate(
        &self,
        database: &DatabaseGiven,
        automating: &Automating,
    ) -> Result<AutomationMade, Box<Refused>> {
        let command = AUTOMATION_CREATE.words;
        self.on(database, command, async |database, address| {
            tables::fitting(&database, address, command).await?;
            let bound = access_infrastructure::bound(database, &automating.organisation);
            automation::made(bound, address, automating, PostgresStore::new).await
        })
    }

    fn list(
        &self,
        database: &DatabaseGiven,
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

/// Makes the organisation `asked` for `org create` on `database`, which `address` names, with what `with` says, in one unit of the board's store that `board` builds. The first token is drawn, and written with its server's address to its new file, before the unit begins. The file stays where the organisation was made, and is removed where it is known that it was not.
///
/// # Errors
///
/// `usage` where the database's tables are not the program's, or the token's file exists or cannot be made, or its folder cannot be synced, nothing then being asked of the database; `already_exists` where the id is taken; and as [`made`] says. Where the database went as the unit was being kept and a file holds the token, [`Uncreated::Unknown`] of `answer_lost`, and the file is left.
async fn created<B: Store<Unit = Transaction>>(
    database: &Database,
    address: &Address,
    asked: &Asked,
    with: &KeptWith,
    board: impl FnOnce(Bound) -> B,
) -> Result<OrgCreated, Uncreated> {
    let command = ORG_CREATE.words;
    tables::fitting(database, address, command).await?;
    let mut making = making(asked)?;
    making.policy.clone_from(&with.policy);
    // The one act that judges the id also finishes the unit that keeps the token, so the file
    // stands before either: a token is never kept that no file holds.
    let file = match &with.first_token {
        Some(FirstToken { file, server }) => {
            let (token, credentials) = credentials::made(&asked.id, server.clone())?;
            let held = Held::FirstToken(&credentials);
            credentials::given(file, held, || there(file, &asked.id, address))?;
            making.token = Some(token);
            Some(file)
        }
        None => None,
    };
    let another =
        "Make the organisation under another id; `org list` lists those that the database keeps.";
    let refused = match whole(database, &making, board).await {
        Ok(MadeWhole::New(created)) => return Ok(created),
        Ok(MadeWhole::Kept) => taken(&asked.id, KEPT, another, address),
        Ok(MadeWhole::Removed) => taken(&asked.id, REMOVED, another, address),
        Ok(MadeWhole::PolicyKept) => taken(&asked.id, HOLDS_A_POLICY, another, address),
        Err(Unmade::Unknown) if let Some(file) = file => {
            return Err(Uncreated::Unknown(unknown(file, &asked.id, address)));
        }
        Err(unmade) => not_made(unmade, &asked.id, address, command),
    };
    if let Some(file) = file {
        removed(file)?;
    }
    Err(refused.into())
}

/// The refusal `usage` of `file`, the new file of `--first-token`, which exists already, as a run of `org create` for the organisation `id` on the database at `address` whose answer was lost may have left it.
fn there(file: &Path, id: &OrganisationId, address: &Address) -> Box<Refused> {
    let refused = Refused::usage(
        &format!(
            "The file `{}` exists already, and the first token goes to a new file alone, so no organisation is made. An earlier `org create` may have made one and left its first admin's token there, and its answer been lost.",
            file.display()
        ),
        &format!(
            "Run `org list`, and look for `{id}`: where it is listed and that file holds a token of its, call the server with that token; else give `--first-token` a file that does not exist."
        ),
    );
    details(refused, id, address, &[Also::File(file)])
}

/// The refusal `answer_lost` of a making of the organisation `id` whose answer was lost: the database at `address` went as the unit was being kept, so whether the organisation and its first admin's token were kept is not known, and `file`, which holds the token, is left. It is not `away`, since the file is there now, so that the same line is refused for it, whatever the database kept.
fn unknown(file: &Path, id: &OrganisationId, address: &Address) -> Box<Refused> {
    let shown = file.display();
    let refused = Refused::new(
        Code::AnswerLost,
        &format!(
            "The making of the organisation `{id}` was sent to the database at `{address}`, and its answer was lost: the organisation and its first admin's token may both have been kept, or neither, and which it was is not known. The file `{shown}`, which holds that token, is left. The same line is not worth running again as it is: that file exists now, and a first token goes to a new file alone."
        ),
        &format!(
            "Run `org list` on the same database, to its last page: where it lists `{id}`, the organisation is made, and the token in `{shown}` is its first admin's; where it does not, nothing was kept, so remove that file and run `{}` again.",
            ORG_CREATE.words
        ),
    );
    details(refused, id, address, &[Also::File(file)])
}

/// Returns the making of the organisation `asked`, with the default policy alone and no first token: the platform's actor, its first admin where access keeps none, and the admin's grant, each with an id drawn at random.
///
/// # Errors
///
/// `bug` where randomness is not given.
fn making(asked: &Asked) -> Result<Making, Box<Refused>> {
    Ok(Making {
        organisation: asked.id.clone(),
        new: NewOrganisation::new(&asked.admin),
        ids: Founders {
            platform: drawn()?,
            first: drawn()?,
            build: drawn()?,
            investigate: drawn()?,
        },
        grant: drawn()?,
        policy: None,
        token: None,
    })
}

/// Makes the organisation `asked` on `database`, which `address` names, whole and in one unit, by the flow's act, for `command`, with the default policy alone and no first token.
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
    whole(database, &making(asked)?, PostgresStore::new)
        .await
        .map_err(|unmade| not_made(unmade, &asked.id, address, command))
}

/// Makes the organisation of `making` whole on `database`, in one unit, by the flow's act, on access's store and the flow's and the board's, which `board` builds.
///
/// # Errors
///
/// As the flow's act says, and [`Unmade::Failed`] where the unit was not begun.
async fn whole<B: Store<Unit = Transaction>>(
    database: &Database,
    making: &Making,
    board: impl FnOnce(Bound) -> B,
) -> Result<MadeWhole<OrgCreated>, Unmade> {
    let bound = access_infrastructure::bound(database.clone(), &making.organisation);
    let unit = access_infrastructure::begin(database)
        .await
        .map_err(|failure| Unmade::Failed(Failure::Board(access_failed(failure))))?;
    flow_application::make_organisation(
        &board(bound.clone()),
        &access_infrastructure::PostgresStore::new(bound.clone()),
        &flow_infrastructure::PostgresStore::new(bound),
        unit,
        making,
    )
    .await
}

/// Reads why the organisation `id`, whose making left no file, was not made on the database at `address` for `command`, or is not known to be. A store's failure is read as [`unstored`] and [`unflowed`] read one. A making whose answer was lost is `away`, for the reason `making_lost`, since the same command again finds the organisation kept, or makes it.
fn not_made(unmade: Unmade, id: &OrganisationId, address: &Address, command: &str) -> Box<Refused> {
    let doing = "The organisation's making";
    let failure = match unmade {
        Unmade::Failed(failure) => failure,
        Unmade::Unknown => {
            let says = format!(
                "The making of the organisation `{id}` was sent to the database at `{address}`, and its answer was lost, so it is not known whether it was kept."
            );
            let refused = Refused::of(
                Refusal::new(Code::Away, &says).with_reason("making_lost"),
                &format!(
                    "Run `{command}` again once this machine reaches the database: it makes the organisation where nothing was kept, and else finds it there, which `org create` says as `already_exists`."
                ),
            );
            return details(refused, id, address, &[]);
        }
    };
    match failure {
        Failure::Board(failure) => unstored(failure, address, doing, command),
        Failure::Flow(failure) => unflowed(failure, address, doing, command),
        Failure::HeadBusy
        | Failure::Access(_)
        | Failure::NoSuchCard(_)
        | Failure::Refused(_)
        | Failure::NoActor
        | Failure::NoToken
        | Failure::NoSignature
        | Failure::Panicked => Refused::bug(&format!(
            "{doing} on the database at `{address}` did not run: it acts on no card, and failed as `{}`.",
            failure.code()
        )),
    }
}

/// What is said of an organisation whose id the database keeps already.
pub(crate) const KEPT: &str = "is there already";

/// What is said of an organisation that was removed.
pub(crate) const REMOVED: &str = "was removed, and its id is never given again";

/// What is said of an organisation that is not there, whose id holds a policy.
pub(crate) const HOLDS_A_POLICY: &str = "is not made: its id already holds a policy";

/// The refusal `already_exists` of the id `id`, which the database at `address` holds already, for an organisation or for a policy alone, saying `why` of its organisation, with `fix`.
pub(crate) fn taken(id: &OrganisationId, why: &str, fix: &str, address: &Address) -> Box<Refused> {
    let refused = Refused::new(
        Code::AlreadyExists,
        &format!("The organisation `{id}` {why}."),
        fix,
    );
    details(refused, id, address, &[])
}

/// The refusal `no_organisation` of a command that acts in the organisation `id`, which the database at `address` does not keep, or keeps as removed. `so` says what is then not done, and `also` what the refusal is of beside the organisation.
fn nowhere(id: &OrganisationId, address: &Address, so: &str, also: &[Also<'_>]) -> Box<Refused> {
    let refused = Refused::new(
        Code::NoOrganisation,
        &format!(
            "The database at `{address}` keeps no organisation `{id}`, or it was removed, so {so}."
        ),
        "Run `org list` on the same database, and name an organisation that it lists and does not say is removed.",
    );
    details(refused, id, address, also)
}

/// Returns why what `doing` names is not known to be done by `command`, whose unit ended on the database at `address` with `failure`, once `file` was written with the secret that the unit keeps. A lost answer leaves it unknown whether it was kept, and `lost` then says so, and what becomes of the file; after any other failure it is known that nothing was, and the file is removed.
fn unfinished(
    failure: board_application::Failure,
    file: &Path,
    address: &Address,
    doing: &str,
    command: &str,
    lost: impl FnOnce() -> Box<Refused>,
) -> Box<Refused> {
    match failure {
        board_application::Failure::Lost => lost(),
        board_application::Failure::Busy(_)
        | board_application::Failure::Raced
        | board_application::Failure::Misused(_)
        | board_application::Failure::Unread(_)
        | board_application::Failure::Corrupt(_)
        | board_application::Failure::AnotherStore {
            code: _,
            sentence: _,
        } => match removed(file) {
            Ok(()) => unstored(failure, address, doing, command),
            Err(left) => left,
        },
    }
}

/// What a refusal of an act on an organisation is of, beside the database and the organisation.
#[derive(Clone, Copy)]
pub(crate) enum Also<'a> {
    /// The automation of this id.
    Automation(&'a Id),
    /// The person at this address.
    Person(&'a Email),
    /// The new file that the line named, for a first token or a code.
    File(&'a Path),
}

impl Also<'_> {
    /// Returns the key that the fact has in a refusal's details, and its value.
    fn told(self) -> (&'static str, String) {
        match self {
            Self::Automation(id) => ("automation", id.to_string()),
            Self::Person(address) => ("person", address.to_string()),
            Self::File(file) => ("file", file.display().to_string()),
        }
    }
}

/// Returns `refused` with its details, in place of any that it had: the database at `address`, the organisation `id`, and each of `also`. Every refusal of an act on an organisation is given them here, so that one fact has one key in each.
pub(crate) fn details(
    refused: Box<Refused>,
    id: &OrganisationId,
    address: &Address,
    also: &[Also<'_>],
) -> Box<Refused> {
    let both = [
        ("database", address.to_string()),
        ("organisation", id.to_string()),
    ];
    let details = both
        .into_iter()
        .chain(also.iter().map(|also| also.told()))
        .map(|(key, value)| (key.to_owned(), Value::from(value)))
        .collect();
    let Refused { refusal, fix } = *refused;
    Refused::of(refusal.with_details(details), &fix)
}
