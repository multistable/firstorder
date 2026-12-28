// SPDX-License-Identifier: Apache-2.0
//! The Postgres that `up` runs itself where no database is named: the folders that it keeps for each repository, the signals that stop a run on it, and what a person does where it is not up.

use std::ffi::{OsStr, OsString};
use std::future::Future;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use cli::Refused;
use postgres_server::{Folders, NotStarted, NotUnpacked, Server, cache_folder};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use tokio::signal::unix::SignalKind;
use wire::Code;

use crate::serve::taken;

/// The program's name, as its folders carry it.
const PROGRAM: &str = "firstorder";

/// The step of a person whom no Postgres of the program's own can serve.
const NAME_ONE: &str = "Name a database of your own, as `up --database <address>`";

/// The same step, after one that may serve them.
const OR_NAME_ONE: &str = "or name a database of your own, as `up --database <address>`";

/// A Postgres that `up` started, which ends as its value drops.
pub(crate) trait Postgres {
    /// Returns the address of its database.
    fn address(&self) -> &str;
}

impl Postgres for Server {
    fn address(&self) -> &str {
        Server::address(self)
    }
}

/// What starts a Postgres in the folders that it is given: [`start`], or a test's stand-in.
pub(crate) type Starts<'a> = &'a dyn Fn(&Folders) -> Result<Box<dyn Postgres>, NotStarted>;

/// Starts the Postgres of a person's own machine in `folders`: what the program hands its machine, and a test puts a stand-in in place of.
///
/// # Errors
///
/// Why it did not start, as [`Server::start`] says.
pub(crate) fn start(folders: &Folders) -> Result<Box<dyn Postgres>, NotStarted> {
    Ok(Box::new(Server::start(folders)?))
}

/// Takes from now on the three signals that stop a run on the program's own Postgres, the two of [`crate::serve::signals`] and a hangup, and returns what ends once any of them comes. A terminal that is closed, or a session on another machine that drops, sends a hangup to the program and not to that Postgres, which leads a process group of its own and would run on; it stops the run even where it was ignored as the program started, as `nohup` sets it, since the program does not read that.
///
/// # Errors
///
/// `bug` where a signal cannot be taken.
pub(super) fn signals() -> Result<impl Future<Output = ()> + Send + 'static, Box<Refused>> {
    let stop = crate::serve::signals()?;
    let mut hangup = taken(SignalKind::hangup())?;
    Ok(async move {
        tokio::select! {
            () = stop => {},
            _ = hangup.recv() => {},
        }
    })
}

/// The variables of the environment that name a person's folders, each where it is set.
#[derive(Default)]
pub(crate) struct Homes {
    /// `HOME`, the person's own folder.
    pub(crate) home: Option<OsString>,
    /// `XDG_DATA_HOME`, which macOS has no use for, as it has none for the next two.
    pub(crate) data: Option<OsString>,
    /// `XDG_CACHE_HOME`.
    pub(crate) cache: Option<OsString>,
    /// `XDG_RUNTIME_DIR`.
    pub(crate) runtime: Option<OsString>,
}

/// Returns the folders of the Postgres of the repository at `root`, a path with no link in it, as the system gives a working folder: on macOS, the data in `Library/Application Support` of the home and the socket in `Library/Caches/firstorder/run`; elsewhere, the data in `XDG_DATA_HOME`, or `.local/share` of the home, and the socket in `XDG_RUNTIME_DIR`, or `.cache/firstorder/run`. `system` is the operating system as Rust names it. The repository's own folder in each is named by the first 12 digits of the SHA-256 of its path, since a socket's path must be short; so a worktree has data of its own, and a repository that is moved begins anew. A variable that holds no path from the root is read as unset.
///
/// # Errors
///
/// `usage` where `homes` names no folder for one of them.
pub(super) fn folders(system: &str, homes: &Homes, root: &Path) -> Result<Folders, Box<Refused>> {
    let set = |folder: &Option<OsString>| {
        let folder = folder.as_ref().map(PathBuf::from);
        folder.filter(|folder| folder.is_absolute())
    };
    let home = set(&homes.home);
    let under = |part: &str| home.as_ref().map(|home| home.join(part));
    let (data, sockets) = match system {
        "macos" => (
            under("Library/Application Support"),
            under("Library/Caches/firstorder/run"),
        ),
        _ => (
            set(&homes.data).or_else(|| under(".local/share")),
            set(&homes.runtime)
                .map(|runtime| runtime.join(PROGRAM))
                .or_else(|| under(".cache/firstorder/run")),
        ),
    };
    let cache = cache_folder(PROGRAM, system, homes.cache.clone(), homes.home.clone());
    let (Some(data), Some(sockets), Some(cache)) = (data, sockets, cache) else {
        return Err(Refused::usage(
            "There is no place for the data of a Postgres of the program's own: `HOME` names no folder.",
            "Set `HOME` to your own folder.",
        ));
    };
    let id = id(root.as_os_str());
    Ok(Folders {
        cache,
        data: data.join(PROGRAM).join(&id),
        socket: sockets.join(id),
    })
}

/// Returns the name of the folders of the repository whose path is `root`.
fn id(root: &OsStr) -> String {
    let digest = hex::encode(Sha256::digest(root.as_bytes()));
    digest.chars().take(12).collect()
}

