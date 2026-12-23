// SPDX-License-Identifier: Apache-2.0
//! A throwaway Postgres for the tests that need one: those of the member that holds the crate [`CRATE`], whose helper every test of a store takes its database from.
//!
//! Where a run owes that member's tests and the caller has not set [`VARIABLE`], the run takes the checkout's lock, [`LOCK`], and starts a container of the image that `tools/xtask/tools.toml` pins by its digest, beside the lints: published on the loopback address alone, with its data in memory and a password made for the run from the system's randomness, which Docker's client is given in its variables and the tests in the address: so no other process of the machine can log in as its superuser. The door masks the password in every line of a check that it quotes, so that no line that it prints holds it; the log that a check leaves under `target/xtask` holds what the check wrote. Before the member's first test check it waits until the server answers over TCP, and it gives the member's test checks the address in [`VARIABLE`], and the container's name in [`CONTAINER`]. It removes the container once every check has run, and where it is told to end; a container of an earlier run that was killed, which has the same name, it removes before it starts its own. It holds the lock until its container is gone, so that two runs of one checkout never remove each other's server: a second run waits, and says so; the system gives the lock back however a run ends. Each container carries the label [`CHECKOUT`], which names the checkout's folder. Once its own server answers, a run removes each container of this kind whose label names a folder that is gone and whose name is that folder's, and no other: the server of a checkout that still exists is left, and so is a container that carries no such label, which `verify` did not start or started before it labelled one. It says in a note what it removed, and why it could not list or remove one: a run is never failed for what another left. Where no server can be had, the checks that need one are not run, and are a failed tool, in words that say what to install, to try again or to set: no test is passed over. Where Cargo cannot list the crates, no run can tell which tests need a server, and no test check runs. A caller that sets [`VARIABLE`] gives its own server, and nothing is started. The member is read before the start and apart from it, so that only its test checks wait for the server, and the other members' checks run meanwhile.
//!
//! Every program that it runs has a limit, in a process group of its own, and a call that outlasts its limit ends the start: it is a failed tool, never tried again and never passed over. Whether the server answers is asked in one call, which waits inside the container until it does, and ends the start where the container stops or its limit runs out. So the start ends within the sum of its calls' limits, counted from when the run holds the lock, each call made once, whether a call never answers or fails just before its limit. As [`LIMITS`] gives them, that is 60 s each for the image's inspection, the removal of what an earlier run left, the start, its address and the wait for its server; and for the pulls, [`PULLS`] tries of 600 s with a pause of [`PAUSE`] s between two, 1810 s: 2110 s in all, and 60 s more to remove a container that did not answer. A second run of the checkout first waits at the lock, with no limit, for as long as the first holds it. The limits are handed to the start as one value, a limit for each call, so that a test gives a short one to the call that it never answers, and none that is answered races it.
//!
//! From <https://github.com/multistable/munus> at 360605d77cbefd7af2b0ad92eb6a412a4a1fc672, its `tools/xtask/src/stages/nextest/containers.rs` and `postgres.rs`, by The munus Authors.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread::JoinHandle;

use serde_json::Value;

use crate::finding::{Failure, Form};
use crate::tool::asked;

mod container;

use container::{labelled, removed, up};

/// The variable that gives the tests the address of their server: its maintenance database, as its superuser, with the password.
pub(crate) const VARIABLE: &str = crate::checks::queries::VARIABLE;

/// The variable that gives the test checks the name of the server's container, in which the check of the descriptions of queries runs `psql`.
const CONTAINER: &str = crate::checks::queries::CONTAINER;

/// The crate whose member's tests need a Postgres.
pub(crate) const CRATE: &str = "firstorder-pg";

/// The file whose lock a run that starts a server holds until its container is gone, from the root: one checkout's runs share the container's name.
const LOCK: &str = "target/xtask/postgres.lock";

/// The label that each container carries: the folder of the checkout whose run started it.
const CHECKOUT: &str = "firstorder.checkout";

/// How the name of each container begins: the hash of its checkout's build folder follows ([`named`]).
const NAMED: &str = "firstorder-verify-postgres-";

/// The image's name in `tools/xtask/tools.toml`.
const IMAGE: &str = "postgres";

/// The server's superuser, who may make databases and roles.
const USER: &str = "firstorder";

/// The maintenance database, which every server holds.
const DATABASE: &str = "postgres";

