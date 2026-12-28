// SPDX-License-Identifier: Apache-2.0
//! The folders of one test's server, whose cache folder holds a build of stand-ins: two small programs of the repository, `stand-in/bin/`, which do as this crate expects of Postgres's own and write down what they were given. No program of a real build is started, and none is fetched.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use nix::unistd::Uid;
use uuid::Uuid;

use crate::archive::Archive;
use crate::fetch::Over;
use crate::folders::Folders;
use crate::platform::NoBuild;
use crate::server::{NotStarted, Process, Server};
use crate::test_cache::TestCache;

/// The build's name in the cache folder.
const BUILD: &str = "postgresql-stand-in";

/// The name of another build in the cache folder, which is the same stand-ins.
const ANOTHER: &str = "postgresql-another-stand-in";

/// The variables that a shell sets for itself, which the program that started it did not give.
const OF_THE_SHELL: [&str; 4] = ["OLDPWD=", "PWD=", "SHLVL=", "_="];

/// The folders of one test's server, `cache`, `data` and `socket`, under a folder of the test's own in `/tmp`, whose path is short enough for a socket on every system. It is removed with all that it holds when the value drops.
///
/// The stand-ins write in the test's folder: a line of `ran` for each thing that they do, and the words and the variables that each was given. The file `told` there says how they fail, or `say the group`, at which the server writes down its process group too.
#[derive(Debug)]
pub struct TestFolders {
    /// The test's folder.
    root: TestCache,
    /// The folders of its server.
    folders: Folders,
}

impl TestFolders {
    /// Makes the test's folder, with the two builds of stand-ins in its cache folder. The data folder and the socket folder are absent.
    ///
    /// # Errors
    ///
    /// The machine's error where a folder cannot be made.
    pub fn new() -> io::Result<Self> {
        let digits: String = Uuid::new_v4()
            .simple()
            .to_string()
            .chars()
            .take(12)
            .collect();
        let root = TestCache::at(PathBuf::from(format!("/tmp/fo-pg-{digits}")))?;
        let folder = |name| root.path().join(name);
        let folders = Folders {
            cache: folder("cache"),
            data: folder("data"),
            socket: folder("socket"),
        };
        fs::create_dir(&folders.cache)?;
        let stand_in = concat!(env!("CARGO_MANIFEST_DIR"), "/src/test_folders/stand-in");
        symlink(stand_in, folders.cache.join(BUILD))?;
        symlink(stand_in, folders.cache.join(ANOTHER))?;
        root.write("told", b"")?;
        Ok(Self { root, folders })
    }

    /// Returns the folders of the server.
    #[must_use]
    pub const fn folders(&self) -> &Folders {
        &self.folders
    }

    /// Returns the folder that they stand in, whose files a test names from it, as `data/pgdata/PG_VERSION`.
    #[must_use]
    pub const fn root(&self) -> &TestCache {
        &self.root
    }

    /// Starts a server in the folders, as [`Server::start`] does, with the build of stand-ins.
    ///
    /// # Errors
    ///
    /// What [`Server::start`] answers. A build that does not stand is asked for at an address of this machine at which nothing answers.
    pub fn start(&self) -> Result<Server, NotStarted> {
        self.start_in(&self.folders)
    }

    /// Does as [`Self::start`], in `folders`.
    ///
    /// # Errors
    ///
    /// What [`Self::start`] answers.
    pub fn start_in(&self, folders: &Folders) -> Result<Server, NotStarted> {
        Server::start_by(Uid::from_raw(501), folders, Ok(archive(BUILD)))
    }

    /// Does as [`Self::start`], with another build, as a program that pins a newer one does.
    ///
    /// # Errors
    ///
    /// What [`Self::start`] answers.
    pub fn start_with_another_build(&self) -> Result<Server, NotStarted> {
        Server::start_by(Uid::from_raw(501), &self.folders, Ok(archive(ANOTHER)))
    }

    /// Does as [`Self::start`], for the user root.
    ///
    /// # Errors
    ///
    /// What [`Self::start`] answers.
    pub fn start_as_root(&self) -> Result<Server, NotStarted> {
        Server::start_by(Uid::from_raw(0), &self.folders, Ok(archive(BUILD)))
    }

    /// Does as [`Self::start`], on a machine that has no build, for the reason `why`.
    ///
    /// # Errors
    ///
    /// What [`Self::start`] answers.
    pub fn start_with_no_build(&self, why: NoBuild) -> Result<Server, NotStarted> {
        Server::start_by(Uid::from_raw(501), &self.folders, Err(why))
    }

    /// Takes the build's folder out of the cache folder, and returns the path that it had.
    ///
    /// # Errors
    ///
    /// The machine's error where it cannot be taken out.
    pub fn take_the_build_out(&self) -> io::Result<PathBuf> {
        let build = self.build();
        fs::remove_file(&build)?;
        Ok(build)
    }

