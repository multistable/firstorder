// SPDX-License-Identifier: Apache-2.0
//! The container of a throwaway Postgres, by Docker's client: its image's pull, its start with a password made for the run and the labels that name its checkout and where the run saw it from, its address, the wait until its server answers, and its removal; and the containers that runs left behind, with the checkouts and the hosts that they name.
//!
//! From <https://github.com/multistable/munus> at 360605d77cbefd7af2b0ad92eb6a412a4a1fc672, its `tools/xtask/src/stages/nextest/containers.rs` and `postgres.rs`, by The munus Authors.

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use super::left::{host, labels};
use super::{
    CHECKOUT, DATABASE, FIX, HOPELESS, HOST, IMAGE, Limits, NAMED, PAUSE, PORT, PULLS, SLOW, USER,
};
use crate::finding::Failure;
use crate::pins;
use crate::tool::{self, Unanswered, asked, asked_with};

/// Pulls the pinned image, removes a container of an earlier run by the name `name`, starts the server with a password made for the run and the labels of [`labels`], which name the checkout and its host, and waits until it answers, each call within its limit of `limits`. Returns the image, the address that the tests take, and the password, which the address holds.
pub(super) fn up(
    place: (&Path, &OsStr),
    name: &str,
    limits: Limits,
) -> Result<(String, String, String), Failure> {
    let images = pins::images(place.0)?;
    let image = images.into_iter().find(|image| image.name == IMAGE);
    let Some(image) = image.map(|image| image.reference) else {
        let what = format!("`{}` pins no image `{IMAGE}`", pins::FILE);
        return Err(Failure::new("xtask", &what, "pin it there by its digest"));
    };
    pulled(place, &image, limits)?;
    let password = password()?;
    // A container of a run that was killed holds the name: what is not there, Docker does not remove, and says so.
    let left = ["docker", "rm", "--force", name];
    if let Err(Unanswered::Stopped(limit)) = asked(place, "postgres-left", &left, limits.left) {
        return Err(outlasted(&left, limit));
    }
    tool::contained(name);
    let (user, database) = (
        format!("POSTGRES_USER={USER}"),
        format!("POSTGRES_DB={DATABASE}"),
    );
    let labels = labels(place.0, host().as_deref());
    let labelled = labels.iter().flat_map(|label| ["--label", label.as_str()]);
    let starts = ["docker", "run", "--detach", "--rm", "--name", name];
    let rest = [
        "--publish",
        "127.0.0.1::5432",
        "--env",
        "POSTGRES_PASSWORD",
        "--env",
        &user,
        "--env",
        &database,
        "--tmpfs",
        "/var/lib/postgresql/data",
        &image,
    ];
    let run: Vec<&str> = starts.into_iter().chain(labelled).chain(rest).collect();
    // Docker's client takes the password from its own variables, so no program's arguments hold it.
    let secret = [("POSTGRES_PASSWORD", password.as_str())];
    let ran = asked_with(place, "postgres-run", (run.as_slice(), &secret), limits.run);
    said(ran, &run)?;
    let port = ["docker", "port", name, PORT];
    let published = said(asked(place, "postgres-port", &port, limits.port), &port)?;
    let mut lines = published.lines().map(str::trim);
    let Some(address) = lines.find_map(|line| line.strip_prefix("127.0.0.1:")) else {
        let what = format!(
            "`{}` gave no address on `127.0.0.1`: it printed `{}`",
            port.join(" "),
            published.trim()
        );
        return Err(Failure::new("docker", &what, FIX));
    };
    answered(place, name, limits.ready)?;
    let url = format!("postgresql://{USER}:{password}@127.0.0.1:{address}/{DATABASE}");
    Ok((image, url, password))
}

