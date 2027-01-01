// SPDX-License-Identifier: Apache-2.0
//! What `up` does, each step once: a Postgres of the program's own where no database is named, and on it, or on the database that is, the two database roles, which log in as the program's two parts, and the tables, the organisation of this machine with the person who runs it as its first admin, that person's credential in their credentials file, the opening by which they sign in from a browser, where a terminal reads what the program says, and then the server's two parts, each on the database as its own role, on the loopback. Each step finds what an earlier run did, and does the rest, so that a run that was ended at any of them is mended by the next.

mod credentials;
mod opened;
mod own;

use std::ffi::OsString;
use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::Duration;

use access_application::{Email, Store as _, admins};
use board_application::MadeWhole;
use cli::{Asked, Refused, Start};
use landing_application::Landing;
pub(crate) use opened::{Opened, Output};
use own::Starts;
pub(crate) use own::{Homes, start};
use pg::{Address, Database, DatabaseRoles, Timeouts};
use serde_json::Value;
use tokio::net::TcpListener;
use wire::{Saying, Up, Whom, policy};

use crate::machine::runtime;
use crate::org::{HOLDS_A_POLICY, KEPT, REMOVED, made, taken};
use crate::refusals::{OpenedBy, unkept, unlet, unmade, unnamed, unopened};
use crate::serve::{self, ENGINE, FRONT, Ready, Server, Settings, SigningIn, run, signals};
use crate::tables;

/// The two database roles that `up` makes where the server holds none and that its migrations grant to, by the names that the chart gives them, so that a database of one machine and a cell's hold the same grants.
const ROLES: DatabaseRoles<'static> = DatabaseRoles {
    callers: "firstorder_front",
    platform: "firstorder_engine",
};

/// The two timeouts that `up` gives each role that it makes, as the role's own settings: a lock waited for 5 s, and a transaction left idle for 10 s, at most, so that a server that froze in mid-transaction holds nobody up for long. A refusal's fix that has a person give a role these limits writes them from here.
pub(crate) const TIMEOUTS: Timeouts = Timeouts {
    lock: Duration::from_secs(5),
    idle: Duration::from_secs(10),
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
    /// Where the user's folders are, in which a Postgres of the program's own keeps its own.
    pub(crate) homes: Homes,
    /// What starts that Postgres in the folders that it is given: [`start`] in the program, a stand-in in a test.
    pub(crate) starts: Starts<'a>,
    /// What reads the lines that the program says, by which `up` says an address to sign in at or does not.
    pub(crate) output: Output,
}

impl Start for Machine<'_> {
    fn up(
        &self,
        database: Option<&str>,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Up, Box<Refused>> {
        // On a database that is named the program starts no child, so a hangup may end it as the system does.
        if database.is_some() {
            self.brought_up(database, signals, saying)
        } else {
            self.brought_up(None, own::signals, saying)
        }
    }
}

impl Machine<'_> {
    /// Does what [`Start::up`] says, until what `stops` gives ends. All that this machine alone can refuse is refused before a Postgres is started or a database opened.
    ///
    /// On a database that is named, `stops` is called once the server can serve, as [`run`] says. On a Postgres of the program's own it is called as soon as that runs, so that a stop which comes while the tables are made ends the Postgres too. That Postgres starts before the runtime takes any work, since its start blocks, and ends after all that uses it: the requests, the engine's beat and the connections.
    ///
    /// # Errors
    ///
    /// What [`Start::up`] says; what [`own::unstarted`] says where the program's own Postgres did not start; and `away` where what `stops` gives ended before the server served on that Postgres.
    fn brought_up<S, F>(
        &self,
        database: Option<&str>,
        stops: S,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Up, Box<Refused>>
    where
        S: FnOnce() -> Result<F, Box<Refused>>,
        F: Future<Output = ()> + Send + 'static,
    {
        let named = database.map(crate::database::address).transpose()?;
        let repository = repository(&self.folder)?;
        let asked = Asked {
            id: crate::database::local_id()?,
            admin: person(&self.users)?,
        };
        let file = credentials::placed(self.credentials.as_deref())?;
        let runtime = runtime(tokio::runtime::Builder::new_multi_thread())?;
        let owed = Steps {
            asked,
            file,
            landing: Landing::new(runtime.block_on(async { self.server.forge.forge() })?),
            settings: self.server.settings,
            roles: ROLES,
            output: self.output,
        };
        if let Some(address) = named {
            return runtime.block_on(async {
                let (ready, up) = owed.done(&address).await?;
                run(ready, stops, saying).await?;
                Ok(up)
            });
        }
        let folders = own::folders(std::env::consts::OS, &self.homes, repository)?;
        let postgres = (self.starts)(&folders).map_err(|why| own::unstarted(&why))?;
        let address = crate::database::address(postgres.address())?;
        let mended = |refused| own::mended(refused, &folders.data);
        let ended = runtime.block_on(async {
            let mut stop = Box::pin(stops()?);
            let (ready, up) = tokio::select! {
                biased;
                // It is `away` with a fix of its own, which `mended` would write over.
                () = &mut stop => return Err(own::stopped()),
                done = owed.done(&address) => done.map_err(mended)?,
            };
            run(ready, || Ok(stop), saying).await.map_err(mended)?;
            Ok(up)
        });
        // A task of the runtime may hold a connection still.
        drop(runtime);
        drop(postgres);
        ended
    }
}

