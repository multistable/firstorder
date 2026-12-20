// SPDX-License-Identifier: Apache-2.0
//! The throwaway Postgres that `verify` starts for the tests that need one: when it starts, what the tests are given, how it goes, and what a run says where none can be had. A stand-in `docker` answers, and writes down each command that it is given.

use crate::tree::Tree;

/// A stand-in for Docker. It writes its words as a line of `docker.log`, and answers as a daemon that holds no image would, but where the files `held`, `down`, `unpulled` or `unready` say otherwise.
const DOCKER: &str = r"#!/bin/sh
echo $* >> docker.log
if [ -e down ]; then
    echo 'Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?' >&2
    exit 1
fi
case $1 in
    image) [ -e held ] && exit 0; echo 'Error response from daemon: No such image' >&2; exit 1 ;;
    pull) [ -e unpulled ] && { echo 'Error response from daemon: Head: dial tcp: i/o timeout' >&2; exit 1; }; exit 0 ;;
    rm) exit 0 ;;
    run) echo 0123abcd; exit 0 ;;
    port) echo 127.0.0.1:49153; echo '[::1]:49153'; exit 0 ;;
    exec) [ -e unready ] && exit 2; exit 0 ;;
esac
exit 1
";

/// The image, as the tests' `tools.toml` pins it.
const IMAGE: &str = "public.ecr.aws/docker/library/postgres:16.15@sha256:ca0bd484cb98bf4b24eb1010e73fb3fcbd6714d240fbc1a10eea5b7dbecb641d";

/// The member `crates`, which holds the crate `firstorder-pg`, has a lint and two test checks, each of which writes down the variable that gives the server; the member `other` has one such test check.
const MEMBERS: &str = r#"
[member.crates]
holds = "The crates."
[member.crates.check.lints]
run = "sh says.sh nothing.txt 0 1"
report = "files"
fix = "x"
[member.crates.check.test]
run = "sh seen.sh test"
kind = "test"
limit = 60
report = "files"
fix = "x"
[member.crates.check.examples]
run = "sh seen.sh examples"
kind = "test"
limit = 60
report = "files"
fix = "x"
[member.other]
holds = "Another."
[member.other.check.test]
run = "sh seen.sh other"
kind = "test"
limit = 60
report = "files"
fix = "x"
"#;

/// Returns a repository of the members of `MEMBERS`, whose workspace holds `firstorder-pg` in `crates/`, whose `tools.toml` pins the image, and in whose root the stand-in for Docker stands.
fn needing(name: &str) -> Tree {
    let tree = Tree::new(name, MEMBERS);
    tree.write("nothing.txt", "");
    tree.write(
        "seen.sh",
        "printf %s \"$FIRSTORDER_TEST_POSTGRES_URL\" > \"$1.seen\"\n",
    );
    tree.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/utils/pg\"]\nresolver = \"3\"\n",
    );
    tree.write(
        "crates/utils/pg/Cargo.toml",
        "[package]\nname = \"firstorder-pg\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    );
    tree.write("crates/utils/pg/src/lib.rs", "");
    tree.write(
        "tools/xtask/tools.toml",
        &format!("[[image]]\nname = \"postgres\"\nversion = \"16.15\"\nreference = \"{IMAGE}\"\n"),
    );
    tree.write("docker", DOCKER);
    tree.run("chmod +x docker");
    tree
}

/// Returns the commands that the stand-in for Docker was given, and forgets them.
fn given(tree: &Tree) -> Vec<String> {
    let said = tree.run("sh says.sh docker.log 0 1").out;
    tree.run("rm -f docker.log");
    said.lines().map(str::to_owned).collect()
}

/// Returns the name that `verify` gives the container of the repository.
fn container(given: &[String]) -> String {
    let run = given.iter().find(|line| line.starts_with("run "));
    let words = run.map(|line| line.split_whitespace().collect::<Vec<_>>());
    let named = words.and_then(|words| {
        let at = words.iter().position(|word| *word == "--name")?;
        words.get(at + 1).map(|name| (*name).to_owned())
    });
    named.unwrap_or_default()
}

