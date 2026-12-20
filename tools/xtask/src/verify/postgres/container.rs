// SPDX-License-Identifier: Apache-2.0
//! The container of a throwaway Postgres, by Docker's client: its image's pull, its start with a password made for the run, its address, the askings whether its server answers, and its removal.
//!
//! From <https://github.com/multistable/munus> at 360605d77cbefd7af2b0ad92eb6a412a4a1fc672, its `tools/xtask/src/stages/nextest/containers.rs` and `postgres.rs`, by The munus Authors.

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use super::{
    ATTEMPTS, DATABASE, FIX, GONE, HOPELESS, IMAGE, LIMIT, PAUSE, PORT, PULLS, READY, USER,
};
use crate::finding::Failure;
use crate::pins;
use crate::tool::{self, Unanswered, asked, asked_with};

/// Pulls the pinned image, removes a container of an earlier run by the name `name`, starts the server with a password made for the run and waits until it answers. Returns the image and the address that the tests take, which holds the password.
pub(super) fn up(place: (&Path, &OsStr), name: &str) -> Result<(String, String), Failure> {
    let images = pins::images(place.0)?;
    let image = images.into_iter().find(|image| image.name == IMAGE);
    let Some(image) = image.map(|image| image.reference) else {
        let what = format!("`{}` pins no image `{IMAGE}`", pins::FILE);
        return Err(Failure::new("xtask", &what, "pin it there by its digest"));
    };
    pulled(place, &image)?;
    let password = password()?;
    // A container of a run that was killed holds the name: what is not there, Docker does not remove, and says so.
    let left = ["docker", "rm", "--force", name];
    if let Err(Unanswered::Stopped(limit)) = asked(place, "postgres-left", &left, LIMIT) {
        return Err(outlasted(&left, limit));
    }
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
        "POSTGRES_PASSWORD",
        "--env",
        &format!("POSTGRES_USER={USER}"),
        "--env",
        &format!("POSTGRES_DB={DATABASE}"),
        "--tmpfs",
        "/var/lib/postgresql/data",
        &image,
    ];
    // Docker's client takes the password from its own variables, so no program's arguments hold it.
    let secret = [("POSTGRES_PASSWORD", password.as_str())];
    let ran = asked_with(place, "postgres-run", (&run, &secret), LIMIT);
    said(ran, &run)?;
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
        format!("postgresql://{USER}:{password}@127.0.0.1:{address}/{DATABASE}"),
    ))
}

/// Pulls `image` where Docker does not hold it: up to [`PULLS`] tries, [`PAUSE`] seconds apart, but one where Docker's words say that no try can succeed. Pinned by its digest, an image that Docker holds cannot have changed.
fn pulled(place: (&Path, &OsStr), image: &str) -> Result<(), Failure> {
    let held = ["docker", "image", "inspect", "--format", "{{.Id}}", image];
    match asked(place, "postgres-image", &held, LIMIT) {
        Ok(_) => return Ok(()),
        Err(Unanswered::Absent) => return Err(absent()),
        Err(Unanswered::Stopped(limit)) => return Err(outlasted(&held, limit)),
        Err(Unanswered::Said(_)) => {}
    }
    let pull = ["docker", "pull", "--quiet", image];
    let mut tries = 0;
    loop {
        tries += 1;
        let why = match asked(place, "postgres-pull", &pull, LIMIT * 10) {
            Ok(_) => return Ok(()),
            Err(Unanswered::Absent) => return Err(absent()),
            Err(Unanswered::Stopped(limit)) => return Err(outlasted(&pull, limit)),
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

/// Holds that the server of the container `name` answers over TCP within [`ATTEMPTS`] askings, each of [`READY`] seconds at most, and stops at once where an asking outlasts that or the container is gone.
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
        match asked(place, "postgres-ready", &ask, READY) {
            Ok(_) => return Ok(()),
            Err(Unanswered::Stopped(limit)) => return Err(outlasted(&ask, limit)),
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
pub(super) fn removed(place: (&Path, &OsStr), name: &str) -> Result<(), Failure> {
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
        Unanswered::Stopped(limit) => outlasted(words, limit),
        Unanswered::Said(why) => {
            let what = format!("`{}` did not succeed: {why}", words.join(" "));
            Failure::new("docker", &what, FIX)
        }
    })
}

/// Returns the failure of a call to Docker that ran for its `limit`, which ends the start.
fn outlasted(words: &[&str], limit: u64) -> Failure {
    let what = format!(
        "`{}` ran for its limit of {limit} s, and was stopped; a call that outlasts its limit ends the start",
        words.join(" ")
    );
    Failure::new("docker", &what, FIX)
}

/// Returns a password made for the run: 16 bytes of the system's randomness, in hex, which an address holds as they are.
fn password() -> Result<String, Failure> {
    let mut bytes = [0_u8; 16];
    let read = File::open("/dev/urandom").and_then(|mut random| random.read_exact(&mut bytes));
    read.map_err(|error| {
        let what = format!("`/dev/urandom` cannot be read, for a password: {error}");
        Failure::new(
            "xtask",
            &what,
            "run it on a system that gives its randomness there",
        )
    })?;
    Ok(bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    }))
}

/// Returns the failure of a machine with no `docker` on `PATH`.
fn absent() -> Failure {
    Failure::new("docker", "no `docker` is on `PATH`", FIX)
}
