// SPDX-License-Identifier: Apache-2.0
//! A running server: its start, in order, and its end, which is its value's.

mod cluster;
mod locks;
mod not_started;
mod process;
mod programs;

use std::fs::{DirBuilder, File};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::Path;

use nix::unistd::{Uid, geteuid};

use crate::archive::Archive;
use crate::folders::{self, Folders, LONGEST, PORT};
use crate::platform::{NoBuild, Platform};

pub use not_started::NotStarted;
pub(crate) use process::Process;
use programs::Programs;

/// A Postgres server that this program started, as a child process, on a socket alone. The server ends when the value drops: it is asked to, and waited for. Where this program is killed, the server lives on, and the next start on its data folder ends it.
#[derive(Debug)]
pub struct Server {
    /// The server's process. It is the first field, since a value's fields drop in their order: the server ends before the data folder is let go.
    process: Process,
    /// The server's address.
    address: String,
    /// The lock on the data folder that this caller holds, and nothing reads.
    _caller: File,
}

impl Server {
    /// Starts a server in `folders`, and returns once it takes connections. The build is fetched where the cache folder holds none, and the cluster is made where the data folder holds none; each folder that is absent is made, for this user alone. It blocks for as long as the fetch, or the server's own recovery, takes.
    ///
    /// A server that outlived its caller on the same data folder is ended first. A data folder of another major version of Postgres is refused before anything is written in it.
    ///
    /// # Errors
    ///
    /// [`NotStarted`], whose cases say why. No server is left running.
    pub fn start(folders: &Folders) -> Result<Self, NotStarted> {
        Self::start_by(geteuid(), folders, Platform::here().map(Archive::of))
    }

    /// Does as [`Self::start`] says, for `user`, with the build of `archive`.
    pub(crate) fn start_by(
        user: Uid,
        folders: &Folders,
        archive: Result<Archive, NoBuild>,
    ) -> Result<Self, NotStarted> {
        if user.is_root() {
            return Err(NotStarted::Root);
        }
        let socket = folders::socket(&folders.socket).ok_or_else(|| NotStarted::SocketFolder {
            folder: folders.socket.clone(),
            longest: LONGEST,
        })?;
        cluster::check(&folders.data)?;

        make(&folders.data)?;
        let caller = locks::caller(&folders.data)?;
        let build = archive
            .map_err(NotStarted::NoBuild)?
            .unpacked(&folders.cache)
            .map_err(NotStarted::NotUnpacked)?;
        let programs = Programs::of(&build);
        programs.check()?;

        let lock = locks::server(&folders.data)?;
        let cluster = cluster::made(&folders.data, &programs, &lock)?;
        make(&folders.socket)?;
        Ok(Self {
            process: programs.serve(&cluster, socket, lock)?,
            address: format!(
                "postgresql:///postgres?host={socket}&port={PORT}&user=postgres&sslmode=disable"
            ),
            _caller: caller,
        })
    }

    /// Returns the server's address: the database `postgres`, on the server's socket, as the superuser `postgres`. It holds no password, since there is none: the socket and its folder are open to this user alone. It leaves nothing out that a driver would take from the environment in its place.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// Lets go of the data folder and leaves the server running, as the end of a caller that is killed does, and returns the server's process.
    #[cfg(feature = "testing")]
    pub(crate) fn left(self) -> Process {
        self.process
    }
}

/// Makes the folder `folder` where it is absent, and those above it, for this user alone.
fn make(folder: &Path) -> Result<(), NotStarted> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
        .map_err(|error| NotStarted::folder(folder, &error))
}
