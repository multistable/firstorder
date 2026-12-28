// SPDX-License-Identifier: Apache-2.0
//! What `verify` starts beside the checks: a throwaway Postgres for the tests that need one, on which the check of the descriptions of queries runs too; and the programs that the tests start, each run once before those of the member `crates`. A stand-in `docker` answers, and writes down each command that it is given. And what it leaves out: a check that asks for a variable which is not `yes`.

mod asks;
mod postgres;
mod programs;
mod queries;
mod runs;
mod unhad;
mod unread;

use crate::tree::Tree;

/// A stand-in for Docker. It writes its words as a line of `docker.log`, and answers as a daemon that holds no image would, but where the files `held`, `down`, `unpulled`, `stopped`, `failing`, `waiting`, `unremoved` or `slow` say otherwise. Where it is `slow`, the next removal takes a second, and then writes `removed` as a line of `docker.log`. Where it is `down`, it says what that file holds, and fails. A start writes the password of its variables as a line of `password.seen`. Where it is `failing`, the wait until the server answers writes `asking`, lasts until `go` is there, and then fails as where it is `stopped`, once. Where it is `waiting`, the wait until the server answers lasts until the test check of `other` has run, and then says so in `asked.seen`. A listing of containers prints what `listed` holds, and fails where `unlisted` is there.
const DOCKER: &str = r"#!/bin/sh
echo $* >> docker.log
if [ -e down ]; then
    cat down >&2
    exit 1
fi
case $1 in
    image) [ -e held ] && exit 0; echo 'Error response from daemon: No such image' >&2; exit 1 ;;
    pull) [ -e unpulled ] && { echo 'Error response from daemon: Head: dial tcp: i/o timeout' >&2; exit 1; }; exit 0 ;;
    rm) [ -e unremoved ] && { echo 'Error response from daemon: cannot remove container: could not kill: permission denied' >&2; exit 1; }; [ -e slow ] && { rm slow; sleep 1; echo removed >> docker.log; }; exit 0 ;;
    run) echo ${POSTGRES_PASSWORD:-} >> password.seen; echo 0123abcd; exit 0 ;;
    port) echo 127.0.0.1:49153; echo '[::1]:49153'; exit 0 ;;
    ps) [ -e unlisted ] && { echo 'Error response from daemon: listing is not allowed' >&2; exit 1; }; [ -e listed ] && cat listed; exit 0 ;;
    exec) [ -e stopped ] && { echo 'Error response from daemon: No such container:' $2 >&2; exit 1; }; [ -e failing ] && { touch asking; until [ -e go ]; do sleep 0.02; done; rm failing; echo 'Error response from daemon: No such container:' $2 >&2; exit 1; }; [ -e waiting ] && { until [ -e other.seen ]; do sleep 0.02; done; touch asked.seen; }; exit 0 ;;
esac
exit 1
";

/// The image, as the tests' `tools.toml` pins it.
pub(super) const IMAGE: &str = "public.ecr.aws/docker/library/postgres:16.15@sha256:ca0bd484cb98bf4b24eb1010e73fb3fcbd6714d240fbc1a10eea5b7dbecb641d";

/// The member `crates`, which holds the crate `firstorder-pg`, has a lint and two test checks, each of which writes down the variable that gives the server, in `<check>.seen`, and the one that names its container, in `<check>.container`; where a file `<check>.fails` says so, prints it on both streams and fails, and where `<check>.hangs` does, prints it on both and waits without end. The member `other` has one such test check.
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
pub(super) fn needing(name: &str) -> Tree {
    let tree = Tree::new(name, MEMBERS);
    tree.write("nothing.txt", "");
    tree.write(
        "seen.sh",
        "printf %s \"$FIRSTORDER_TEST_POSTGRES_URL\" > \"$1.seen\"\nprintf %s \"$FIRSTORDER_TEST_POSTGRES_CONTAINER\" > \"$1.container\"\n[ -e \"$1.fails\" ] || [ -e \"$1.hangs\" ] || exit 0\necho \"connecting to $FIRSTORDER_TEST_POSTGRES_URL\"\necho \"refused by $FIRSTORDER_TEST_POSTGRES_URL\" >&2\n[ -e \"$1.hangs\" ] && exec sleep 30\nexit 1\n",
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

/// Returns the passwords that the stand-in for Docker was given, one for each start, and forgets them.
pub(super) fn passwords(tree: &Tree) -> Vec<String> {
    let said = tree.run("sh says.sh password.seen 0 1").out;
    tree.run("rm -f password.seen");
    said.lines().map(str::to_owned).collect()
}

/// Returns the commands that the stand-in for Docker was given, and forgets them.
pub(super) fn given(tree: &Tree) -> Vec<String> {
    let said = tree.run("sh says.sh docker.log 0 1").out;
    tree.run("rm -f docker.log");
    said.lines().map(str::to_owned).collect()
}

/// Returns what the label `key` of the repository's container holds: `firstorder.checkout`, its checkout's folder, or `firstorder.host`, the host that the run saw it from.
pub(super) fn labelled(given: &[String], key: &str) -> String {
    let run = given.iter().find(|line| line.starts_with("run "));
    let words = run.map(|line| line.split_whitespace().collect::<Vec<_>>());
    let opening = format!("{key}=");
    let label = words.and_then(|words| {
        let mut pairs = words.windows(2).filter(|pair| pair[0] == "--label");
        pairs
            .find_map(|pair| pair[1].strip_prefix(&opening))
            .map(str::to_owned)
    });
    label.unwrap_or_default()
}

/// Returns the name that `verify` gives the container of the repository.
pub(super) fn container(given: &[String]) -> String {
    let run = given.iter().find(|line| line.starts_with("run "));
    let words = run.map(|line| line.split_whitespace().collect::<Vec<_>>());
    let named = words.and_then(|words| {
        let at = words.iter().position(|word| *word == "--name")?;
        words.get(at + 1).map(|name| (*name).to_owned())
    });
    named.unwrap_or_default()
}
