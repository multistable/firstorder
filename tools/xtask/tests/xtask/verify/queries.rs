// SPDX-License-Identifier: Apache-2.0
//! The check of the stored descriptions of the crates' queries, `cargo xtask queries`, and what a crate's migrations are told. Stand-ins for cargo's build, Docker and `psql` answer, and write down what they are given; cargo lists the crates itself.

use crate::tree::{Said, Tree};

/// The password of the server, which holds a character that an address writes as `%40`.
const WORD: &str = "p%40ss";

/// Returns the server, as `verify` names one that it started.
pub(super) fn server() -> String {
    format!("postgresql://firstorder:{WORD}@127.0.0.1:49153/postgres")
}

/// A stand-in for cargo. It lists the crates as cargo does; writes its words as a line of `cargo.log`, with the variables that sqlx's macros read where it builds; and where it builds a crate, writes into `SQLX_OFFLINE_DIR` the files of `described/<crate>`, as the macros write a description of each query, or, where the file `build.fails` is there, fails as a query that a migration no longer fits does.
fn cargo() -> String {
    let cargo = env!("CARGO");
    format!(
        r#"#!/bin/sh
case $1 in
    metadata) exec '{cargo}' "$@" ;;
    clean) echo "$*" >> cargo.log; exit 0 ;;
    check) echo "$* SQLX_OFFLINE=$SQLX_OFFLINE SQLX_OFFLINE_DIR=$SQLX_OFFLINE_DIR DATABASE_URL=$DATABASE_URL" >> cargo.log
        [ -e build.fails ] && {{ echo 'error: error returned from database: column "gone" does not exist' >&2; exit 101; }}
        crate=$(echo "$*" | sed 's/.*--package //; s/ .*//')
        cp "described/$crate/"* "$SQLX_OFFLINE_DIR/"
        exit 0 ;;
esac
exit 1
"#
    )
}

/// A stand-in for Docker, which writes its words as a line of its log, and fails a removal of a database where the file `removal.fails` is there.
const DOCKER: &str = "#!/bin/sh\necho \"$*\" >> docker.log\ncase \"$*\" in *'DROP DATABASE'*) [ -e removal.fails ] && { echo 'ERROR: database is being accessed by other users' >&2; exit 1; } ;; esac\nexit 0\n";

/// A stand-in for `psql` on the `PATH`, which writes its words and the password of its variables as a line of its log.
const PSQL: &str = "#!/bin/sh\necho \"$* PGPASSWORD=$PGPASSWORD\" >> psql.log\n";

/// Returns a repository whose workspace holds the crate `store`, which holds queries, and the crate `plain`, which holds none. The store keeps a description `same` that the macros write alike, one `stale` that they write otherwise and one `left` that they do not write; and they write one `new` that it lacks. Its migrations are versions 1, which can be undone, 2 and 10.
pub(super) fn stored(name: &str) -> Tree {
    let tree = Tree::new(name, "");
    tree.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/store\", \"crates/plain\"]\nresolver = \"3\"\n",
    );
    for (folder, package) in [("crates/store", "store"), ("crates/plain", "plain")] {
        let manifest =
            format!("[package]\nname = \"{package}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n");
        tree.write(&format!("{folder}/Cargo.toml"), &manifest);
        tree.write(&format!("{folder}/src/lib.rs"), "");
    }
    for (file, text) in [
        ("1_log.up.sql", "CREATE TABLE log ();"),
        ("1_log.down.sql", "DROP TABLE log;"),
        ("2_card.sql", "CREATE TABLE card ();"),
        ("10_lane.sql", "CREATE TABLE lane ();"),
    ] {
        tree.write(&format!("crates/store/migrations/{file}"), text);
    }
    for (file, kept, written) in [
        (
            "query-same.json",
            Some("{\"a\": 1}\n"),
            Some("{\"a\": 1}\n"),
        ),
        (
            "query-stale.json",
            Some("{\"a\": 1}\n"),
            Some("{\"a\": 2}\n"),
        ),
        ("query-left.json", Some("{\"a\": 1}\n"), None),
        ("query-new.json", None, Some("{\"a\": 1}\n")),
    ] {
        if let Some(kept) = kept {
            tree.write(&format!("crates/store/.sqlx/{file}"), kept);
        }
        if let Some(written) = written {
            tree.write(&format!("described/store/{file}"), written);
        }
    }
    for (program, text) in [
        ("cargo", cargo().as_str()),
        ("docker", DOCKER),
        ("psql", PSQL),
    ] {
        tree.write(program, text);
        tree.run(&format!("chmod +x {program}"));
    }
    tree
}

