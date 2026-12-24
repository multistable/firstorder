// SPDX-License-Identifier: Apache-2.0
//! The throwaway Postgres that `verify` starts for the tests that need one: when it starts, what the tests are given, how it goes, and what a run says where none can be had. A stand-in `docker` answers, and writes down each command that it is given.

use std::os::unix::fs::MetadataExt as _;

use super::{IMAGE, container, given, labelled, needing, passwords};

/// A run whose tests need a Postgres starts one beside the lints, gives the address to the tests of the member that holds the crate, and removes it.
///
/// Scenario: the members are checked twice. Before the first run Docker holds no image, and before the second it does.
///
/// Expected behavior:
/// - each run exits 0, and its note names the image that the tests ran on;
/// - the first pulls the pinned image, removes what an earlier run may have left under the container's name, starts the container on the loopback address with its data in memory, a password by name, and labels that name the checkout and the host that it was seen from, the machine's name and the device and inode of its root folder, asks for its address, waits inside it until its server answers, lists the containers that runs of other checkouts left behind, and removes its own at the end;
/// - the second pulls nothing;
/// - Docker's client is given the password in its variables, 32 hex digits, and a new one for each run;
/// - both test checks of `crates` are given the address, as the superuser with the password and the maintenance database, and the container's name, and that of `other` is given neither.
#[test]
fn a_run_whose_tests_need_a_postgres_starts_one_and_removes_it() {
    let tree = needing("postgres-started");

    let first = tree.xtask("verify");
    let first_given = given(&tree);
    let seen = ["test", "examples", "other"].map(|check| tree.read(&format!("{check}.seen")));
    let named = ["test", "examples", "other"].map(|check| tree.read(&format!("{check}.container")));
    tree.write("held", "");
    let second = tree.xtask("verify");
    let second_given = given(&tree);
    let passwords = passwords(&tree);

    let name = container(&first_given);
    let root = tree.run("pwd -P").out.trim().to_owned();
    let top = std::fs::metadata("/").unwrap();
    let machine = tree.run("hostname").out.trim().to_owned();
    let host = format!("{machine}:{}:{}", top.dev(), top.ino());
    let note = format!(
        "note: the tests of `crates` ran on a throwaway Postgres of `{IMAGE}`, which `verify` started and then removed\n"
    );
    for said in [&first, &second] {
        assert_eq!(said.exit, Some(0), "{}", said.err);
        assert!(said.err.contains(&note), "{}", said.err);
    }
    assert!(name.starts_with("firstorder-verify-postgres-"), "{name}");
    let run = format!(
        "run --detach --rm --name {name} --label firstorder.checkout={root} --label firstorder.host={host} --publish 127.0.0.1::5432 --env POSTGRES_PASSWORD --env POSTGRES_USER=firstorder --env POSTGRES_DB=postgres --tmpfs /var/lib/postgresql/data {IMAGE}"
    );
    let started = [
        format!("rm --force {name}"),
        run,
        format!("port {name} 5432/tcp"),
        format!(
            "exec {name} sh -c until pg_isready --host 127.0.0.1 --username firstorder --dbname postgres --quiet; do sleep 0.1; done"
        ),
        LISTING.to_owned(),
        format!("rm --force {name}"),
    ];
    let inspect = format!("image inspect --format {{{{.Id}}}} {IMAGE}");
    let pull = format!("pull --quiet {IMAGE}");
    let pulled: Vec<String> = [inspect.clone(), pull]
        .into_iter()
        .chain(started.clone())
        .collect();
    let held: Vec<String> = [inspect].into_iter().chain(started).collect();
    assert_eq!(first_given, pulled);
    assert_eq!(second_given, held);
    let made = |password: &String| {
        password.len() == 32 && password.bytes().all(|digit| digit.is_ascii_hexdigit())
    };
    assert_eq!(passwords.len(), 2);
    assert!(passwords.iter().all(made), "{passwords:?}");
    assert_ne!(passwords.first(), passwords.last());
    let password = passwords.first().map_or("", String::as_str);
    let url = format!("postgresql://firstorder:{password}@127.0.0.1:49153/postgres");
    assert_eq!(seen, [url.as_str(), url.as_str(), ""]);
    assert_eq!(named, [name.as_str(), name.as_str(), ""]);
}

