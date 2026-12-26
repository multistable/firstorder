// SPDX-License-Identifier: Apache-2.0
//! What `gen` makes of how a generator ends.

use crate::guides::guides;

/// A generator that fails is a failure of the check, whatever it had printed: what it did not reach was not judged.
///
/// Scenario: in a repository whose guides keep every rule, a shell stands for `cargo`, and the script `run`, which it is told to run, for the program that writes the schemas. The script ends well, and `gen` runs. Then it names a stale file, says on its error what stopped it, and exits 1, as a program of Rust's that fails does, and then 101, as cargo does where it cannot build it; and at the last 6, as the generator does where a file is stale. After each, `gen --check` runs, then `gen`.
///
/// Expected behavior:
/// - at 1 and at 101, both exit 2, print no finding, and say that the generator failed and what it said;
/// - at 6, the check exits 1 with one finding of `gen`, at the file that it named, and `gen` exits 2, naming the file as one that it leaves.
#[test]
fn a_generator_that_fails_after_a_stale_file_is_a_failure() {
    let tree = guides("generators", &[]);
    tree.run("ln -s /bin/sh cargo");
    tree.write("run", "exit 0\n");
    let first = tree.xtask("gen");
    assert_eq!(first.exit, Some(0), "{}", first.err);
    let ends = |exit: u8| {
        let script = format!("echo 'stale a.json: write it'\necho 'no room' >&2\nexit {exit}\n");
        tree.write("run", &script);
        ["gen --check", "gen"].map(|line| tree.xtask(line))
    };

    for exit in [1, 101] {
        for said in ends(exit) {
            assert_eq!((said.exit, said.out.as_str()), (Some(2), ""), "{exit}");
            let says = "A generator failed: no room";
            assert!(said.err.contains(says), "{exit}: {}", said.err);
        }
    }
    let [check, write] = ends(6);
    assert_eq!(check.exit, Some(1), "{}", check.err);
    assert!(check.out.starts_with("[gen] a.json:1: "), "{}", check.out);
    assert_eq!(check.out.lines().count(), 1, "{}", check.out);
    assert_eq!(write.exit, Some(2), "{}", write.err);
    let leaves = "`gen` leaves `a.json`, which no source writes";
    assert!(write.err.contains(leaves), "{}", write.err);
}