/// Runs the check in `tree` with the variables `with`.
pub(super) fn queries(tree: &Tree, with: &[(&str, &str)]) -> Said {
    let line = format!("{} queries", env!("CARGO_BIN_EXE_xtask"));
    tree.run_with(&line, with)
}

/// Returns the lines of the log `name`, and forgets them.
fn logged(tree: &Tree, name: &str) -> Vec<String> {
    let said = tree.run(&format!("sh says.sh {name} 0 1")).out;
    tree.run(&format!("rm -f {name}"));
    said.lines().map(str::to_owned).collect()
}

/// Returns the name of the database that the check made, from the first line of Docker's log.
fn made(given: &[String]) -> String {
    let first = given.first().map_or_default(String::as_str);
    let name = first.rsplit_once("CREATE DATABASE ").map(|(_, name)| name);
    name.unwrap_or_default().to_owned()
}

/// A crate's descriptions are refused where the macros write one otherwise, do not write one that it keeps, and write one that it lacks, each once, at its own place.
///
/// Scenario: the check runs over a workspace whose crate `store` keeps four descriptions and has three migrations, one of which can be undone; and whose crate `plain` keeps none. `verify` names the server and its container.
///
/// Expected behavior:
/// - it exits 1, with three findings of `queries`: the stale description and the one left, each at its file, and the one lacking, at the crate's `.sqlx`; and none of the description that the macros write alike;
/// - inside the container, as the address's user, `psql` makes a database of the run's own, runs the migrations in it by their versions, 1, 2 and 10, and never the one that undoes 1, and then removes it;
/// - cargo cleans the store, and builds it with each of its targets, the macros describing against that database's address, with its password, into a folder of the run's own for the crate; it never builds `plain`.
#[test]
fn a_stale_description_is_refused() {
    let tree = stored("queries-stale");

    let said = queries(
        &tree,
        &[
            ("FIRSTORDER_TEST_POSTGRES_URL", &server()),
            ("FIRSTORDER_TEST_POSTGRES_CONTAINER", "pg"),
        ],
    );
    let docker = logged(&tree, "docker.log");
    let cargo = logged(&tree, "cargo.log");

    let found: Vec<&str> = said
        .out
        .lines()
        .filter_map(|line| line.split_once(":1: ").map(|(place, _)| place))
        .collect();
    assert_eq!(said.exit, Some(1), "{}", said.err);
    assert_eq!(
        found,
        [
            "[queries] crates/store/.sqlx/query-left.json",
            "[queries] crates/store/.sqlx",
            "[queries] crates/store/.sqlx/query-stale.json",
        ],
        "{}",
        said.out
    );
    assert!(
        said.out.contains("`query-new.json`") && said.out.lines().count() == 3,
        "{}",
        said.out
    );
    let database = made(&docker);
    assert!(database.starts_with("firstorder_described_"), "{docker:?}");
    let psql = "--no-psqlrc --quiet --set ON_ERROR_STOP=1 --command";
    let asked = |on: &str, sql: &str| {
        format!("exec pg psql --username firstorder --dbname {on} {psql} {sql}")
    };
    assert_eq!(
        docker,
        [
            asked("postgres", &format!("CREATE DATABASE {database}")),
            asked(&database, "CREATE TABLE log ();"),
            asked(&database, "CREATE TABLE card ();"),
            asked(&database, "CREATE TABLE lane ();"),
            asked("postgres", &format!("DROP DATABASE IF EXISTS {database}")),
        ]
    );
    let address = format!("postgresql://firstorder:{WORD}@127.0.0.1:49153/{database}");
    assert_eq!(cargo.len(), 2, "{cargo:?}");
    assert_eq!(cargo[0], "clean --quiet --package store");
    let (built, folder) = cargo[1]
        .split_once(" SQLX_OFFLINE_DIR=")
        .unwrap_or_default();
    assert_eq!(
        built,
        "check --quiet --locked --all-targets --package store SQLX_OFFLINE=false"
    );
    assert!(
        folder.ends_with(&format!("/store DATABASE_URL={address}"))
            && folder.contains("/target/xtask/queries-"),
        "{folder}"
    );
}

