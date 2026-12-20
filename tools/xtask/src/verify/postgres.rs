// SPDX-License-Identifier: Apache-2.0
//! A throwaway Postgres for the tests that need one: those of the member that holds the crate [`CRATE`], whose helper every test of a store takes its database from.
//!
//! Where a run owes that member's tests and the caller has not set [`VARIABLE`], the run takes the checkout's lock, [`LOCK`], and starts a container of the image that `tools/xtask/tools.toml` pins by its digest, beside the lints: published on the loopback address alone, with trust for every connection and its data in memory. Before the member's first test check it waits until the server answers over TCP, and it gives the member's test checks the address in [`VARIABLE`]. It removes the container once every check has run, and where it is told to end; a container of an earlier run that was killed, which has the same name, it removes before it starts its own. It holds the lock until its container is gone, so that two runs of one checkout never remove each other's server: a second run waits, and says so; the system gives the lock back however a run ends. A container left by a run that was killed in a checkout that is then deleted is removed by nobody. Where no server can be had, the checks that need one are not run, and are a failed tool, in words that say what to install or what to set: no test is passed over. A caller that sets [`VARIABLE`] gives its own server, and nothing is started. Every program it runs has a limit, in a process group of its own.
//!
//! From <https://github.com/multistable/munus> at 360605d77cbefd7af2b0ad92eb6a412a4a1fc672, its `tools/xtask/src/stages/nextest/containers.rs` and `postgres.rs`, by The munus Authors.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread::JoinHandle;

use serde_json::Value;

use crate::finding::Failure;
use crate::pins;
use crate::tool::{self, Unanswered, asked};

/// The variable that gives the tests the address of their server: its maintenance database, as its superuser.
pub(crate) const VARIABLE: &str = "FIRSTORDER_TEST_POSTGRES_URL";

/// The crate whose member's tests need a Postgres.
pub(crate) const CRATE: &str = "firstorder-pg";

/// The file whose lock a run that starts a server holds until its container is gone, from the root: one checkout's runs share the container's name.
const LOCK: &str = "target/xtask/postgres.lock";

/// The image's name in `tools/xtask/tools.toml`.
const IMAGE: &str = "postgres";

/// The server's superuser, who may make databases and roles.
const USER: &str = "firstorder";

/// The maintenance database, which every server holds.
const DATABASE: &str = "postgres";

/// The port that the image's server listens on, inside its container.
const PORT: &str = "5432/tcp";

/// How many times the server is asked whether it answers before the run gives up: each asking is a program run, which takes about a tenth of a second.
const ATTEMPTS: u32 = 600;

/// How many times the image's pull is tried: a registry drops a pull now and then, and a run should not fail on one.
const PULLS: u32 = 3;

/// The wait between two tries of a pull, in seconds, which `sleep` waits out: nothing in this tool sleeps.
const PAUSE: &str = "5";

/// What Docker says where no try of a pull can succeed: the registry holds no such image or digest, or no daemon answers. Every other failure is tried again.
const HOPELESS: [&str; 2] = ["manifest unknown", "Cannot connect to the Docker daemon"];

/// What Docker says where the container is no longer there to be asked, as when its server stopped: no other asking mends it.
const GONE: [&str; 2] = ["No such container", "is not running"];

/// The seconds that one program may run for; a pull, which fetches the image, may run for ten times as long.
const LIMIT: u64 = 60;

/// What to do where no server can be had.
const FIX: &str = "Install Docker and start it, so that `verify` starts a throwaway Postgres for the tests of `firstorder-pg`, or set `FIRSTORDER_TEST_POSTGRES_URL` to the address of a Postgres 16 whose user may make databases and roles";

/// The server that a run's tests take.
enum Server {
    /// The run owes no test of the member that holds [`CRATE`], or no crate is so named.
    Unneeded,
    /// The caller set [`VARIABLE`]. The member whose tests take its server.
    Given(String),
    /// A container that the run started.
    Started(Container),
    /// None could be had. The member whose test checks do not run, and why.
    Failed(String, Failure),
    /// Cargo could not list the crates, so the run cannot tell whether a test needs a server.
    Unread(Failure),
}

/// A container that a run started, whose server answers.
struct Container {
    /// The member whose tests take it.
    member: String,
    /// The container's name.
    name: String,
    /// The image, by its digest.
    image: String,
    /// The address that the tests take.
    url: String,
    /// The checkout's lock, held until the container is gone.
    lock: File,
}

/// The server, as a run starts it beside its checks: each check that needs it waits for it.
pub(crate) struct Starting {
    /// The thread that starts it, until a check has waited for it.
    thread: Mutex<Option<JoinHandle<Server>>>,
    /// The server, once a check has waited for it.
    server: OnceLock<Server>,
}