/// The port that the image's server listens on, inside its container.
const PORT: &str = "5432/tcp";

/// How many times the image's pull is tried: a registry drops a pull now and then, and a run should not fail on one.
const PULLS: u32 = 3;

/// The wait between two tries of a pull, in seconds, which `sleep` waits out: nothing in this tool sleeps.
const PAUSE: &str = "5";

/// What Docker says where no try of a pull can succeed: the registry holds no such image or digest; no daemon answers, in the words of the client before and since its version 29; or the user may not use the daemon's socket. Every other failure is tried again.
const HOPELESS: [&str; 4] = [
    "manifest unknown",
    "Cannot connect to the Docker daemon",
    "failed to connect to the docker API",
    "permission denied while trying to connect to the",
];

/// The seconds that each of the start's calls may run for: the program's are [`LIMITS`], and a test hands the start a short one for the call that it never answers.
#[derive(Clone, Copy)]
struct Limits {
    /// The inspection of the image.
    image: u64,
    /// A pull, which fetches the image.
    pull: u64,
    /// The removal of what an earlier run left.
    left: u64,
    /// The start.
    run: u64,
    /// The start's address.
    port: u64,
    /// The one wait inside the container until its server answers, which takes a local engine a few seconds.
    ready: u64,
    /// Any other call that asks Docker or Cargo something: the pause between two pulls, the removal of the container, or the list of crates.
    call: u64,
}

/// The limit of a call that asks Docker or Cargo something.
const CALL: u64 = 60;

/// The limits of every run: no variable and no flag sets them.
const LIMITS: Limits = Limits {
    image: CALL,
    pull: 600,
    left: CALL,
    run: CALL,
    port: CALL,
    ready: 60,
    call: CALL,
};

/// What to do where no server can be had.
const FIX: &str = "Install Docker and start it, so that `docker info` succeeds as you (on Linux, as a member of the group `docker`, or with a rootless engine) and `verify` starts a throwaway Postgres for the tests of `firstorder-pg` and of the board's store; or set `FIRSTORDER_TEST_POSTGRES_URL` to the address of a Postgres 16 whose user may make databases and roles";

/// What to do where Docker answered and its server did not, within the wait's limit.
const SLOW: &str = "Run it again, as a machine at work can start the server slowly; or set `FIRSTORDER_TEST_POSTGRES_URL` to the address of a Postgres 16 of your own whose user may make databases and roles";

/// The server that a run's tests take.
enum Server {
    /// The run owes no test of the member that holds [`CRATE`], or no crate is so named.
    Unneeded,
    /// The caller set [`VARIABLE`], and its own server is taken.
    Given,
    /// A container that the run started.
    Started(Container),
    /// None could be had, and why: the member's test checks do not run.
    Failed(Failure),
    /// Cargo could not list the crates, so the run cannot tell which tests need a server: no test check runs.
    Unread(Failure),
}

/// A container that a run started, whose server answers.
struct Container {
    /// The container's name.
    name: String,
    /// The image, by its digest.
    image: String,
    /// The address that the tests take.
    url: String,
    /// The password that the address holds, which no line that the door prints holds.
    password: String,
    /// The checkout's lock, held until the container is gone.
    lock: File,
}

/// The server, as a run starts it beside its checks: each check that needs it waits for it.
pub(crate) struct Starting {
    /// The member whose test checks take the server, where the run owes them.
    member: Option<String>,
    /// The thread that starts it, until a check has waited for it.
    thread: Mutex<Option<JoinHandle<Server>>>,
    /// The server, once a check has waited for it.
    server: OnceLock<Server>,
}

impl Starting {
    /// Reads which member needs a server, and starts it, from `root` with the programs of `path`, where that member is one of `testing`, those whose test checks run, and the caller gave none.
    pub(crate) fn new((root, path): (&Path, &OsStr), testing: &[String]) -> Self {
        let read = if testing.is_empty() {
            Ok(None)
        } else {
            holder((root, path))
        };
        let (member, known) = match read {
            Err(failure) => (None, Some(Server::Unread(failure))),
            Ok(Some(member)) if testing.contains(&member) => (Some(member), None),
            Ok(_) => (None, Some(Server::Unneeded)),
        };
        let given = std::env::var_os(VARIABLE).is_some_and(|set| !set.is_empty());
        let known = known.or_else(|| given.then_some(Server::Given));
        let thread = known.is_none().then(|| {
            let place: (PathBuf, OsString) = (root.to_owned(), path.to_owned());
            std::thread::spawn(move || started((&place.0, &place.1), LIMITS))
        });
        Self {
            member,
            thread: Mutex::new(thread),
            server: known.map_or_else(OnceLock::new, OnceLock::from),
        }
    }