/// Descriptions that the macros write alike pass, and a server that the caller gave is reached by the `psql` of the `PATH`, with the password in its variables alone.
///
/// Scenario: the store's descriptions are made what the macros write, and the check runs with the server named and no container; then with no server named over a workspace that keeps no description.
///
/// Expected behavior:
/// - the first exits 0 and finds nothing;
/// - `psql` is given the address without the password, and the password, as the address writes it once read, in `PGPASSWORD`;
/// - the second exits 0, finds nothing and asks no program.
#[test]
fn descriptions_written_alike_pass_and_a_given_server_is_reached_by_its_psql() {
    let tree = stored("queries-alike");
    tree.write("crates/store/.sqlx/query-stale.json", "{\"a\": 2}\n");
    tree.run("rm crates/store/.sqlx/query-left.json");
    tree.write("crates/store/.sqlx/query-new.json", "{\"a\": 1}\n");

    let alike = queries(&tree, &[("FIRSTORDER_TEST_POSTGRES_URL", &server())]);
    let psql = logged(&tree, "psql.log");
    logged(&tree, "cargo.log");
    tree.run("rm -r crates/store/.sqlx");
    let none = queries(&tree, &[]);
    let after = [logged(&tree, "psql.log"), logged(&tree, "cargo.log")];

    assert!(
        alike.exit == Some(0) && alike.out.is_empty(),
        "{}{}",
        alike.out,
        alike.err
    );
    let database = psql
        .first()
        .and_then(|first| first.split_once("CREATE DATABASE "))
        .and_then(|(_, rest)| rest.split_once(' '))
        .map_or_default(|(name, _)| name.to_owned());
    let on =
        |name: &str| format!("--dbname postgresql://firstorder@127.0.0.1:49153/{name} --no-psqlrc");
    assert_eq!(psql.len(), 5, "{psql:?}");
    assert!(
        psql[0].starts_with(&on("postgres"))
            && psql[1].starts_with(&on(&database))
            && psql.iter().all(|line| line.ends_with(" PGPASSWORD=p@ss")),
        "{psql:?}"
    );
    assert!(
        none.exit == Some(0) && none.out.is_empty() && after.iter().all(Vec::is_empty),
        "{}{after:?}",
        none.err
    );
}

/// The option `options` as the addresses of the test write it, with a space as `%20` or as a form writes it, `+`, and as `psql` and the macros are given it, which libpq and sqlx read alike.
const SEARCHED: &str = "options=-c%20search_path%3Dpublic";

/// Runs the check in `tree` at `address`, inside the container `container` where one is named, and returns what it said, and the lines of the logs of `psql`, cargo and Docker, which it forgets.
fn ran(tree: &Tree, address: &str, container: Option<&str>) -> (Said, [Vec<String>; 3]) {
    let mut with = vec![("FIRSTORDER_TEST_POSTGRES_URL", address)];
    with.extend(container.map(|name| ("FIRSTORDER_TEST_POSTGRES_CONTAINER", name)));
    let said = queries(tree, &with);
    let logs = ["psql.log", "cargo.log", "docker.log"].map(|log| logged(tree, log));
    (said, logs)
}

