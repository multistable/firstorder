// SPDX-License-Identifier: Apache-2.0
//! What the host takes from the machine that it runs on, each in one place: a runtime for the parts that wait on a socket, and the bytes that the host itself draws at random, with the ids made of them, each refused `bug` where the machine does not give it; and the folders of the person who runs the program, each of which may be missing. A file that others may not read, or not write, is read in [`private`]. The salts of the log's lines are drawn elsewhere, by the board's store as it appends each line.

pub(crate) mod private;

use std::ffi::OsString;
use std::path::PathBuf;
use std::str::FromStr;

use cli::Refused;
use tokio::runtime::{Builder, Runtime};

/// The folders of the person who runs the program, as the variables of its environment name them. Each is a path from the root: a variable that is not set, is empty or holds a relative path names none, as the specification of the base folders says of its own, so that no file of theirs is looked for below the working folder. [`Homes::read`] makes the value, and nothing else reads those variables.
#[derive(Default)]
pub(crate) struct Homes {
    /// The person's own folder, of `HOME`.
    pub(crate) home: Option<PathBuf>,
    /// The folder of their settings, of `XDG_CONFIG_HOME`.
    pub(crate) config: Option<PathBuf>,
    /// The folder of their data, of `XDG_DATA_HOME`, which macOS has no use for, as it has none for the next two.
    pub(crate) data: Option<PathBuf>,
    /// The folder of their caches, of `XDG_CACHE_HOME`.
    pub(crate) cache: Option<PathBuf>,
    /// The folder of what runs for them, of `XDG_RUNTIME_DIR`.
    pub(crate) runtime: Option<PathBuf>,
}

impl Homes {
    /// Reads the folders from the environment, of which `variable` gives the value of the variable that it is asked.
    pub(crate) fn read(variable: impl Fn(&'static str) -> Option<OsString>) -> Self {
        let named = |name| {
            let folder = variable(name).map(PathBuf::from);
            folder.filter(|folder| folder.is_absolute())
        };
        Self {
            home: named("HOME"),
            config: named("XDG_CONFIG_HOME"),
            data: named("XDG_DATA_HOME"),
            cache: named("XDG_CACHE_HOME"),
            runtime: named("XDG_RUNTIME_DIR"),
        }
    }
}

/// Returns the runtime that `builder` makes, with every driver that it has.
///
/// # Errors
///
/// `bug` where the runtime does not start.
pub(crate) fn runtime(mut builder: Builder) -> Result<Runtime, Box<Refused>> {
    builder
        .enable_all()
        .build()
        .map_err(|error| Refused::bug(&format!("The runtime did not start: {error}.")))
}

/// Returns `N` bytes drawn at random by the system.
///
/// # Errors
///
/// `bug` where the system gives none.
pub(crate) fn random<const N: usize>() -> Result<[u8; N], Box<Refused>> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|error| Refused::bug(&format!("The system gave no random bytes: {error}.")))?;
    Ok(bytes)
}

/// Returns an id drawn at random, of a sort that is a UUID, as an actor's and a grant's are.
///
/// # Errors
///
/// `bug` where the system gives no random bytes, or where the sort reads no UUID, which no caller meets.
pub(crate) fn drawn<I: FromStr>() -> Result<I, Box<Refused>> {
    let id = uuid::Builder::from_random_bytes(random()?).into_uuid();
    let read = id.to_string().parse();
    read.map_err(|_| Refused::bug("A random id did not read as an id of its sort."))
}