/// Reads why the program's own Postgres did not start: an archive that was not fetched, `away`, since the same run may pass; anything else, `database_down`, with its reason. Each has one next step, and none is a `bug`, since each is of the machine, its folders or what a host gave.
pub(super) fn unstarted(why: &NotStarted) -> Box<Refused> {
    let said = why.to_string();
    match why {
        NotStarted::Root => down(&said, "root", "Run `up` as a user who is not root.", None),
        NotStarted::NoBuild(_) => down(&said, "no_build", &format!("{NAME_ONE}."), None),
        NotStarted::NotUnpacked(why) => not_unpacked(why),
        NotStarted::SocketFolder { folder, longest: _ } => {
            let fix = format!("{NAME_ONE}: no socket of Postgres can stand in that folder.");
            down(&said, "socket_folder", &fix, Some(folder))
        }
        NotStarted::AnotherMajor {
            folder,
            written: _,
            pinned: _,
        } => {
            let fix = format!(
                "Move the folder `{}` away, and run `up` again, which begins with an empty database.",
                folder.display()
            );
            down(&said, "another_major", &fix, Some(folder))
        }
        NotStarted::InUse { folder } => {
            let fix = "Stop the `up` that runs for this repository already, and run `up` again; or use that one, at the address that it said.";
            down(&said, "in_use", fix, Some(folder))
        }
        NotStarted::Folder { folder, why: _ } => unusable(&said, folder),
        NotStarted::NotRun { folder, why: _ } => {
            let fix = format!(
                "Remove `{}`, and run `up` again, which unpacks the build again; {OR_NAME_ONE}.",
                folder.display()
            );
            down(&said, "not_run", &fix, Some(folder))
        }
        NotStarted::Ended {
            program: _,
            status: _,
            words: _,
        } => {
            let fix = format!("Mend what its last words name, and run `up` again; {OR_NAME_ONE}.");
            down(&said, "ended", &fix, None)
        }
    }
}

/// Reads why the archive of the build was not unpacked, as [`unstarted`] does.
fn not_unpacked(why: &NotUnpacked) -> Box<Refused> {
    let said = why.to_string();
    match why {
        NotUnpacked::NotFetched { address, why: _ } => {
            let fix = format!(
                "See that this machine reaches that address, by the proxy that `HTTPS_PROXY` names where it needs one, and run `up` again; {OR_NAME_ONE}."
            );
            Refused::new(Code::Away, &said, &fix).told([("address", Value::from(address.as_str()))])
        }
        NotUnpacked::AnotherSize {
            address: _,
            pinned: _,
        }
        | NotUnpacked::AnotherDigest {
            address: _,
            pinned: _,
            found: _,
        }
        | NotUnpacked::Unread { address: _, why: _ }
        | NotUnpacked::Stray {
            address: _,
            entry: _,
        } => {
            let fix = format!(
                "{NAME_ONE}, and report the refusal: that address gives no archive that this release can run."
            );
            down(&said, "bad_archive", &fix, None)
        }
        NotUnpacked::Cache { folder, why: _ } => unusable(&said, folder),
    }
}

/// The refusal, which says `said`, of a folder that the machine did not let be read or written.
fn unusable(said: &str, folder: &Path) -> Box<Refused> {
    let fix = format!(
        "Make `{}` a folder that this user may read and write in, with room left on its disk, and run `up` again; {OR_NAME_ONE}.",
        folder.display()
    );
    down(said, "folder", &fix, Some(folder))
}

/// The refusal of a run that a signal stopped before it served, once its Postgres has ended.
pub(super) fn stopped() -> Box<Refused> {
    down(
        "A signal stopped `up` before it served, and it ended its Postgres.",
        "stopped",
        "Run `up` again, which goes on from what this run made.",
        None,
    )
}

/// The refusal `database_down`, which says `said`, for `reason`, one of those that the code's sentence lists, with `fix` and the folder that it is of, where it is of one.
fn down(said: &str, reason: &str, fix: &str, folder: Option<&Path>) -> Box<Refused> {
    let refused = Refused::new(Code::DatabaseDown, said, fix);
    let reason = ("reason", Value::from(reason));
    match folder {
        Some(folder) => {
            let folder = Value::from(folder.display().to_string());
            refused.told([reason, ("folder", folder)])
        }
        None => refused.told([reason]),
    }
}

/// Returns `refused`, what a step on the program's own Postgres refused, with a fix that a person can follow there, where the step's own speaks of a database that they named: data that holds another's organisation, and a server that went away. `data` is its data folder.
pub(super) fn mended(refused: Box<Refused>, data: &Path) -> Box<Refused> {
    let code = refused.refusal.code();
    let fix = if code == Code::AlreadyExists {
        format!(
            "Move the folder `{}` away, and run `up` again, which begins with an empty database; or, where `up` made the organisation under another user's name, set `USER` to that name.",
            data.display()
        )
    } else if code == Code::Away {
        "Run `up` again, which starts its Postgres again.".to_owned()
    } else {
        return refused;
    };
    Refused::of(refused.refusal, &fix)
}

#[cfg(test)]
mod tests;
