// SPDX-License-Identifier: Apache-2.0
//! What a run says where no server can be had: the checks that need one do not run, and are one failed tool that says what to do.

use super::{IMAGE, container, given, needing};
use crate::tree::{Said, Tree};

/// What every failure of the server says to do.
const FIX: &str = " — fix: Install Docker and start it, so that `docker info` succeeds as you (on Linux, as a member of the group `docker`, or with a rootless engine) and `verify` starts a throwaway Postgres for the tests of `firstorder-pg` and of the board's store; or set `FIRSTORDER_TEST_POSTGRES_URL` to the address of a Postgres of the major release that `tools/xtask/tools.toml` pins, whose user is a superuser.\n";

/// Holds that a run exited 2 with no finding, that its one failure is of the tool `tool` and opens with `why`, and returns that line. Of the test checks, those of `crates` did not run and that of `other` did.
fn failed(tree: &Tree, said: &Said, (tool, why): (&str, &str)) -> String {
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(2), ""),
        "{}",
        said.err
    );
    let failures: Vec<&str> = said
        .err
        .lines()
        .filter(|line| line.starts_with("tool `"))
        .collect();
    assert_eq!(failures.len(), 1, "{}", said.err);
    let line = format!("{}\n", failures.first().unwrap());
    assert!(
        line.starts_with(&format!("tool `{tool}` failed: {why}")),
        "{line}"
    );
    assert!(
        said.err.contains(" and 1 failed tool in 4 commands,"),
        "{}",
        said.err
    );
    let ran = ["test", "examples", "other"]
        .map(|check| tree.run(&format!("test -e {check}.seen")).exit == Some(0));
    tree.run("rm -f test.seen examples.seen other.seen");
    assert_eq!(ran, [false, false, true]);
    line
}

/// Where no server can be had, the checks that need one do not run, and are one failed tool that says what to do; the others run.
///
/// Scenario: the members are checked where no daemon answers, in the words of two versions of Docker's client, and where the user may not use its socket; where each pull fails; and where there is no `docker` on `PATH`. A stand-in for `sleep` writes down what it is given, and ends at once.
///
/// Expected behavior:
/// - each run exits 2 with no finding, and its one failure says what failed and to install Docker and start it, so that `docker info` succeeds as the user, or to set the variable;
/// - each of the first three stops at its first pull, which no other try mends, and waits for nothing; a pull that fails is tried three times, with a wait of 5 s between two tries;
/// - the test checks of `crates` do not run, and that of `other` does.
#[test]
fn no_server_to_be_had_is_a_failed_tool_that_says_what_to_do() {
    let tree = needing("postgres-unhad");
    tree.write("sleep", "#!/bin/sh\necho $* >> slept.log\n");
    tree.run("chmod +x sleep");
    let failed = |said: &Said, why: &str| {
        let line = failed(&tree, said, ("docker", why));
        assert!(line.ends_with(FIX), "{line}");
        line
    };
    let slept = || {
        let said = tree.run("sh says.sh slept.log 0 1").out;
        tree.run("rm -f slept.log");
        said
    };
    let pull = format!("pull --quiet {IMAGE}");

    // No daemon, in the words of Docker's client before its version 29 and since; and a socket that the user may not use.
    let unreachable = [
        "Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?",
        "failed to connect to the docker API at unix:///var/run/docker.sock; check if the path is correct and if the daemon is running",
        "permission denied while trying to connect to the Docker daemon socket at unix:///var/run/docker.sock: dial unix /var/run/docker.sock: connect: permission denied",
    ];
    let mut down = Vec::new();
    for words in unreachable {
        tree.write("down", words);
        failed(
            &tree.xtask("verify"),
            &format!("`docker {pull}` failed in 1 of 3 tries, which no other try mends: "),
        );
        down.extend(given(&tree));
    }
    let down_slept = slept();
    tree.run("mv down unpulled");
    failed(
        &tree.xtask("verify"),
        &format!("`docker {pull}` failed in 3 of 3 tries: "),
    );
    let unpulled = given(&tree);
    let unpulled_slept = slept();
    // Cargo stands there as a stand-in that lists the crates, so that nothing else is on `PATH` but a shell.
    let listed = r#"{"workspace_root":"{root}","packages":[{"name":"firstorder-pg","manifest_path":"{root}/crates/utils/pg/Cargo.toml"}]}"#;
    tree.write("bin/cargo", &format!("#!/bin/sh\nprintf '%s' '{listed}'\n"));
    tree.run("chmod +x bin/cargo");
    tree.run("ln -s /bin/sh bin/sh");
    let path = format!("{}/bin", tree.run("pwd").out.trim());
    let absent = tree.run_with(
        &format!("{} verify", env!("CARGO_BIN_EXE_xtask")),
        &[("PATH", &path)],
    );
    failed(&absent, "No `docker` is on `PATH`.");

    assert_eq!(
        down.iter().filter(|line| line.starts_with("pull ")).count(),
        3
    );
    assert_eq!(
        unpulled
            .iter()
            .filter(|line| line.starts_with("pull "))
            .count(),
        3
    );
    assert_eq!(
        (down_slept.as_str(), unpulled_slept.as_str()),
        ("", "5\n5\n")
    );
}