/// Pulls `image` where Docker does not hold it: up to [`PULLS`] tries, [`PAUSE`] seconds apart, but one where Docker's words say that no try can succeed. Pinned by its digest, an image that Docker holds cannot have changed.
fn pulled(place: (&Path, &OsStr), image: &str, limits: Limits) -> Result<(), Failure> {
    let held = ["docker", "image", "inspect", "--format", "{{.Id}}", image];
    match asked(place, "postgres-image", &held, limits.image) {
        Ok(_) => return Ok(()),
        Err(Unanswered::Absent) => return Err(absent()),
        Err(Unanswered::Stopped(limit)) => return Err(outlasted(&held, limit)),
        Err(Unanswered::Said(_)) => {}
    }
    let pull = ["docker", "pull", "--quiet", image];
    let mut tries = 0;
    loop {
        tries += 1;
        let why = match asked(place, "postgres-pull", &pull, limits.pull) {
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
        let _ = asked(place, "postgres-pause", &["sleep", PAUSE], limits.call);
    }
}

/// Waits inside the container `name` until its server answers over TCP, in one call of `limit` seconds at most, which ends the start where the container stops or the limit runs out. Where the limit runs out, Docker answered: the fix is to try again or to give a server of one's own.
fn answered(place: (&Path, &OsStr), name: &str, limit: u64) -> Result<(), Failure> {
    let wait = format!(
        "until pg_isready --host 127.0.0.1 --username {USER} --dbname {DATABASE} --quiet; do sleep 0.1; done"
    );
    // A wait is a loop, which needs a shell: this one runs inside the container, and every word of its script is a constant of the tool's.
    // ast-grep-ignore: SEC-001
    let ask = ["docker", "exec", name, "sh", "-c", &wait];
    let (what, fix) = match asked(place, "postgres-ready", &ask, limit) {
        Ok(_) => return Ok(()),
        Err(Unanswered::Absent) => return Err(absent()),
        Err(Unanswered::Stopped(limit)) => (
            format!("the Postgres of `{name}` did not answer within its limit of {limit} s"),
            SLOW,
        ),
        Err(Unanswered::Said(why)) => (
            format!(
                "the wait inside the container `{name}` ended before its server answered: {why}"
            ),
            FIX,
        ),
    };
    Err(Failure::new("docker", &what, fix))
}

/// Returns each container whose name begins as the door's do and that carries the label [`CHECKOUT`], with the folder that the label names and the host that [`HOST`] names, empty where it carries none, whether it runs or not, within `limit` seconds.
pub(super) fn labelled(
    place: (&Path, &OsStr),
    limit: u64,
) -> Result<Vec<(String, PathBuf, String)>, Failure> {
    let (name, label) = (format!("name={NAMED}"), format!("label={CHECKOUT}"));
    let form = format!("{{{{.Names}}}}\t{{{{.Label \"{CHECKOUT}\"}}}}\t{{{{.Label \"{HOST}\"}}}}");
    let words = [
        "docker", "ps", "--all", "--filter", &name, "--filter", &label, "--format", &form,
    ];
    let listed = said(asked(place, "postgres-labelled", &words, limit), &words)?;
    let lines = listed.lines().filter_map(|line| {
        let (name, labels) = line.split_once('\t')?;
        let (folder, host) = labels.split_once('\t')?;
        Some((name.to_owned(), PathBuf::from(folder), host.to_owned()))
    });
    Ok(lines.collect())
}

/// Removes the container `name`, within `limit` seconds, and no longer removes it where the run is told to end.
pub(super) fn removed(place: (&Path, &OsStr), name: &str, limit: u64) -> Result<(), Failure> {
    let words = ["docker", "rm", "--force", name];
    let ended = asked(place, "postgres-removed", &words, limit);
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
        let what = format!("`/dev/urandom` cannot be read for a password, since {error}");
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

#[cfg(test)]
mod tests {
    //! The limits of the start's calls, a short one handed to it for the call that a stand-in for Docker never answers, as a file names it.

    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::Path;
    use std::time::{Duration, Instant};

    use super::super::{FIX, LIMITS, Limits, SLOW};
    use super::up;
    use crate::finding::Form;
    use crate::tool::Scratch;

    /// The folder of the stand-in for Docker, `stand-in/docker`: a file of the repository, which no test writes, since the six starts run at once in one process.
    const STAND_IN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/verify/postgres/stand-in");

    /// The stand-in, from the repository's root.
    const DOCKER: &str = "tools/xtask/src/verify/postgres/stand-in/docker";

    /// The image, by its digest.
    const IMAGE: &str = "public.ecr.aws/docker/library/postgres:16.15@sha256:ca0bd484cb98bf4b24eb1010e73fb3fcbd6714d240fbc1a10eea5b7dbecb641d";

    /// The short limit of the call that the stand-in never answers. Every call that it answers keeps the program's limit, so that no machine at work makes one outlast it.
    const SHORT: u64 = 3;

    /// The first word of each call of a start that goes well, in their order.
    const CALLS: [&str; 6] = ["image", "pull", "rm", "run", "port", "exec"];

    /// Holds that the stand-in may run. Where it may not, as in a copy that lost its mode, the system passes over it to the next `docker` on `PATH`, and a start would drive a real daemon.
    fn runnable() {
        let file = fs::metadata(Path::new(STAND_IN).join("docker"));
        let mode = file.map(|file| file.permissions().mode());
        assert!(
            mode.is_ok_and(|mode| mode & 0o111 != 0),
            "`{DOCKER}` may not run, and a start would run the next `docker` on `PATH`: restore it with `git checkout -- {DOCKER}`, or with `chmod +x {DOCKER}` where git does not keep its mode"
        );
    }

    /// Returns the program's limits, but [`SHORT`] for the call whose first word is `hung`.
    fn short(hung: &str) -> Limits {
        let mut limits = LIMITS;
        let limit = match hung {
            "image" => &mut limits.image,
            "pull" => &mut limits.pull,
            "rm" => &mut limits.left,
            "run" => &mut limits.run,
            "port" => &mut limits.port,
            _ => &mut limits.ready,
        };
        *limit = SHORT;
        limits
    }

    /// Starts the server with `limits` in a folder `kind` of its own, where the stand-in never answers the call `hang`, and its pull takes 4 s where it is `slow`; but first holds that the stand-in may run. The folder holds no program: only what the stand-in reads. Returns the image or the failure, the calls that Docker was given, and how long the start lasted.
    #[expect(
        clippy::disallowed_methods,
        reason = "a lower bound of how long a start lasts, which a machine at work only lengthens"
    )]
    fn started(
        kind: &str,
        (hang, slow): (&str, bool),
        limits: Limits,
    ) -> (Result<String, String>, Vec<String>, Duration) {
        runnable();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let scratch = Scratch::new(&root, kind).unwrap();
        let at = scratch.path();
        let pin = format!(
            "[[image]]\nname = \"postgres\"\nversion = \"16.15\"\nreference = \"{IMAGE}\"\n"
        );
        fs::create_dir_all(at.join("tools/xtask")).unwrap();
        fs::write(at.join("tools/xtask/tools.toml"), pin).unwrap();
        fs::write(at.join("hang"), hang).unwrap();
        if slow {
            fs::write(at.join("slow"), "").unwrap();
        }
        let path = format!("{STAND_IN}:/bin:/usr/bin");
        let start = Instant::now();
        let ended = up(
            (at, path.as_ref()),
            "firstorder-verify-postgres-limits",
            limits,
        );
        let took = start.elapsed();
        let calls = fs::read_to_string(at.join("docker.log")).unwrap_or_default();
        let ended = ended
            .map(|(image, _, _)| image)
            .map_err(|failure| failure.print(Form::Text));
        (ended, calls.lines().map(str::to_owned).collect(), took)
    }

    /// A call that outlasts its limit ends the start, at each place where the start calls Docker: none is tried again, and none is passed over; and each call is timed by a limit of its own.
    ///
    /// Scenario: at once in six folders, the stand-in never answers the image's inspection, the pull, the removal of what an earlier run left, the start, its address, or the wait until the server answers; the call that it never answers has a short limit, and every other call the program's.
    ///
    /// Expected behavior:
    /// - each start fails, and says that the call ran for its short limit and ended the start, or that the server did not answer within it;
    /// - where the server did not answer, Docker did: the fix says to run it again or to give a server of one's own, and not to install Docker;
    /// - Docker is given each call before the one that it did not answer, and none after it;
    /// - each start lasted at least the short limit, as one that the call ran for does.
    #[test]
    fn a_call_that_outlasts_its_limit_ends_the_start_at_each_place() {
        let ended: Vec<_> = std::thread::scope(|scope| {
            let starts = CALLS.map(|hung| {
                scope.spawn(move || {
                    started(
                        &format!("postgres-limits-{hung}"),
                        (hung, false),
                        short(hung),
                    )
                })
            });
            starts
                .into_iter()
                .map(|start| start.join().unwrap())
                .collect()
        });

        for (at, ((ended, calls, took), hung)) in ended.into_iter().zip(CALLS).enumerate() {
            let failure = ended.unwrap_err();
            let outlasted = if hung == "exec" {
                assert!(!failure.contains(FIX), "{failure}");
                format!("did not answer within its limit of {SHORT} s. — fix: {SLOW}.")
            } else {
                format!(
                    "ran for its limit of {SHORT} s, and was stopped; a call that outlasts its limit ends the start."
                )
            };
            assert!(failure.contains(&outlasted), "{hung}: {failure}");
            // A machine at work can stop the stand-in before it writes down the call that it never answers.
            let all = [&CALLS[..=at], &CALLS[..at]];
            assert!(all.iter().any(|given| calls == *given), "{hung}: {calls:?}");
            // So the call that the failure blames was given to Docker, and ran for its limit: a machine at work only lengthens a start.
            assert!(took >= Duration::from_secs(SHORT), "{hung}: {took:?}");
        }
    }

    /// A pull has a limit of its own, longer than the other calls', within which a slow pull passes.
    ///
    /// Scenario: with the program's limits, the pull takes 4 s, longer than the short limit that the other test gives a call that hangs.
    ///
    /// Expected behavior:
    /// - the start succeeds, with the pinned image;
    /// - Docker is given each call once;
    /// - the program's limit of a pull is longer than that of each other call.
    #[test]
    fn a_pull_has_a_limit_of_its_own() {
        let (ended, calls, _) = started("postgres-limits-slow", ("", true), LIMITS);

        assert_eq!(ended, Ok(IMAGE.to_owned()));
        assert_eq!(calls, CALLS);
        let others = [
            LIMITS.image,
            LIMITS.left,
            LIMITS.run,
            LIMITS.port,
            LIMITS.ready,
            LIMITS.call,
        ];
        assert!(
            others.iter().all(|other| LIMITS.pull > *other),
            "{others:?}"
        );
    }
}
