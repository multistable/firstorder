// SPDX-License-Identifier: Apache-2.0
//! The two locks of a data folder, which say who uses it: `caller.lock`, that a caller lives, and `server.lock`, that a server does.
//!
//! A lock of this kind belongs to the open file, and so to every process that holds that file open; the system frees it once the last of them has ended, however it ended. So a free lock is proof, where a process id in a file is none.

use std::fs::{self, File, TryLockError};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use super::cluster::CLUSTER;
use super::not_started::NotStarted;
use super::process::interrupt;

/// Takes the lock that a caller holds on the data folder `data` for as long as it uses it.
///
/// # Errors
///
/// [`NotStarted::InUse`] where another caller holds it.
pub(crate) fn caller(data: &Path) -> Result<File, NotStarted> {
    taken(data, "caller.lock")?.ok_or_else(|| in_use(data))
}

/// Takes the lock that a server of the data folder `data` holds, through its standard input, for as long as it or a process that it started lives. The caller holds [`caller`]'s lock, so whatever holds this one outlived a caller that is gone. Such a server is asked to end, and waited for at the lock.
///
/// # Errors
///
/// [`NotStarted::InUse`] where the lock is held and the cluster names no living process to ask: a caller was killed as the cluster was made, or a moment after it started the server. What it left ends, or names itself, soon after.
pub(crate) fn server(data: &Path) -> Result<File, NotStarted> {
    if let Some(lock) = taken(data, "server.lock")? {
        return Ok(lock);
    }
    // The first line of this file is the id of the cluster's server, which writes the file as it
    // starts and removes it as it ends. That is known of Postgres by memory, as is that its
    // server ends quickly, with nothing lost that was committed, at the signal sent here.
    let process = fs::read_to_string(data.join(CLUSTER).join("postmaster.pid"))
        .ok()
        .and_then(|text| text.lines().next()?.trim().parse::<u32>().ok())
        .ok_or_else(|| in_use(data))?;
    interrupt(process).map_err(|_| in_use(data))?;

    let lock = open(data, "server.lock")?;
    lock.lock()
        .map_err(|error| NotStarted::folder(data, &error))?;
    Ok(lock)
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