/// A password that the address gives as an option, beside a host or a socket, reaches `psql` in its variables alone, and an option's user and the address's other options reach it too, each as sqlx reads it.
///
/// Scenario: the store's descriptions are made what the macros write, and the check runs with no container at two addresses that give the password as an option, after `options`, whose space one writes as `%20` and the other as `+`: one of a host, which gives `sslmode` too, and one of a socket, which gives the database, the socket's folder and the user as options too; then with a container, at the socket's address and at a host's whose own part names a user with a character written as `%40`.
///
/// Expected behavior:
/// - each exits 0 and finds nothing;
/// - no word that `psql` is given holds the password, as the address writes it or once read, nor the option `dbname`; `PGPASSWORD` holds the password once read, at each of the five calls;
/// - `psql` is given the address's other options, `options` with its space as `%20`, and each database by its address: the maintenance database to make and remove the run's own, and the run's own to run its migrations;
/// - the macros are given the address of the run's database, with the password, `options` as `psql` is, and no `dbname`;
/// - inside the container, `psql` is given the user, the option's or the address's own once read, and the run's database by its name.
#[test]
fn a_password_given_as_an_option_reaches_psql_by_its_variable_alone() {
    const OPTION: &str = "password";
    let tree = stored("queries-options");
    tree.write("crates/store/.sqlx/query-stale.json", "{\"a\": 2}\n");
    tree.run("rm crates/store/.sqlx/query-left.json");
    tree.write("crates/store/.sqlx/query-new.json", "{\"a\": 1}\n");
    let host = format!(
        "postgresql://firstorder@127.0.0.1:49153/postgres?sslmode=disable&{SEARCHED}&{OPTION}={WORD}"
    );
    let socket = format!(
        "postgresql:///?dbname=postgres&host=%2Fvar%2Frun%2Fpostgresql&user=firstorder&options=-c+search_path%3Dpublic&{OPTION}={WORD}"
    );
    let runs = [(&host, "sslmode=disable"), (&socket, "user=firstorder")]
        .map(|(address, option)| (ran(&tree, address, None), option));
    let encoded = format!("postgresql://fir%40st:{WORD}@127.0.0.1:49153/postgres");
    let contained = [(&socket, "firstorder"), (&encoded, "fir@st")]
        .map(|(address, user)| (ran(&tree, address, Some("pg")), user));

    for ((said, [psql, cargo, _]), option) in &runs {
        assert!(
            said.exit == Some(0) && said.out.is_empty(),
            "{}{}",
            said.out,
            said.err
        );
        let database = psql
            .first()
            .and_then(|first| first.split_once("CREATE DATABASE "))
            .and_then(|(_, rest)| rest.split_once(' '))
            .map_or_default(|(name, _)| name.to_owned());
        let words: Vec<&str> = psql
            .iter()
            .filter_map(|line| line.strip_suffix(" PGPASSWORD=p@ss"))
            .collect();
        let named = |line: &str, name: &str| {
            let parts = [
                format!("/{name}?"),
                (*option).to_owned(),
                SEARCHED.to_owned(),
            ];
            let address = line.split(' ').nth(1).unwrap_or_default();
            parts.iter().all(|part| address.contains(part))
        };
        assert!(
            words.len() == 5
                && words.iter().all(|line| !["p@ss", "p%40ss", "dbname="]
                    .iter()
                    .any(|part| line.contains(part)))
                && [words[0], words[4]]
                    .iter()
                    .all(|line| named(line, "postgres"))
                && words[1..4].iter().all(|line| named(line, &database)),
            "{psql:?}"
        );
        let given = [
            format!("/{database}?"),
            "password=p%40ss".to_owned(),
            SEARCHED.to_owned(),
        ];
        assert!(
            cargo
                .get(1)
                .is_some_and(|built| given.iter().all(|part| built.contains(part))
                    && !built.contains("dbname=")),
            "{cargo:?}"
        );
    }
    for ((said, [_, _, docker]), user) in &contained {
        assert_eq!(said.exit, Some(0), "{}", said.err);
        let migrated = format!("exec pg psql --username {user} --dbname {} ", made(docker));
        assert!(
            docker
                .get(1)
                .is_some_and(|line| line.starts_with(&migrated)),
            "{docker:?}"
        );
    }
}