/// No line that the door prints holds the server's password, nor any argument of a program that it runs, though a check prints its address; the check's own log keeps what it wrote.
///
/// Scenario: the members are checked four times: with every check passing; where the member's first test check prints the address on both streams and waits until it is stopped at a limit of 1 s; where that check prints it on both and fails; and where the container stops before its server answers.
///
/// Expected behavior:
/// - each run starts a server with a password of its own;
/// - neither stream of any run, nor any command that Docker is given, holds that password;
/// - the door quotes the stopped check's last lines of both streams, and the failing check's last line, with the password masked;
/// - the check's log under `target/xtask` holds the address as the check wrote it.
#[test]
fn no_line_that_the_door_prints_holds_the_password() {
    let tree = needing("postgres-unsaid");
    let members = tree.read("members.toml");

    let passed = tree.xtask("verify");
    tree.write(
        "members.toml",
        &members.replacen("limit = 60", "limit = 1", 1),
    );
    tree.write("test.hangs", "");
    let hung = tree.xtask("verify");
    tree.write("members.toml", &members);
    tree.run("mv test.hangs test.fails");
    let failed = tree.xtask("verify");
    let log = tree.read("target/xtask/crates-test.log");
    tree.write("stopped", "");
    let stopped = tree.xtask("verify");
    let given = given(&tree);
    let passwords = passwords(&tree);

    let runs = [&passed, &hung, &failed, &stopped];
    assert_eq!(
        runs.map(|said| said.exit),
        [Some(0), Some(1), Some(2), Some(2)],
        "{}{}{}{}",
        passed.err,
        hung.err,
        failed.err,
        stopped.err
    );
    assert_eq!(passwords.len(), 4, "{passwords:?}");
    for password in &passwords {
        assert_eq!(password.len(), 32, "{password}");
        for said in runs {
            assert!(!said.out.contains(password.as_str()), "{}", said.out);
            assert!(!said.err.contains(password.as_str()), "{}", said.err);
        }
        assert!(given.iter().all(|line| !line.contains(password.as_str())));
    }
    let url = "postgresql://firstorder:***@127.0.0.1:49153/postgres";
    let lasts = format!("The last lines that it printed: connecting to {url} | refused by {url}.");
    assert!(hung.out.contains(&lasts), "{}", hung.out);
    let last = format!("Its last line: refused by {url}. — fix:");
    assert!(failed.err.contains(&last), "{}", failed.err);
    let printed = passwords.get(2).map_or("", String::as_str);
    let url = format!("postgresql://firstorder:{printed}@127.0.0.1:49153/postgres");
    let written = [format!("connecting to {url}"), format!("refused by {url}")];
    assert!(written.iter().all(|line| log.contains(line)), "{log}");
}

