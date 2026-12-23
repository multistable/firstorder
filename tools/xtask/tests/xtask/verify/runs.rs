// SPDX-License-Identifier: Apache-2.0
//! Runs beside each other: of one checkout, neither removes the server of the other; of two checkouts, their containers have two names.

use super::{container, given, needing};

/// A second run of a checkout waits while the first holds the server, and says so; then it starts its own.
///
/// Scenario: a run's test check waits until it is let go; meanwhile a second run of the same checkout starts, and is seen to wait. Then the first is let go, and its removal of its container takes a second.
///
/// Expected behavior:
/// - while the second waits, Docker has been given the first run's start alone, and no removal after it;
/// - the second says on standard error that it waits, and for what;
/// - both exit 0, and Docker is given the second run's first call only once the first run's removal has ended.
#[test]
fn a_second_run_of_a_checkout_waits_for_the_first_ones_server() {
    let tree = needing("postgres-two-runs");
    tree.write(
        "seen.sh",
        "[ \"$1\" = test ] || exit 0\ntouch started\nuntil [ -e go ]; do sleep 0.02; done\n",
    );
    tree.write(
        "both.sh",
        "\"$1\" verify --member crates 2> first.err &\nfirst=$!\nuntil [ -e started ]; do sleep 0.02; done\n\"$1\" verify --member crates 2> second.err &\nsecond=$!\nuntil grep -q waits second.err; do sleep 0.02; done\ncp docker.log during.log\ntouch slow go\nwait $first || exit 3\nwait $second || exit 4\n",
    );

    let said = tree.run(&format!("sh both.sh {}", env!("CARGO_BIN_EXE_xtask")));

    assert_eq!(
        said.exit,
        Some(0),
        "{}{}",
        tree.read("first.err"),
        tree.read("second.err")
    );
    let during: Vec<String> = tree.read("during.log").lines().map(str::to_owned).collect();
    let all = given(&tree);
    let name = container(&all);
    // A start is six calls, and the listing of what other checkouts left behind once its server answers.
    let start = |at: usize| all.get(at..at + 7).map(<[String]>::to_vec);
    assert_eq!(start(0), Some(during.clone()));
    assert_eq!(
        during.iter().filter(|line| line.starts_with("rm ")).count(),
        1
    );
    assert_eq!(all.get(7), Some(&format!("rm --force {name}")));
    assert_eq!(all.get(8).map(String::as_str), Some("removed"));
    assert_eq!(start(9), Some(during));
    assert_eq!(all.len(), 17);
    let waits = "note: waits for another run of this checkout, which holds `target/xtask/postgres.lock` until it has removed its throwaway Postgres\n";
    assert!(
        tree.read("second.err").starts_with(waits),
        "{}",
        tree.read("second.err")
    );
    assert!(!tree.read("first.err").contains("waits"));
}

/// A start that fails gives the checkout's lock back only once its container is removed, so that a second run never starts beside that removal.
///
/// Scenario: a run's wait until its server answers lasts until it is let go; meanwhile a second run of the same checkout starts, and is seen to wait. Then the first is let go: its wait fails as where the container stopped, and its removal of the container takes a second.
///
/// Expected behavior:
/// - the first run exits 2, and the second exits 0;
/// - Docker is given the second run's first call only once the first run's removal has ended.
#[test]
fn a_start_that_fails_gives_the_lock_back_once_its_container_is_removed() {
    let tree = needing("postgres-failed-two-runs");
    tree.write("failing", "");
    tree.write(
        "both.sh",
        "\"$1\" verify --member crates 2> first.err &\nfirst=$!\nuntil [ -e asking ]; do sleep 0.02; done\n\"$1\" verify --member crates 2> second.err &\nsecond=$!\nuntil grep -q waits second.err; do sleep 0.02; done\ntouch slow go\nwait $first\n[ $? = 2 ] || exit 3\nwait $second || exit 4\n",
    );

    let said = tree.run(&format!("sh both.sh {}", env!("CARGO_BIN_EXE_xtask")));

    assert_eq!(
        said.exit,
        Some(0),
        "{}{}",
        tree.read("first.err"),
        tree.read("second.err")
    );
    let all = given(&tree);
    let name = container(&all);
    let first = all.get(..6).map(<[String]>::to_vec);
    assert_eq!(all.get(6), Some(&format!("rm --force {name}")));
    assert_eq!(all.get(7).map(String::as_str), Some("removed"));
    assert_eq!(all.get(8..14).map(<[String]>::to_vec), first);
    // The second start lists what other checkouts left behind once its server answers; the first never got there.
    assert!(
        all.get(14).is_some_and(|line| line.starts_with("ps ")),
        "{all:?}"
    );
    assert_eq!(all.len(), 16);
}

/// Two checkouts give their containers two names, so that the runs of one never remove the server of the other.
///
/// Scenario: two checkouts of one repository are checked.
///
/// Expected behavior:
/// - each run exits 0;
/// - Docker is given two names, each of the form of the containers of `verify`.
#[test]
fn two_checkouts_give_two_names() {
    let trees = ["postgres-one-checkout", "postgres-another-checkout"].map(needing);

    let said = trees.each_ref().map(|tree| tree.xtask("verify"));

    for said in &said {
        assert_eq!(said.exit, Some(0), "{}", said.err);
    }
    let [one, another] = trees.each_ref().map(|tree| container(&given(tree)));
    assert!(one.starts_with("firstorder-verify-postgres-"), "{one}");
    assert!(
        another.starts_with("firstorder-verify-postgres-"),
        "{another}"
    );
    assert_ne!(one, another);
}