/// A build that fails against the migrated database is a failed tool, in cargo's words, and the database is removed all the same; a removal that fails is a failed tool too.
///
/// Scenario: the check runs where the build fails, as a query that a migration no longer fits fails it; then where the build passes and the removal of the database fails.
///
/// Expected behavior:
/// - the first exits 2, finds nothing, and its failure quotes cargo's error;
/// - the last command that Docker is given removes the database;
/// - the second exits 2, finds nothing, and its failure names the database that `psql` could not remove, in `psql`'s words.
#[test]
fn a_build_that_fails_against_the_migrations_is_a_failed_tool() {
    let tree = stored("queries-failing");
    tree.write("build.fails", "");

    let said = queries(
        &tree,
        &[
            ("FIRSTORDER_TEST_POSTGRES_URL", &server()),
            ("FIRSTORDER_TEST_POSTGRES_CONTAINER", "pg"),
        ],
    );
    let docker = logged(&tree, "docker.log");
    tree.run("rm build.fails");
    tree.write("removal.fails", "");
    let kept = queries(
        &tree,
        &[
            ("FIRSTORDER_TEST_POSTGRES_URL", &server()),
            ("FIRSTORDER_TEST_POSTGRES_CONTAINER", "pg"),
        ],
    );
    let again = made(&logged(&tree, "docker.log"));

    assert!(
        kept.exit == Some(2)
            && kept.out.is_empty()
            && kept.err.contains(&format!(
                "could not remove the database `{again}`: ERROR: database is being accessed by other users"
            )),
        "{}",
        kept.err
    );
    assert!(
        said.exit == Some(2)
            && said.out.is_empty()
            && said
                .err
                .contains("error: error returned from database: column \"gone\" does not exist"),
        "{}",
        said.err
    );
    let database = made(&docker);
    assert!(
        docker.last().is_some_and(
            |last| last.ends_with(&format!("--command DROP DATABASE IF EXISTS {database}"))
        ),
        "{docker:?}"
    );
}

/// A stand-in for Docker that runs a migration which reads the setting `firstorder.callers` as Postgres would: it refuses, in the migration's own words, unless the run set that setting first.
const ASKING: &str = "#!/bin/sh\necho \"$*\" >> docker.log\ncase \"$*\" in *ASKS*) case \"$*\" in *\"SELECT set_config('firstorder.callers', current_user, false);\"*) ;; *) echo 'ERROR:  The grants were not told the callers'\"'\"' name: tell the run `firstorder.callers`.' >&2; exit 1 ;; esac ;; esac\nexit 0\n";

/// Returns the store's repository, made alike in its descriptions, with a fourth migration that reads the setting `firstorder.callers`, and its manifest with `declared` under `[package.metadata.migrations]`, or no such table where none.
fn asking(name: &str, declared: Option<&str>) -> Tree {
    let tree = stored(name);
    tree.write("crates/store/.sqlx/query-stale.json", "{\"a\": 2}\n");
    tree.run("rm crates/store/.sqlx/query-left.json");
    tree.write("crates/store/.sqlx/query-new.json", "{\"a\": 1}\n");
    tree.write("crates/store/migrations/11_grants.sql", "ASKS callers;");
    let table = declared
        .map_or_default(|declared| format!("\n[package.metadata.migrations]\n{declared}\n"));
    let manifest =
        format!("[package]\nname = \"store\"\nversion = \"0.0.0\"\nedition = \"2024\"\n{table}");
    tree.write("crates/store/Cargo.toml", &manifest);
    tree.write("docker", ASKING);
    tree
}

