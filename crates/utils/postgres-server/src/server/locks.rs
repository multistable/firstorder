// SPDX-License-Identifier: Apache-2.0
//! The two locks of a data folder, which say who uses it: `caller.lock`, that a caller lives, and `server.lock`, that a server does.
//!
//! A lock of this kind belongs to the open file, and so to every process that holds that file open; the system frees it once the last of them has ended, however it ended. So a free lock is proof, where a process id in a file is none.

use std::fs::{self, File, TryLockError};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use super::cluster;
use super::not_started::NotStarted;
use super::process::{interrupt, serves};

/// Takes the lock that a caller holds on the data folder `data` for as long as it uses it.
///
/// # Errors
///
/// [`NotStarted::InUse`] where another caller holds it.
pub(crate) fn caller(data: &Path) -> Result<File, NotStarted> {
    taken(data, "caller.lock")?.ok_or_else(|| in_use(data))
}

/// Takes the lock that a server of the data folder `data` holds, through its standard input, for as long as it or a process that it started lives. The caller holds [`caller`]'s lock, so whatever holds this one outlived a caller that is gone. Where that is the cluster's server, it is asked to end, and waited for at the lock, with no limit.
///
/// # Errors
///
/// [`NotStarted::InUse`] where the lock is held and no process is known to be the cluster's server, and then none is asked: a caller was killed as the cluster was made, or a moment after it started the server, and what it left ends, or names itself, soon after; or the server was killed, and the processes that it started have not ended yet.
pub(crate) fn server(data: &Path) -> Result<File, NotStarted> {
    if let Some(lock) = taken(data, "server.lock")? {
        return Ok(lock);
    }
    let process = asked(data).ok_or_else(|| in_use(data))?;
    interrupt(process).map_err(|_| in_use(data))?;

    let lock = open(data, "server.lock")?;
    lock.lock()
        .map_err(|error| NotStarted::folder(data, &error))?;
    Ok(lock)
}

/// Returns the id of the process that serves the cluster of the data folder `data`, or none where that is in any doubt. The id that the cluster's `postmaster.pid` names proves nothing alone: the file of a server that was killed stays, and the system gives its number to another process; and the number that a server in a container writes is another process's outside it. So the words that the process was started with must name this cluster too.
fn asked(data: &Path) -> Option<u32> {
    let cluster = cluster::folder(data).ok()?;
    // The first line of this file is the id of the cluster's server, which writes the file as it
    // starts and removes it as it ends. The tests of a real build in the host hold it, and that its
    // first process keeps the words that it was started with.
    let text = fs::read_to_string(cluster.join("postmaster.pid")).ok()?;
    let process = text.lines().next()?.trim().parse().ok()?;
    serves(process, &cluster).then_some(process)
}

/// Returns the file `name` of `data`, locked, or none where another holds its lock.
fn taken(data: &Path, name: &str) -> Result<Option<File>, NotStarted> {
    let file = open(data, name)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(NotStarted::folder(data, &error)),
    }
}

/// Opens the file `name` of `data`, which it makes where it is absent. The file holds nothing.
fn open(data: &Path, name: &str) -> Result<File, NotStarted> {
    File::options()
        .read(true)
        .append(true)
        .create(true)
        .mode(0o600)
        .open(data.join(name))
        .map_err(|error| NotStarted::folder(data, &error))
}

/// Returns that the data folder `data` is in use.
fn in_use(data: &Path) -> NotStarted {
    NotStarted::InUse {
        folder: data.to_owned(),
    }
}