/// What `up` does on a database before it serves, with what it found of the machine first.
struct Steps<'a> {
    /// The organisation of this machine, and the person who runs the program.
    asked: Asked,
    /// The place of that person's credentials file.
    file: &'a Path,
    /// Landing, over the forge that the engine reads the cards' pulls from.
    landing: Landing,
    /// What the program sets of `serve`.
    settings: Settings,
    /// The two database roles that the parts log in as: [`ROLES`] in the program, a test's own in a test.
    roles: DatabaseRoles<'a>,
    /// What reads the lines that the program says.
    output: Output,
}

impl Steps<'_> {
    /// Makes on the database at `address`, as the role that it names, each thing that it lacks, opens it for each part as the part's own role, at that address with no more than its user changed, listens on the loopback, leaves the person their credential, and makes their opening, as [`opened::opened`] says; and returns what is ready to be served, and what `up` answers once it was. An address that names no database is refused before anything is opened or made.
    ///
    /// # Errors
    ///
    /// What [`unnamed`], [`unopened`], [`prepared`], [`serve::opened`], [`unlet`], [`administered`], [`reachable`] and [`opened::opened`] refuse.
    async fn done(self, address: &Address) -> Result<(Ready, Up), Box<Refused>> {
        let command = OpenedBy::Up.command();
        let Self {
            asked,
            file,
            landing,
            settings,
            roles,
            output,
        } = self;
        let own = |role| {
            let own = address.with_user(role);
            own.map_err(|unread| unnamed(unread, address, command))
        };
        let (callers, platform) = (own(roles.callers)?, own(roles.platform)?);
        let database = Database::open(address)
            .await
            .map_err(|failure| unopened(&failure, address, command))?;
        prepared(&database, roles, address, command).await?;
        let part = async |part: &str, role: &str, own: &Address| {
            let refused = |failure: &pg::Failure| unlet(failure, own, role, roles, command);
            serve::opened(own, part, OpenedBy::Up, refused).await
        };
        let front = part(FRONT, roles.callers, &callers).await?;
        let engine = part(ENGINE, roles.platform, &platform).await?;
        administered(&database, &asked, address, command).await?;
        let (socket, listened) = reachable(&database, &asked, file, address, command).await?;
        let bound = crate::database::local(&database)?;
        let (opened, opens) =
            opened::opened(bound, &asked, listened, output, address, command).await?;
        let listened = listened.to_string();
        let Asked { id, admin } = asked;
        let ready = Ready {
            socket,
            line: Saying::Listening {
                address: listened.clone(),
                whom: Some(Whom {
                    organisation: id.clone(),
                    person: admin.clone(),
                }),
            },
            opens,
            signing_in: SigningIn::Opening(opened),
            front,
            engine,
            landing,
            settings,
        };
        let up = Up {
            listened,
            organisation: id,
            person: admin,
        };
        Ok((ready, up))
    }
}

/// Returns the root of the git repository that `folder` stands in: the nearest, of it and the folders above it, that holds a `.git`, the folder of a repository or the file of a worktree. It runs no git.
///
/// # Errors
///
/// `usage` where none does, with the folder.
fn repository(folder: &Path) -> Result<&Path, Box<Refused>> {
    let root = folder.ancestors().find(|above| above.join(".git").exists());
    root.ok_or_else(|| {
        let refused = Refused::usage(
            "`up` serves the work on a git repository, and neither the working folder nor any above it holds one.",
            "Run `up` in a folder of the repository to work on.",
        );
        refused.told([("folder", Value::from(folder.display().to_string()))])
    })
}

/// Returns the address of the person who runs the program, which no mail reaches: the first name of `users` that makes an address at `localhost`, as the address's own type reads one.
///
/// # Errors
///
/// `usage` where no name of `users` does: each is not set, is no UTF-8 text, or makes no address.
fn person(users: &[Option<OsString>; 2]) -> Result<policy::Email, Box<Refused>> {
    users
        .iter()
        .flatten()
        .filter_map(|user| user.to_str())
        .find_map(|user| format!("{user}@localhost").parse().ok())
        .ok_or_else(|| {
            Refused::usage(
                "The user who runs `up` has no name that an address can hold: neither `USER` nor `LOGNAME` gives one.",
                "Set `USER` to a name of letters and digits.",
            )
        })
}

/// Makes on `database`, which `address` names, for `command`, the two roles `roles` where its server lacks them, each of which logs in with [`TIMEOUTS`] as its own settings, and then the program's tables, whose migrations grant to both and so come after.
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
    pg::made_roles(database, roles, TIMEOUTS)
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
        MadeWhole::PolicyKept => (HOLDS_A_POLICY, another),
    };
    Err(taken(&asked.id, why, fix, address))
}

/// Returns whether the person whom `asked` names is an admin of the organisation of its id on `database`, as [`admins`] lists them.
async fn admin(
    database: &Database,
    asked: &Asked,
    address: &Address,
    command: &str,
) -> Result<bool, Box<Refused>> {
    let doing = "The reading of the organisation's admin";
    let unread = |failure| unkept(failure, address, doing, command);
    let access = access_infrastructure::PostgresStore::new(crate::database::local(database)?);
    let person = Email::read(&asked.admin);
    let actors = access
        .actors(std::slice::from_ref(&person))
        .await
        .map_err(unread)?;
    let admins = admins(&access).await.map_err(unread)?;
    Ok(actors
        .get(&person)
        .is_some_and(|actor| admins.contains(actor)))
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