/// A crate that declares the settings that its migrations are told has each of its migrations told them, each as the role that the migration's own session runs as, in the declaration's order, and its migrations run.
///
/// Scenario: the store declares `told = ["callers", "platform"]`, and its migration 11 refuses unless `firstorder.callers` is set; the check runs inside the server's container.
///
/// Expected behavior:
/// - it exits 0 and finds nothing;
/// - each of the four migrations that `psql` runs is given, before its own text, a statement that sets `firstorder.callers`, then one that sets `firstorder.platform`, each to the session's own role.
#[test]
fn a_crate_that_declares_what_its_migrations_are_told_has_them_told() {
    let tree = asking("queries-told", Some("told = [\"callers\", \"platform\"]"));

    let said = queries(
        &tree,
        &[
            ("FIRSTORDER_TEST_POSTGRES_URL", &server()),
            ("FIRSTORDER_TEST_POSTGRES_CONTAINER", "pg"),
        ],
    );
    let docker = tree.read("docker.log");

    assert!(
        said.exit == Some(0) && said.out.is_empty(),
        "{}{}",
        said.out,
        said.err
    );
    let told = "SELECT set_config('firstorder.callers', current_user, false);\nSELECT set_config('firstorder.platform', current_user, false);\n";
    for migration in [
        "CREATE TABLE log ();",
        "CREATE TABLE card ();",
        "CREATE TABLE lane ();",
        "ASKS callers;",
    ] {
        assert!(
            docker.contains(&format!("--command {told}{migration}")),
            "{docker}"
        );
    }
}

/// A migration that reads a setting that its crate does not declare fails the check in the migration's own words, and the database is removed all the same.
///
/// Scenario: the store's manifest declares nothing under `[package.metadata.migrations]`, and its migration 11 refuses unless `firstorder.callers` is set; the check runs inside the server's container.
///
/// Expected behavior:
/// - it exits 2 and finds nothing, and its failure names the migration and quotes the migration's sentence, and its fix says to correct the migration, and where it reads a setting, to declare its key in `told` under `[package.metadata.migrations]` in the crate's manifest, by path;
/// - no migration is given a statement that sets a setting;
/// - the last command that Docker is given removes the database.
#[test]
fn a_migration_that_reads_a_setting_that_its_crate_does_not_declare_fails_in_its_own_words() {
    let tree = asking("queries-untold", None);

    let said = queries(
        &tree,
        &[
            ("FIRSTORDER_TEST_POSTGRES_URL", &server()),
            ("FIRSTORDER_TEST_POSTGRES_CONTAINER", "pg"),
        ],
    );
    let docker = tree.read("docker.log");

    assert!(
        said.exit == Some(2)
            && said.out.is_empty()
            && said.err.contains(
                "could not run the migration `crates/store/migrations/11_grants.sql`: ERROR:"
            )
            && said.err.contains(
                "The grants were not told the callers' name: tell the run `firstorder.callers`. — fix: Correct the migration as `psql` says, and where it reads a setting `firstorder.<key>`, declare its key in `told` under `[package.metadata.migrations]` in `crates/store/Cargo.toml`, so that the check tells it; where `psql` cannot be run,"
            ),
        "{}",
        said.err
    );
    assert!(!docker.contains("set_config"), "{docker}");
    let last = docker
        .trim_end()
        .rsplit_once("--command DROP DATABASE IF EXISTS ");
    assert!(
        last.is_some_and(
            |(_, name)| name.starts_with("firstorder_described_") && !name.contains('\n')
        ),
        "{docker}"
    );
}