/// A container that stops before its server answers ends the start, and the failure says so.
///
/// Scenario: Docker answers the wait until the server answers that there is no such container, as where its server stopped and the container was removed.
///
/// Expected behavior:
/// - Docker is given the wait once, and then the container's removal, its last call;
/// - the run's one failure says that the wait ended before the server answered, with what Docker printed.
#[test]
fn a_container_that_stops_ends_the_start() {
    let tree = needing("postgres-stopped");
    tree.write("stopped", "");

    let said = tree.xtask("verify");

    let line = failed(
        &tree,
        &said,
        (
            "docker",
            "The wait inside the container `firstorder-verify-postgres-",
        ),
    );
    let given = given(&tree);
    let name = container(&given);
    let gone = format!(
        "` ended before its server answered: it ended with exit status: 1, and printed: Error response from daemon: No such container: {name}."
    );
    assert!(line.contains(&gone), "{line}");
    assert_eq!(
        given
            .iter()
            .filter(|line| line.starts_with("exec "))
            .count(),
        1
    );
    assert_eq!(given.last(), Some(&format!("rm --force {name}")));
}

/// Only the test checks of the member that holds the crate wait for the server: those of the others run meanwhile.
///
/// Scenario: the wait until the server answers lasts until the test check of `other` has run.
///
/// Expected behavior:
/// - the run exits 0;
/// - the wait ended once the check of `other` had run, and the tests of `crates` were given the server.
#[test]
fn only_the_holder_waits_for_the_server() {
    let tree = needing("postgres-waits");
    tree.write("waiting", "");

    let said = tree.xtask("verify");

    assert_eq!(said.exit, Some(0), "{}", said.err);
    assert_eq!(tree.run("test -e asked.seen").exit, Some(0));
    assert!(
        tree.read("test.seen")
            .starts_with("postgresql://firstorder:")
    );
}

/// Where Cargo cannot list the crates, no run can tell which tests need a server: no test check runs, and the run is one failed tool.
///
/// Scenario: a stand-in for `cargo` fails as it would on a manifest that it cannot read.
///
/// Expected behavior:
/// - the run exits 2 with no finding, and its one failure is of `cargo`, which says that the crates cannot be listed;
/// - no test check runs, of either member, and Docker is given nothing.
#[test]
fn crates_that_cannot_be_listed_keep_every_test_from_running() {
    let tree = needing("postgres-unlisted");
    tree.write(
        "cargo",
        "#!/bin/sh\necho 'error: failed to parse manifest at `Cargo.toml`' >&2\nexit 101\n",
    );
    tree.run("chmod +x cargo");

    let said = tree.xtask("verify");

    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(2), ""),
        "{}",
        said.err
    );
    let failures: Vec<&str> = said
        .err
        .lines()
        .filter(|line| line.starts_with("tool `"))
        .collect();
    let unlisted = "tool `cargo` failed: The crates cannot be listed, so no run can tell whether a test needs a Postgres: ";
    assert_eq!(failures.len(), 1, "{}", said.err);
    assert!(
        failures.iter().all(|line| line.starts_with(unlisted)),
        "{}",
        said.err
    );
    assert!(
        said.err.contains(" and 1 failed tool in 4 commands,"),
        "{}",
        said.err
    );
    let ran = ["test", "examples", "other"]
        .map(|check| tree.run(&format!("test -e {check}.seen")).exit == Some(0));
    assert_eq!(ran, [false, false, false]);
    assert_eq!(given(&tree), Vec::<String>::new());
}