    /// Returns the server, once it answers or could not be had.
    fn server(&self) -> &Server {
        self.server.get_or_init(|| {
            let mut thread = self.thread.lock().unwrap_or_else(PoisonError::into_inner);
            let joined = thread.take().map(JoinHandle::join);
            let joined =
                joined.map(|one| one.unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
            joined.unwrap_or(Server::Unneeded)
        })
    }

    /// Returns the variables that a test check of `member` takes: none at once for a member that needs no server, and else once the server answers, its address and, where the run started it, its container's name; or, where it needs one and none could be had, the failure that the check is.
    pub(crate) fn given(&self, member: &str) -> Result<Vec<(&'static str, &str)>, Failure> {
        // Where the crates cannot be listed, no member's tests can be told to need no server: none runs without one.
        if let Some(Server::Unread(failure)) = self.server.get() {
            return Err(failure.clone());
        }
        if self.member.as_deref() != Some(member) {
            return Ok(Vec::new());
        }
        match self.server() {
            Server::Started(started) => Ok(vec![
                (VARIABLE, started.url.as_str()),
                (CONTAINER, started.name.as_str()),
            ]),
            Server::Failed(failure) => Err(failure.clone()),
            Server::Unneeded | Server::Given | Server::Unread(_) => Ok(Vec::new()),
        }
    }

    /// Returns what no line that the door quotes of a check may hold: the password of the server that the run started, once it answers.
    pub(crate) fn hidden(&self) -> Vec<&str> {
        match self.server.get() {
            Some(Server::Started(started)) => vec![started.password.as_str()],
            Some(Server::Unneeded | Server::Given | Server::Failed(_) | Server::Unread(_))
            | None => Vec::new(),
        }
    }

    /// Removes the container that the run started, once every check has run, and gives the checkout's lock back. Returns what the run's note says of the server that the tests took, and the failure of the removal. The failure of the list of crates the test checks carry.
    pub(crate) fn ended(self, place: (&Path, &OsStr)) -> (Option<String>, Option<Failure>) {
        self.server();
        let member = self.member.unwrap_or_default();
        match self.server.into_inner().unwrap_or(Server::Unneeded) {
            Server::Unneeded | Server::Failed(_) | Server::Unread(_) => (None, None),
            Server::Given => (
                Some(format!(
                    "the tests of `{member}` ran on the Postgres of `{VARIABLE}`, which the caller gave"
                )),
                None,
            ),
            Server::Started(started) => {
                let removal = removed(place, &started.name, LIMITS.call).err();
                drop(started.lock);
                let after = if removal.is_none() {
                    " and then removed"
                } else {
                    ""
                };
                let note = format!(
                    "the tests of `{member}` ran on a throwaway Postgres of `{}`, which `verify` started{after}",
                    started.image
                );
                (Some(note), removal)
            }
        }
    }
}

/// Starts a container of the pinned image, each call within its limit of `limits`, and returns it once its server answers over TCP.
fn started(place: (&Path, &OsStr), limits: Limits) -> Server {
    let lock = match locked(place.0) {
        Ok(lock) => lock,
        Err(failure) => return Server::Failed(failure),
    };
    let name = named(place.0);
    match up(place, &name, limits) {
        Ok((image, url, password)) => {
            swept(place, &name, limits.call);
            Server::Started(Container {
                name,
                image,
                url,
                password,
                lock,
            })
        }
        Err(failure) => {
            // What could not be removed, the next run removes.
            let _ = removed(place, &name, limits.call);
            drop(lock);
            Server::Failed(failure)
        }
    }
}

/// Removes each container that a run of a checkout that is gone left behind: one whose label names a folder that no longer exists, and whose name is that folder's. Leaves `own`, the run's own, and every other. Says in a note what it removed, and why it could not list or remove one, each call within `limit` seconds.
fn swept(place: (&Path, &OsStr), own: &str, limit: u64) {
    let left = match labelled(place, limit) {
        Ok(left) => left,
        Err(failure) => {
            let why = failure.print(Form::Text);
            return noted(&format!(
                "the throwaway Postgres servers of checkouts that are gone could not be listed, so none was removed: {why}"
            ));
        }
    };
    for (name, folder) in left {
        // A folder that cannot be read may still be there: only one that the system says is not there is gone.
        let gone = folder.is_absolute() && matches!(folder.try_exists(), Ok(false));
        if name == own || !gone || named(&folder) != name {
            continue;
        }
        let shown = folder.display();
        noted(&match removed(place, &name, limit) {
            Ok(()) => format!(
                "removed the throwaway Postgres `{name}` of `{shown}`, a checkout that is gone"
            ),
            Err(failure) => format!(
                "the throwaway Postgres `{name}` of `{shown}`, a checkout that is gone, could not be removed: {}",
                failure.print(Form::Text)
            ),
        });
    }
}

/// Says `what` as a note on standard error, at once.
#[expect(
    clippy::print_stderr,
    reason = "the start runs beside the checks, and says what it removed as it removes it"
)]
fn noted(what: &str) {
    eprintln!("note: {what}");
}

