// SPDX-License-Identifier: Apache-2.0
//! What `up` does on a database that exists, each step once: the two database roles and the tables, the organisation of this machine with the person who runs it as its first admin, that person's credential in their credentials file, and then the server that `serve` runs, on the loopback. Each step finds what an earlier run did, and does the rest, so that a run that was ended at any of them is mended by the next.

mod credentials;

use std::ffi::OsString;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use access_application::{DefaultRole, Email, Store as _};
use board_application::{MadeWhole, Store as _};
use cli::{Asked, Refused, Start};
use landing_application::Landing;
use pg::{Address, Database, DatabaseRoles};
use serde_json::Value;
use tokio::net::TcpListener;
use wire::access::At;
use wire::{Saying, Up, policy};

use crate::machine::runtime;
use crate::org::{HOLDS_A_POLICY, KEPT, REMOVED, made, taken};
use crate::refusals::{unkept, unmade, unopened, unstored};
use crate::serve::{Ready, Server, run, signals};
use crate::tables;

/// The two database roles that `up` makes where the server holds none and that its migrations grant to, by the names that the chart gives them, so that a database of one machine and a cell's hold the same grants.
const ROLES: DatabaseRoles<'static> = DatabaseRoles {
    callers: "firstorder_front",
    platform: "firstorder_engine",
};

/// The machine that `up` runs on, with what the program's environment and its composition gave it.
pub(crate) struct Machine<'a> {
    /// The server that `serve` runs: `up` runs one of the same settings, whose engine asks the same forge.
    pub(crate) server: &'a Server<'a>,
    /// The working folder, empty where the system gives none.
    pub(crate) folder: PathBuf,
    /// The user's name, as `USER` and then `LOGNAME` give it, where each is set.
    pub(crate) users: [Option<OsString>; 2],
    /// The place of the user's credentials file, none where the environment names no folder of theirs: `up` leaves the admin's credential there, and the card commands read it.
    pub(crate) credentials: Option<PathBuf>,
}

impl Start for Machine<'_> {
    fn up(
        &self,
        database: &str,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Up, Box<Refused>> {
        let command = cli::UP.words;
        let address = crate::database::address(database)?;
        in_a_repository(&self.folder)?;
        let asked = Asked {
            id: crate::database::local_id()?,
            admin: person(&self.users)?,
        };
        let file = credentials::placed(self.credentials.as_deref())?;
        let settings = self.server.settings;
        runtime(tokio::runtime::Builder::new_multi_thread())?.block_on(async {
            let landing = Landing::new(self.server.forge.forge()?);
            let database = Database::open(&address, settings.timeouts)
                .await
                .map_err(|failure| unopened(&failure, &address, command))?;
            prepared(&database, ROLES, &address, command).await?;
            administered(&database, &asked, &address, command).await?;
            let (socket, listened) = reachable(&database, &asked, file, &address, command).await?;
            let listened = listened.to_string();
            let Asked { id, admin } = asked;
            let line = Saying::Listening {
                address: listened.clone(),
                organisation: Some(id.clone()),
                person: Some(admin.clone()),
            };
            let ready = Ready {
                socket,
                line,
                database,
                landing,
                settings,
            };
            run(ready, signals, saying).await?;
            Ok(Up {
                listened,
                organisation: id,
                person: admin,
            })
        })
    }
}

/// Reads that `folder` stands in a git repository: that it, or a folder above it, holds a `.git`, the folder of a repository or the file of a worktree. It runs no git.
///
/// # Errors
///
/// `usage` where none does, with the folder.
fn in_a_repository(folder: &Path) -> Result<(), Box<Refused>> {
    if folder.ancestors().any(|above| above.join(".git").exists()) {
        return Ok(());
    }
    let refused = Refused::usage(
        "`up` serves the work on a git repository, and neither the working folder nor any above it holds one.",
        "Run `up` in a folder of the repository to work on.",
    );
    Err(refused.told([("folder", Value::from(folder.display().to_string()))]))
}

/// Returns the address of the person who runs the program, which no mail reaches: the first name of `users` that reads in an address, at `localhost`.
///
/// # Errors
///
/// `usage` where no name of `users` does: each is not set, is empty or no UTF-8 text, or holds an `@`, a space or a control character.
fn person(users: &[Option<OsString>; 2]) -> Result<policy::Email, Box<Refused>> {
    let amiss = |mark: char| mark == '@' || mark.is_whitespace() || mark.is_control();
    users
        .iter()
        .flatten()
        .filter_map(|user| user.to_str())
        .filter(|user| !user.is_empty() && !user.contains(amiss))
        .find_map(|user| format!("{user}@localhost").parse().ok())
        .ok_or_else(|| {
            Refused::usage(
                "The user who runs `up` has no name that an address can hold: neither `USER` nor `LOGNAME` gives one.",
                "Set `USER` to a name of letters and digits.",
            )
        })
}