impl Starting {
    /// Starts the server, from `root` with the programs of `path`, where it is needed by the tests of a member of `testing`: those whose test checks run.
    pub(crate) fn new((root, path): (&Path, &OsStr), testing: Vec<String>) -> Self {
        let thread = (!testing.is_empty()).then(|| {
            let place: (PathBuf, OsString) = (root.to_owned(), path.to_owned());
            std::thread::spawn(move || started((&place.0, &place.1), &testing))
        });
        Self {
            thread: Mutex::new(thread),
            server: OnceLock::new(),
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

    /// Returns the variables that a test check of `member` takes, once the server answers; or, where the member needs a server and none could be had, the failure that the check is.
    pub(crate) fn given(&self, member: &str) -> Result<Vec<(&'static str, &str)>, Failure> {
        match self.server() {
            Server::Started(started) if started.member == member => {
                Ok(vec![(VARIABLE, started.url.as_str())])
            }
            Server::Failed(of, failure) if of == member => Err(failure.clone()),
            Server::Unneeded
            | Server::Given(_)
            | Server::Started(_)
            | Server::Failed(_, _)
            | Server::Unread(_) => Ok(Vec::new()),
        }
    }

    /// Removes the container that the run started, once every check has run. Returns what the run's note says of the server that the tests took, and the failure of a removal, or of the list of crates.
    pub(crate) fn ended(self, place: (&Path, &OsStr)) -> (Option<String>, Option<Failure>) {
        self.server();
        match self.server.into_inner().unwrap_or(Server::Unneeded) {
            Server::Unneeded | Server::Failed(_, _) => (None, None),
            Server::Unread(failure) => (None, Some(failure)),
            Server::Given(member) => (
                Some(format!(
                    "the tests of `{member}` ran on the Postgres of `{VARIABLE}`, which the caller gave"
                )),
                None,
            ),
            Server::Started(started) => (
                Some(format!(
                    "the tests of `{}` ran on a throwaway Postgres of `{}`, which `verify` started and then removed",
                    started.member, started.image
                )),
                {
                    let removal = removed(place, &started.name).err();
                    drop(started.lock);
                    removal
                },
            ),
        }
    }
}

/// Starts a container of the pinned image where the tests of a member of `testing` need one and the caller gave none, and returns it once its server answers over TCP.
fn started(place: (&Path, &OsStr), testing: &[String]) -> Server {
    let member = match holder(place) {
        Err(failure) => return Server::Unread(failure),
        Ok(Some(member)) if testing.contains(&member) => member,
        Ok(_) => return Server::Unneeded,
    };
    if std::env::var_os(VARIABLE).is_some_and(|set| !set.is_empty()) {
        return Server::Given(member);
    }
    let lock = match locked(place.0) {
        Ok(lock) => lock,
        Err(failure) => return Server::Failed(member, failure),
    };
    let name = named(place.0);
    match up(place, &name) {
        Ok((image, url)) => Server::Started(Container {
            member,
            name,
            image,
            url,
            lock,
        }),
        Err(failure) => {
            // What could not be removed, the next run removes.
            let _ = removed(place, &name);
            drop(lock);
            Server::Failed(member, failure)
        }
    }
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
    let listed = asked(place, "postgres-crates", &words, LIMIT);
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

/// Pulls the pinned image, removes a container of an earlier run by the name `name`, starts the server and waits until it answers. Returns the image and the address that the tests take.
fn up(place: (&Path, &OsStr), name: &str) -> Result<(String, String), Failure> {
    let images = pins::images(place.0)?;
    let image = images.into_iter().find(|image| image.name == IMAGE);
    let Some(image) = image.map(|image| image.reference) else {
        let what = format!("`{}` pins no image `{IMAGE}`", pins::FILE);
        return Err(Failure::new("xtask", &what, "pin it there by its digest"));
    };
    pulled(place, &image)?;
    // A container of a run that was killed holds the name: what is not there, Docker does not remove, and says so.
    let _ = asked(
        place,
        "postgres-left",
        &["docker", "rm", "--force", name],
        LIMIT,
    );
    tool::contained(name);
    let run = [
        "docker",
        "run",
        "--detach",
        "--rm",
        "--name",
        name,
        "--publish",
        "127.0.0.1::5432",
        "--env",
        "POSTGRES_HOST_AUTH_METHOD=trust",
        "--env",
        &format!("POSTGRES_USER={USER}"),
        "--env",
        &format!("POSTGRES_DB={DATABASE}"),
        "--tmpfs",
        "/var/lib/postgresql/data",
        &image,
    ];
    said(asked(place, "postgres-run", &run, LIMIT), &run)?;
    let port = ["docker", "port", name, PORT];
    let published = said(asked(place, "postgres-port", &port, LIMIT), &port)?;
    let mut lines = published.lines().map(str::trim);
    let Some(address) = lines.find_map(|line| line.strip_prefix("127.0.0.1:")) else {
        let what = format!(
            "`{}` gave no address on `127.0.0.1`: it printed `{}`",
            port.join(" "),
            published.trim()
        );
        return Err(Failure::new("docker", &what, FIX));
    };
    answered(place, name)?;
    Ok((
        image,
        format!("postgresql://{USER}@127.0.0.1:{address}/{DATABASE}"),
    ))
}

/// Pulls `image` where Docker does not hold it: up to [`PULLS`] tries, [`PAUSE`] seconds apart, but one where Docker's words say that no try can succeed. Pinned by its digest, an image that Docker holds cannot have changed.
fn pulled(place: (&Path, &OsStr), image: &str) -> Result<(), Failure> {
    let held = ["docker", "image", "inspect", "--format", "{{.Id}}", image];
    match asked(place, "postgres-image", &held, LIMIT) {
        Ok(_) => return Ok(()),
        Err(Unanswered::Absent) => return Err(absent()),
        Err(Unanswered::Said(_)) => {}
    }
    let pull = ["docker", "pull", "--quiet", image];
    let mut tries = 0;
    loop {
        tries += 1;
        let why = match asked(place, "postgres-pull", &pull, LIMIT * 10) {
            Ok(_) => return Ok(()),
            Err(Unanswered::Absent) => return Err(absent()),
            Err(Unanswered::Said(why)) => why,
        };
        let hopeless = HOPELESS.iter().any(|words| why.contains(words));
        if hopeless || tries >= PULLS {
            let after = if hopeless {
                ", which no other try mends"
            } else {
                ""
            };
            let what = format!(
                "`{}` failed in {tries} of {PULLS} tries{after}: {why}",
                pull.join(" ")
            );
            return Err(Failure::new("docker", &what, FIX));
        }
        let _ = asked(place, "postgres-pause", &["sleep", PAUSE], LIMIT);
    }
}

/// Holds that the server of the container `name` answers over TCP within [`ATTEMPTS`] askings, and stops at once where the container is gone.
fn answered(place: (&Path, &OsStr), name: &str) -> Result<(), Failure> {
    let ask = [
        "docker",
        "exec",
        name,
        "pg_isready",
        "--host",
        "127.0.0.1",
        "--username",
        USER,
        "--dbname",
        DATABASE,
        "--quiet",
    ];
    for _ in 0..ATTEMPTS {
        match asked(place, "postgres-ready", &ask, LIMIT) {
            Ok(_) => return Ok(()),
            Err(Unanswered::Said(why)) if GONE.iter().any(|words| why.contains(words)) => {
                let what =
                    format!("the container `{name}` stopped before its server answered: {why}");
                return Err(Failure::new("docker", &what, FIX));
            }
            Err(_) => {}
        }
    }
    let what = format!(
        "the Postgres of `{name}` did not answer `{}` in {ATTEMPTS} askings",
        ask.join(" ")
    );
    Err(Failure::new("docker", &what, FIX))
}

/// Removes the container `name`, and no longer removes it where the run is told to end.
fn removed(place: (&Path, &OsStr), name: &str) -> Result<(), Failure> {
    let words = ["docker", "rm", "--force", name];
    let ended = asked(place, "postgres-removed", &words, LIMIT);
    tool::released(name);
    ended.map(|_| ()).map_err(|why| {
        let what = format!("`{}` did not succeed: {why}", words.join(" "));
        let fix = format!("remove it by hand: `docker rm --force {name}`");
        Failure::new("docker", &what, &fix)
    })
}

/// Returns what a program of Docker printed where it succeeded, or the failure that it is.
fn said(ended: Result<String, Unanswered>, words: &[&str]) -> Result<String, Failure> {
    ended.map_err(|why| match why {
        Unanswered::Absent => absent(),
        Unanswered::Said(why) => {
            let what = format!("`{}` did not succeed: {why}", words.join(" "));
            Failure::new("docker", &what, FIX)
        }
    })
}

/// Returns the failure of a machine with no `docker` on `PATH`.
fn absent() -> Failure {
    Failure::new("docker", "no `docker` is on `PATH`", FIX)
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
    format!("firstorder-verify-postgres-{hash:016x}")
}