/// A run whose tests need a Postgres starts one beside the lints, gives the address to the tests of the member that holds the crate, and removes it.
///
/// Scenario: the members are checked twice. Before the first run Docker holds no image, and before the second it does.
///
/// Expected behavior:
/// - each run exits 0, and its note names the image that the tests ran on;
/// - the first pulls the pinned image, removes what an earlier run may have left under the container's name, starts the container on the loopback address with trust and its data in memory, asks for its address and whether its server answers, and removes it at the end;
/// - the second pulls nothing;
/// - both test checks of `crates` are given the address, as the superuser and the maintenance database, and that of `other` is given none.
#[test]
fn a_run_whose_tests_need_a_postgres_starts_one_and_removes_it() {
    let tree = needing("postgres-started");

    let first = tree.xtask("verify");
    let first_given = given(&tree);
    let seen = ["test", "examples", "other"].map(|check| tree.read(&format!("{check}.seen")));
    tree.write("held", "");
    let second = tree.xtask("verify");
    let second_given = given(&tree);

    let name = container(&first_given);
    let note = format!(
        "note: the tests of `crates` ran on a throwaway Postgres of `{IMAGE}`, which `verify` started and then removed\n"
    );
    for said in [&first, &second] {
        assert_eq!(said.exit, Some(0), "{}", said.err);
        assert!(said.err.contains(&note), "{}", said.err);
    }
    assert!(name.starts_with("firstorder-verify-postgres-"), "{name}");
    let run = format!(
        "run --detach --rm --name {name} --publish 127.0.0.1::5432 --env POSTGRES_HOST_AUTH_METHOD=trust --env POSTGRES_USER=firstorder --env POSTGRES_DB=postgres --tmpfs /var/lib/postgresql/data {IMAGE}"
    );
    let started = [
        format!("rm --force {name}"),
        run,
        format!("port {name} 5432/tcp"),
        format!(
            "exec {name} pg_isready --host 127.0.0.1 --username firstorder --dbname postgres --quiet"
        ),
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
    let url = "postgresql://firstorder@127.0.0.1:49153/postgres";
    assert_eq!(seen, [url, url, ""]);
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

/// Where no server can be had, the checks that need one do not run, and are one failed tool that says what to do; the others run.
///
/// Scenario: the members are checked where no daemon answers; where each pull fails; where the server never answers; and where there is no `docker` on `PATH`. A stand-in for `sleep` ends at once.
///
/// Expected behavior:
/// - each run exits 2 with no finding, and its one failure says what failed and to install Docker and start it, or to set the variable;
/// - no daemon stops at the first pull, which no other try mends; a pull that fails is tried three times;
/// - a server that never answers is asked 600 times, and its container is removed;
/// - the test checks of `crates` do not run, and that of `other` does.
#[test]
fn no_server_to_be_had_is_a_failed_tool_that_says_what_to_do() {
    let tree = needing("postgres-unhad");
    tree.write("sleep", "#!/bin/sh\nexit 0\n");
    tree.run("chmod +x sleep");
    let fix = " — fix: Install Docker and start it, so that `verify` starts a throwaway Postgres for the tests of `firstorder-pg`, or set `FIRSTORDER_TEST_POSTGRES_URL` to the address of a Postgres 16 whose user may make databases and roles.\n";
    let failed = |said: &crate::tree::Said, why: &str| {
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
            line.starts_with(&format!("tool `docker` failed: {why}")),
            "{line}"
        );
        assert!(line.ends_with(fix), "{line}");
        assert!(
            said.err.contains(" and 1 failed tool in 4 commands,"),
            "{}",
            said.err
        );
        let ran = ["test", "examples", "other"]
            .map(|check| tree.run(&format!("test -e {check}.seen")).exit == Some(0));
        tree.run("rm -f test.seen examples.seen other.seen");
        assert_eq!(ran, [false, false, true]);
    };
    let pull = format!("pull --quiet {IMAGE}");

    tree.write("down", "");
    failed(
        &tree.xtask("verify"),
        &format!("`docker {pull}` failed in 1 of 3 tries, which no other try mends: "),
    );
    let down = given(&tree);
    tree.run("mv down unpulled");
    failed(
        &tree.xtask("verify"),
        &format!("`docker {pull}` failed in 3 of 3 tries: "),
    );
    let unpulled = given(&tree);
    tree.run("mv unpulled unready");
    failed(
        &tree.xtask("verify"),
        "The Postgres of `firstorder-verify-postgres-",
    );
    let unready = given(&tree);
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
        1
    );
    assert_eq!(
        unpulled
            .iter()
            .filter(|line| line.starts_with("pull "))
            .count(),
        3
    );
    let asked = unready
        .iter()
        .filter(|line| line.starts_with("exec "))
        .count();
    assert_eq!(asked, 600);
    let name = container(&unready);
    assert_eq!(unready.last(), Some(&format!("rm --force {name}")));
}

/// A run that is told to end removes the container that it started.
///
/// Scenario: a test check that is given the server waits; the run is interrupted, as by a person's Ctrl-C.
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
        "\"$1\" verify --member crates &\nfor _ in $(seq 500); do [ -e waits.pid ] && break; sleep 0.02; done\nkill -INT $!\nwait $!\n",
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