/// Makes on `database`, which `address` names, for `command`, the two roles `roles` where its server lacks them, and then the program's tables, whose migrations grant to both and so come after.
///
/// # Errors
///
/// What [`unmade`] says where a role was not made, and no table is made then; and what [`tables::migrated`] refuses.
async fn prepared(
    database: &Database,
    roles: DatabaseRoles<'_>,
    address: &Address,
    command: &str,
) -> Result<(), Box<Refused>> {
    pg::made_roles(database, roles)
        .await
        .map_err(|failure| unmade(failure, roles, address, command))?;
    tables::migrated(database, roles, address, command).await
}

/// Makes the organisation `asked` on `database`, which `address` names, for `command`, where it is not there, with the default policy; and where it is there, reads that the person whom `asked` names is its admin, and changes nothing of it, its policy among them.
///
/// # Errors
///
/// `already_exists` where that person is not its admin, where it was removed, and where its id holds a policy and no organisation; and what [`made`] and a store's reading refuse.
async fn administered(
    database: &Database,
    asked: &Asked,
    address: &Address,
    command: &str,
) -> Result<(), Box<Refused>> {
    let another = "Name a new, empty database, and run `up` again.";
    let (why, fix) = match made(database, asked, address, command).await? {
        MadeWhole::New(_) => return Ok(()),
        MadeWhole::Kept => {
            if admin(database, asked, address, command).await? {
                return Ok(());
            }
            let why = format!("{KEPT}, and `{}` is not its admin", asked.admin);
            let fix = "Name a new, empty database, and run `up` again; or, where another user's `up` made the organisation, run it as that user.";
            return Err(taken(&asked.id, &why, fix, address).told([
                ("database", Value::from(address.to_string())),
                ("organisation", Value::from(asked.id.as_str())),
                ("person", Value::from(asked.admin.as_str())),
            ]));
        }
        MadeWhole::Removed => (REMOVED, another),
        MadeWhole::PolicyKept => (
            HOLDS_A_POLICY,
            "Name a new, empty database, and run `up` again; or run `serve` with a policy that names an owner, which makes that organisation as it starts.",
        ),
    };
    Err(taken(&asked.id, why, fix, address))
}

/// Returns whether the person whom `asked` names is an admin of the organisation of its id on `database`, by a grant that is not revoked, at the organisation.
async fn admin(
    database: &Database,
    asked: &Asked,
    address: &Address,
    command: &str,
) -> Result<bool, Box<Refused>> {
    let doing = "The reading of the organisation's admin";
    let bound = crate::database::local(database)?;
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let person = Email::read(&asked.admin);
    let actors = access
        .actors(std::slice::from_ref(&person))
        .await
        .map_err(|failure| unkept(failure, address, doing, command))?;
    let Some(&actor) = actors.get(&person) else {
        return Ok(false);
    };
    let unit = board_infrastructure::PostgresStore::new(bound)
        .begin()
        .await
        .map_err(|failure| unstored(failure, address, doing, command))?;
    let (_, grants) = access
        .grants(unit, actor)
        .await
        .map_err(|failure| unkept(failure, address, doing, command))?;
    Ok(grants.iter().any(|grant| {
        grant.role.as_str() == DefaultRole::Admin.id() && grant.at == At::Organisation.into()
    }))
}

/// Listens on the loopback for `database`, whose organisation the person whom `asked` names is an admin of, and leaves them, in the credentials file at `file`, a live token of it with the address listened on: at the port that the file holds for this database, or at another that the system chooses where that one cannot be had, or where the file holds none. It returns the socket and its address.
///
/// # Errors
///
/// What [`credentials::locked`] and [`credentials::kept`] refuse; `busy` or `away` as anywhere; and `bug` where the loopback cannot be listened on, or the store fails otherwise.
async fn reachable(
    database: &Database,
    asked: &Asked,
    file: &Path,
    address: &Address,
    command: &str,
) -> Result<(TcpListener, SocketAddr), Box<Refused>> {
    let bound = crate::database::local(database)?;
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let board = board_infrastructure::PostgresStore::new(bound);
    let person = Email::read(&asked.admin);
    let file = credentials::locked(file)?;
    let known = file.known(&access, &person).await.map_err(|failure| {
        let doing = "The reading of your credentials file's tokens";
        unkept(failure, address, doing, command)
    })?;
    let at = |port| TcpListener::bind((Ipv4Addr::LOCALHOST, port));
    let socket = match at(known.port()).await {
        Ok(socket) => Ok(socket),
        Err(_) => at(0).await,
    };
    let unbound = |error| Refused::bug(&format!("The loopback cannot be listened on: {error}."));
    let socket = socket.map_err(unbound)?;
    let listened = socket.local_addr().map_err(unbound)?;
    credentials::kept(&file, known, &board, &access, &person, listened, address).await?;
    Ok((socket, listened))
}

#[cfg(test)]
mod tests;