/// Returns the checkout's lock, [`LOCK`], once no other run holds it; and says, while another does, that this one waits.
fn locked(root: &Path) -> Result<File, Failure> {
    let unlocked = |error: std::io::Error| {
        let what = format!("`{LOCK}` cannot be locked: {error}");
        Failure::new(
            "xtask",
            &what,
            "make `target/xtask` a folder that can be written to",
        )
    };
    let path = root.join(LOCK);
    let made = path.parent().map_or(Ok(()), fs::create_dir_all);
    let file = made.and_then(|()| {
        File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
    });
    let file = file.map_err(unlocked)?;
    match file.try_lock() {
        Ok(()) => return Ok(file),
        Err(TryLockError::Error(error)) => return Err(unlocked(error)),
        Err(TryLockError::WouldBlock) => waits(),
    }
    file.lock().map(|()| file).map_err(unlocked)
}

/// Says that the run waits for another run of the checkout, which holds [`LOCK`].
#[expect(
    clippy::print_stderr,
    reason = "a run that waits says so while it waits, which its report comes too late for"
)]
fn waits() {
    eprintln!(
        "note: waits for another run of this checkout, which holds `{LOCK}` until it has removed its throwaway Postgres"
    );
}

/// Returns the member that holds [`CRATE`], which is the top folder of its manifest as cargo lists the crates; none where no crate is so named. A repository with no `Cargo.toml` holds no crate.
fn holder(place: (&Path, &OsStr)) -> Result<Option<String>, Failure> {
    if !place.0.join("Cargo.toml").is_file() {
        return Ok(None);
    }
    let fails = |what: &str| {
        let what = format!(
            "the crates cannot be listed, so no run can tell whether a test needs a Postgres: {what}"
        );
        Failure::new(
            "cargo",
            &what,
            "run `cargo metadata --no-deps --locked`, and correct what it says",
        )
    };
    let words = [
        "cargo",
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--locked",
    ];
    let listed = asked(place, "postgres-crates", &words, LIMITS.call);
    let listed = listed.map_err(|why| fails(&why.to_string()))?;
    let listed: Value = serde_json::from_str(&listed).map_err(|error| fails(&error.to_string()))?;
    // Cargo says the root with its links followed, and so each path below it.
    let text = |of: &Value, key: &str| of.get(key).and_then(Value::as_str).map(str::to_owned);
    let top = text(&listed, "workspace_root").unwrap_or_default();
    let packages = listed.get("packages").and_then(Value::as_array);
    let mut named = packages.into_iter().flatten();
    let named = named.find(|package| text(package, "name").as_deref() == Some(CRATE));
    let manifest = named.and_then(|package| text(package, "manifest_path"));
    Ok(manifest.and_then(|manifest| {
        let below = manifest.strip_prefix(&top).unwrap_or(&manifest);
        let top = below.trim_start_matches('/').split('/').next()?;
        Some(top.to_owned())
    }))
}

/// Returns the container's name: the FNV-1a hash of the checkout's build folder, so that the runs of two checkouts on one machine each start their own, and one checkout's runs one.
fn named(root: &Path) -> String {
    let folder = root.join("target");
    let hash = folder
        .to_string_lossy()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        });
    format!("{NAMED}{hash:016x}")
}
