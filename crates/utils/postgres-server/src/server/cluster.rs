// SPDX-License-Identifier: Apache-2.0
//! The cluster of a data folder: which major version wrote it, and its making, once.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use super::not_started::NotStarted;
use super::programs::Programs;
use crate::builds;

/// The name of the cluster's folder in the data folder.
const CLUSTER: &str = "pgdata";

/// Returns the folder of the cluster of the data folder `data`: its whole path, with its links resolved, so that two spellings of one folder are one. A server is given it, and a leftover is known by it.
///
/// # Errors
///
/// The machine's error where no cluster stands there.
pub(crate) fn folder(data: &Path) -> io::Result<PathBuf> {
    fs::canonicalize(data.join(CLUSTER))
}

/// Checks that the data folder `data` holds no cluster, or one that the pinned major version of Postgres wrote. It writes nothing.
///
/// # Errors
///
/// [`NotStarted::AnotherMajor`] where another major version wrote it.
pub(crate) fn check(data: &Path) -> Result<(), NotStarted> {
    let written = match fs::read_to_string(data.join(CLUSTER).join("PG_VERSION")) {
        Ok(written) => written.trim().to_owned(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(NotStarted::folder(data, &error)),
    };
    if written == builds::major() {
        return Ok(());
    }
    Err(NotStarted::AnotherMajor {
        folder: data.to_owned(),
        written,
        pinned: builds::major().to_owned(),
    })
}

/// Returns the [`folder`] of the cluster of the data folder `data`, which `programs` make where there is none. It takes its name in one move, once it is whole, so that a making that was cut off is never taken for a cluster; what such a one left is removed first. `lock` is the server's lock, which the program that makes the cluster holds as a server does.
///
/// # Errors
///
/// [`NotStarted::Ended`] and [`NotStarted::NotRun`] where the program did not make it; [`NotStarted::Folder`] where the machine did not let the data folder be written.
pub(crate) fn made(data: &Path, programs: &Programs, lock: &File) -> Result<PathBuf, NotStarted> {
    let unwritten = |error: io::Error| NotStarted::folder(data, &error);
    let cluster = data.join(CLUSTER);
    if cluster.try_exists().map_err(unwritten)? {
        return folder(data).map_err(unwritten);
    }
    let new = data.join("pgdata.new");
    match fs::remove_dir_all(&new) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(unwritten(error)),
        Ok(()) | Err(_) => {}
    }
    programs.make(&new, lock.try_clone().map_err(unwritten)?)?;
    fs::rename(&new, &cluster).map_err(unwritten)?;
    // A person's data stands in it from now on, so its name is on the disk before it is used. The
    // program that made it has flushed what is in it, as Postgres's own documentation says of it.
    File::open(data)
        .and_then(|folder| folder.sync_all())
        .map_err(unwritten)?;
    folder(data).map_err(unwritten)
}
