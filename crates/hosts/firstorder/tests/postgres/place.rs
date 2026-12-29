// SPDX-License-Identifier: Apache-2.0
//! Where a test's server stands: the build, which the cache folder holds before the tests run; the folders of the test's own; and what the test reads there of the server.

use std::env;
use std::ffi::OsStr;
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use pg::{Address, Database, Fit, Timeouts};
use postgres_server::{Archive, Folders, Platform, cache_folder};

/// The variable by which a person, or CI, asks for the tests that start a server: the one that the check `server` of `members.toml` asks for.
const ASKS: &str = "FIRSTORDER_TEST_POSTGRES_SERVER";

/// The one value of it that asks, as `cargo xtask verify` reads it.
const YES: &str = "yes";

/// What puts the build in the cache folder.
const FETCH: &str = "cargo run --locked --package firstorder-postgres-server --example build";

/// How long a connection waits for a lock, and how long its transaction may sit idle: no test here waits out either.
const WAIT: Duration = Duration::from_secs(10);

/// Returns whether `set`, which is what [`ASKS`] holds, asks for the tests that start a server.
pub(crate) fn asked(set: Option<&OsStr>) -> bool {
    set.is_some_and(|set| set == YES)
}

/// Returns the folder of the build for this machine, in the cache folder. Every start of a program of the build takes its path from here, so this is where a test fails that nobody asked for, whatever command runs it, before anything is looked at. It fetches nothing, and fails the test too where no build stands.
pub(crate) fn build() -> PathBuf {
    assert!(
        asked(env::var_os(ASKS).as_deref()),
        "this test starts programs that somebody else compiled, and runs only where it is asked for: `{ASKS}={YES} cargo xtask verify --tests --member crates --crates firstorder`"
    );
    let cache = cache_folder(
        "firstorder",
        env::consts::OS,
        env::var_os("XDG_CACHE_HOME").as_deref().map(Path::new),
        env::var_os("HOME").as_deref().map(Path::new),
    )
    .expect("the environment names a folder for a cache");
    let build = cache.join(Archive::of(Platform::here().unwrap()).name());
    assert!(
        build.is_dir(),
        "no build of Postgres stands at `{}`, and no test fetches one: run `{FETCH}`, and then the tests again",
        build.display()
    );
    build
}

/// Returns the folders of a server whose data and socket stand in `root`.
pub(crate) fn folders(root: &Path) -> Folders {
    Folders {
        cache: build().parent().unwrap().to_owned(),
        data: root.join("data"),
        socket: root.join("socket"),
    }
}

/// The place of one test's server: a folder of its own in `/tmp`, whose path is short enough for a socket. It is removed when the value drops, so a test makes it before it starts a server; a server that a failed test leaves then ends by itself within minutes, once it finds its cluster gone. A test that a signal ends, at its limit or by a person's Ctrl-C, drops nothing: its server, which leads a process group of its own, runs on, and its folder stays, and no later start finds either, since each test draws a name of its own. A person ends such a server by removing its folder, while no test runs.
pub(crate) struct Place {
    /// The test's folder.
    root: PathBuf,
    /// The folders of its server.
    folders: Folders,
}

impl Place {
    /// Makes the folder, which holds nothing yet.
    pub(crate) fn new() -> Self {
        // Six bytes are drawn, so twelve digits.
        let mut drawn = [0; 8];
        getrandom::fill(&mut drawn[2..]).unwrap();
        let root = PathBuf::from(format!("/tmp/fo-pg-{:012x}", u64::from_be_bytes(drawn)));
        let folders = folders(&root);
        fs::create_dir(&root).unwrap();
        Self { root, folders }
    }

    /// Returns the test's folder.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// Returns the folders of the server.
    pub(crate) fn folders(&self) -> &Folders {
        &self.folders
    }

    /// Returns the folder of the server's cluster.
    pub(crate) fn cluster(&self) -> PathBuf {
        self.folders.data.join("pgdata")
    }

    /// Returns the lines of the file by which the cluster names its running server.
    pub(crate) fn named(&self) -> Vec<String> {
        let text = fs::read_to_string(self.cluster().join("postmaster.pid")).unwrap();
        text.lines().map(|line| line.trim().to_owned()).collect()
    }

    /// Returns the id of the running server's process, as the cluster names it.
    pub(crate) fn process(&self) -> String {
        self.named().remove(0)
    }

    /// Returns the names of what stands in the socket folder.
    pub(crate) fn sockets(&self) -> Vec<String> {
        let entries = fs::read_dir(&self.folders.socket).unwrap();
        entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    }

    /// Returns whether a process holds the server's lock, as [`is_served`] reads it.
    pub(crate) fn is_served(&self) -> bool {
        is_served(&self.folders.data)
    }

    /// Waits until no process holds the server's lock.
    pub(crate) fn let_go(&self) {
        lock(&self.folders.data).lock().unwrap();
    }
}

/// Opens the file in the data folder `data` whose lock a server holds through its standard input.
fn lock(data: &Path) -> File {
    File::open(data.join("server.lock")).unwrap()
}

/// Returns whether a process holds the lock of the server whose data folder is `data`: its caller keeps no copy, so it is the server, or a process that the server started. A lock that cannot be asked for fails the test, and is never read as held.
pub(crate) fn is_served(data: &Path) -> bool {
    match lock(data).try_lock() {
        Ok(()) => false,
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(error)) => panic!("the lock cannot be asked for: {error}"),
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Opens the database at `address`.
pub(crate) async fn opened(address: &str) -> Database {
    let timeouts = Timeouts {
        lock: WAIT,
        idle: WAIT,
    };
    let address = Address::read(address).unwrap();
    Database::open(&address, timeouts).await.unwrap()
}

/// What [`fits`] returns of a database that keeps the program's tables.
pub(crate) const KEPT: [Fit; 3] = [Fit::Fits, Fit::Fits, Fit::Fits];

/// Returns whether `database` keeps what the migrations of access, of the board and of the flow wrote.
pub(crate) async fn fits(database: &Database) -> [Fit; 3] {
    [
        access_infrastructure::fits(database).await.unwrap(),
        board_infrastructure::fits(database).await.unwrap(),
        flow_infrastructure::fits(database).await.unwrap(),
    ]
}