/// A run starts no server where none is asked for or needed, and the caller's own is taken as it is.
///
/// Scenario: the members are checked with `--fast`, then the member `other` alone, then all of them with the variable set to a server of the caller's; then a repository with no such crate is checked.
///
/// Expected behavior:
/// - Docker is given no command in any run, and each exits 0;
/// - with the variable set, every test check sees the caller's address, and the note says that the caller gave it.
#[test]
fn no_server_is_started_where_none_is_needed_or_one_is_given() {
    let tree = needing("postgres-unneeded");
    let own = "postgresql://someone@db.example:5432/postgres";

    let fast = tree.xtask("verify --fast");
    let other = tree.xtask("verify --member other");
    let caller = tree.run_with(
        &format!("{} verify", env!("CARGO_BIN_EXE_xtask")),
        &[("FIRSTORDER_TEST_POSTGRES_URL", own)],
    );
    let seen = ["test", "examples", "other"].map(|check| tree.read(&format!("{check}.seen")));
    tree.write(
        "crates/utils/pg/Cargo.toml",
        "[package]\nname = \"firstorder-other\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    );
    let renamed = tree.xtask("verify");

    for said in [&fast, &other, &caller, &renamed] {
        assert_eq!(said.exit, Some(0), "{}", said.err);
    }
    assert_eq!(given(&tree), Vec::<String>::new());
    assert_eq!(seen, [own, own, own]);
    let note = "note: the tests of `crates` ran on the Postgres of `FIRSTORDER_TEST_POSTGRES_URL`, which the caller gave\n";
    assert!(caller.err.contains(note), "{}", caller.err);
    for said in [&fast, &other, &renamed] {
        assert!(!said.err.contains("Postgres"), "{}", said.err);
    }
}

/// An empty variable is an unset one: the run starts its own server, as a workflow that sets the variable from a secret that is not there would want.
///
/// Scenario: the members are checked with the variable set to nothing.
///
/// Expected behavior:
/// - the run starts a container and exits 0, and its note says that `verify` started it;
/// - the test checks of `crates` are given its address, and that of `other` is given none.
#[test]
fn an_empty_variable_is_an_unset_one() {
    let tree = needing("postgres-empty");

    let said = tree.run_with(
        &format!("{} verify", env!("CARGO_BIN_EXE_xtask")),
        &[("FIRSTORDER_TEST_POSTGRES_URL", "")],
    );

    assert_eq!(said.exit, Some(0), "{}", said.err);
    assert!(
        said.err
            .contains("which `verify` started and then removed\n"),
        "{}",
        said.err
    );
    let given = given(&tree);
    assert!(
        given.iter().any(|line| line.starts_with("run ")),
        "{given:?}"
    );
    let password = passwords(&tree).concat();
    let url = format!("postgresql://firstorder:{password}@127.0.0.1:49153/postgres");
    let seen = ["test", "examples", "other"].map(|check| tree.read(&format!("{check}.seen")));
    assert_eq!(seen, [url.as_str(), url.as_str(), ""]);
}

/// A removal at the end that fails is a failed tool that says to remove the container by hand, and the note no longer says that it was removed.
///
/// Scenario: every removal fails, that of what an earlier run may have left as well; the tests pass.
///
/// Expected behavior:
/// - the run exits 2 with no finding, and its one failure is of `docker`, with the command and how to remove the container by hand;
/// - the note says that `verify` started the server, and not that it removed it;
/// - the tests of `crates` ran on the server.
#[test]
fn a_removal_that_fails_says_to_remove_the_container_by_hand() {
    let tree = needing("postgres-unremoved");
    tree.write("unremoved", "");

    let said = tree.xtask("verify");

    let name = container(&given(&tree));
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
    let unremoved = format!(
        "tool `docker` failed: `docker rm --force {name}` did not succeed: it ended with exit status: 1, and printed: Error response from daemon: cannot remove container: could not kill: permission denied. — fix: Remove it by hand: `docker rm --force {name}`."
    );
    assert_eq!(failures, [unremoved.as_str()], "{}", said.err);
    let note = format!(
        "note: the tests of `crates` ran on a throwaway Postgres of `{IMAGE}`, which `verify` started\n"
    );
    assert!(said.err.contains(&note), "{}", said.err);
    assert!(
        tree.read("test.seen")
            .starts_with("postgresql://firstorder:")
    );
}

/// How the stand-in writes down the listing of the containers that runs left behind: Docker is given the template whole, and the stand-in parts its words.
const LISTING: &str = "ps --all --filter name=firstorder-verify-postgres- --filter label=firstorder.checkout --format {{.Names}} {{.Label \"firstorder.checkout\"}} {{.Label \"firstorder.host\"}}";

/// A run removes the server that a run of a checkout which is gone left behind, and no other.
///
/// Scenario: three other checkouts are checked once each, so that their containers' names and labels are known, and two of them are then deleted. Docker then lists, as left behind, each from this host but where it says otherwise: the server of the first deleted checkout; that of the one that remains; the deleted one's name under the folder of the one that remains; the other's name under the deleted folder; a name under a folder that is not whole; the server of the second deleted checkout, from another host, as a run on another filesystem that shares the daemon would have labelled it; and the first deleted one's under no host. The first checkout is then checked; then again where Docker refuses to list.
///
/// Expected behavior:
/// - each run exits 0;
/// - the first lists the containers once, after its own server answers, removes the first deleted checkout's server, and says so; it removes no other but its own;
/// - the second removes nothing but its own, and says that it could not list what was left behind.
#[test]
fn a_run_removes_the_server_of_a_checkout_that_is_gone_and_no_other() {
    let tree = needing("postgres-sweeps");
    let [gone, kept, afar] = ["postgres-gone", "postgres-kept", "postgres-afar"].map(|name| {
        let other = needing(name);
        assert_eq!(other.xtask("verify").exit, Some(0));
        let given = given(&other);
        let label = |key| labelled(&given, key);
        (
            container(&given),
            label("firstorder.checkout"),
            label("firstorder.host"),
        )
    });
    let ((gone, gone_at, here), (kept, kept_at, _), (afar, afar_at, _)) = (gone, kept, afar);
    assert!(gone_at.ends_with("/postgres-gone") && kept_at.ends_with("/postgres-kept"));
    assert!(afar_at.ends_with("/postgres-afar") && !here.is_empty());
    tree.run(&format!("rm -rf {gone_at} {afar_at}"));
    let unwhole = "firstorder-verify-postgres-0000000000000000";
    let lines = [
        format!("{gone}\t{gone_at}\t{here}"),
        format!("{kept}\t{kept_at}\t{here}"),
        format!("{gone}\t{kept_at}\t{here}"),
        format!("{kept}\t{gone_at}\t{here}"),
        format!("{unwhole}\tsomewhere\t{here}"),
        format!("{afar}\t{afar_at}\telsewhere:1:2"),
        format!("{gone}\t{gone_at}\t"),
    ];
    tree.write("listed", &(lines.join("\n") + "\n"));

    let swept = tree.xtask("verify");
    let swept_given = given(&tree);
    tree.write("unlisted", "");
    let unlisted = tree.xtask("verify");
    let unlisted_given = given(&tree);

    let own = container(&swept_given);
    for said in [&swept, &unlisted] {
        assert_eq!(said.exit, Some(0), "{}", said.err);
    }
    let after = |given: &[String], call: &str| {
        let at = given.iter().position(|line| line.starts_with(call));
        at.map(|at| given[at + 1..].to_vec())
    };
    let removals = |given: &[String]| -> Vec<String> {
        let removing = given.iter().filter(|line| line.starts_with("rm --force "));
        removing.cloned().collect()
    };
    let mine = format!("rm --force {own}");
    assert_eq!(
        after(&swept_given, "exec "),
        Some(vec![
            LISTING.to_owned(),
            format!("rm --force {gone}"),
            mine.clone()
        ])
    );
    assert_eq!(
        removals(&swept_given),
        [mine.clone(), format!("rm --force {gone}"), mine.clone()]
    );
    let note = format!(
        "note: removed the throwaway Postgres `{gone}` of `{gone_at}`, a checkout that is gone\n"
    );
    assert!(swept.err.contains(&note), "{}", swept.err);
    assert_eq!(
        swept.err.matches("note: removed").count(),
        1,
        "{}",
        swept.err
    );
    assert_eq!(removals(&unlisted_given), [mine.clone(), mine]);
    let unsaid = "note: the throwaway Postgres servers of checkouts that are gone could not be listed, so none was removed: tool `docker` failed: ";
    assert!(unlisted.err.contains(unsaid), "{}", unlisted.err);
}

/// A run that is told to end removes the container that it started.
///
/// Scenario: a test check that is given the server waits; once it does, however long the run takes to get there, the run is interrupted, as by a person's Ctrl-C. Nextest's limit ends a run that never gets there.
///
/// Expected behavior:
/// - the run ends by its signal;
/// - the last command that Docker is given removes the container.
#[test]
fn a_run_that_is_told_to_end_removes_its_container() {
    let tree = needing("postgres-told");
    tree.write(
        "seen.sh",
        "[ \"$1\" = test ] || exit 0\nsleep 60 &\necho $! > now && mv now waits.pid\nwait\n",
    );
    tree.write(
        "tells.sh",
        "\"$1\" verify --member crates &\nuntil [ -e waits.pid ]; do sleep 0.02; done\nkill -INT $!\nwait $!\n",
    );

    let said = tree.run(&format!("sh tells.sh {}", env!("CARGO_BIN_EXE_xtask")));

    assert_eq!(said.exit, Some(130), "{}", said.err);
    let given = given(&tree);
    let name = container(&given);
    assert_eq!(given.last(), Some(&format!("rm --force {name}")));
    assert_eq!(
        given.iter().filter(|line| line.starts_with("rm ")).count(),
        2
    );
}