    /// Returns the build's folder in the cache folder.
    #[must_use]
    pub fn build(&self) -> PathBuf {
        self.folders.cache.join(BUILD)
    }

    /// Makes the folder at `name` in the test's folder, and those above it.
    ///
    /// # Errors
    ///
    /// The machine's error where it cannot be made.
    pub fn make(&self, name: &str) -> io::Result<()> {
        fs::create_dir_all(self.root.path().join(name))
    }

    /// Makes a link at `name` in the test's folder to what stands at `to` there.
    ///
    /// # Errors
    ///
    /// The machine's error where it cannot be made.
    pub fn link(&self, name: &str, to: &str) -> io::Result<()> {
        symlink(self.root.path().join(to), self.root.path().join(name))
    }

    /// Returns the whole path of what stands at `name` in the test's folder, with its links resolved, since `/tmp` is itself a link on macOS.
    ///
    /// # Errors
    ///
    /// The machine's error where nothing stands there.
    pub fn resolved(&self, name: &str) -> io::Result<PathBuf> {
        fs::canonicalize(self.root.path().join(name))
    }

    /// Returns whether anything stands at `name` in the test's folder.
    #[must_use]
    pub fn holds(&self, name: &str) -> bool {
        self.root.path().join(name).exists()
    }

    /// Removes the file at `name` in the test's folder.
    ///
    /// # Errors
    ///
    /// The machine's error where no file stands there.
    pub fn remove(&self, name: &str) -> io::Result<()> {
        fs::remove_file(self.root.path().join(name))
    }

    /// Returns the lines of the file at `name` in the test's folder, or none where no file stands there.
    ///
    /// # Errors
    ///
    /// The machine's error where the file cannot be read.
    pub fn lines(&self, name: &str) -> io::Result<Vec<String>> {
        if !self.holds(name) {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(self.root.path().join(name))?;
        Ok(text.lines().map(|line| line.trim().to_owned()).collect())
    }

    /// Returns the environment that `program` was given, a variable to a line, in the order of their bytes, without what its shell sets for itself.
    ///
    /// # Errors
    ///
    /// The machine's error where it cannot be read.
    pub fn environment(&self, program: &str) -> io::Result<Vec<String>> {
        let mut lines = self.lines(&format!("{program}.environment"))?;
        lines.retain(|line| !OF_THE_SHELL.iter().any(|name| line.starts_with(name)));
        lines.sort();
        Ok(lines)
    }

    /// Returns what stands in the data folder, in the order of the paths: each path, when it last changed, and what a file holds.
    ///
    /// # Errors
    ///
    /// The machine's error where one cannot be read.
    pub fn data(&self) -> io::Result<Vec<(PathBuf, SystemTime, Vec<u8>)>> {
        let mut found = Vec::new();
        look(&self.folders.data, &mut found)?;
        found.sort();
        Ok(found)
    }
}

/// Returns the archive of the build of stand-ins of the name `name`, which fits nothing. It is asked for at an address of this machine that no program listens on, so that a build which is missing by a fault of a test is fetched from nowhere.
fn archive(name: &str) -> Archive {
    Archive {
        name: name.to_owned(),
        size: 0,
        digest: String::new(),
        address: "http://127.0.0.1:1/postgresql-stand-in.tar.gz".to_owned(),
        over: Over::PlainHttp,
    }
}

/// Adds to `found` the folder `folder` and what stands in it.
fn look(folder: &Path, found: &mut Vec<(PathBuf, SystemTime, Vec<u8>)>) -> io::Result<()> {
    found.push((
        folder.to_owned(),
        fs::metadata(folder)?.modified()?,
        Vec::new(),
    ));
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            look(&path, found)?;
        } else {
            let changed = fs::metadata(&path)?.modified()?;
            let bytes = fs::read(&path)?;
            found.push((path, changed, bytes));
        }
    }
    Ok(())
}

/// A server that lives on after its caller, as one whose caller was killed does: nobody holds the caller's lock, and the server holds its own. It is ended when the value drops, if it still runs.
#[derive(Debug)]
pub struct Leftover {
    /// The server's process.
    process: Process,
}

impl Leftover {
    /// Lets go of the data folder of `server`, and leaves the server running.
    #[must_use]
    pub fn of(server: Server) -> Self {
        Self {
            process: server.left(),
        }
    }

    /// Returns the id of the server's process.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.process.id()
    }

    /// Returns whether the server has ended.
    ///
    /// # Errors
    ///
    /// The system's error where it cannot say.
    pub fn ended(&mut self) -> io::Result<bool> {
        self.process.ended()
    }
}
