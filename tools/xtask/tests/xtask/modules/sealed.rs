// SPDX-License-Identifier: Apache-2.0
//! What a module's checks run over: the files that git lists, each module's at its own path, and nothing else.

use super::{LOCK, MODULE, NULL, TAKEN, bare, defaulted, found, moduled};
use crate::tree::placed;

/// A file that git ignores changes no verdict.
///
/// Scenario: the module's greeting has a value of its own, which its test expects; and a person keeps another beside it, in a `terraform.tfvars` that git ignores and that Terraform reads wherever it stands.
///
/// Expected behavior:
/// - no check finds anything.
#[test]
fn a_file_that_git_ignores_changes_no_verdict() {
    let tree = moduled("modules-ignored", |tree| {
        defaulted(tree);
        tree.write(".gitignore", "*.tfvars\n");
        let own = "greeting = \"goodbye\"\n";
        tree.write(&format!("{MODULE}/terraform.tfvars"), own);
    });

    let found = found(&tree);

    assert_eq!(found, Vec::<String>::new());
}

/// A lock that git ignores pins nothing: the module that it stands in is refused as one with no lock, on the machine that holds it as in a clone.
///
/// Scenario: a module requires a Terraform provider beside Terraform's own, with a lower bound, and its lock pins it by a version and its hashes; and git ignores the lock.
///
/// Expected behavior:
/// - the one finding is TF-001's, at the lock.
#[test]
fn a_lock_that_git_ignores_pins_nothing() {
    let tree = moduled("modules-ignored-lock", |tree| {
        let main = format!("{MODULE}/main.tf");
        let requires = NULL.replace("BOUND", ">= 3.0");
        tree.write(&main, &format!("{}\n{requires}", tree.read(&main)));
        let hashes = "    \"h1:0000000000000000000000000000000000000000000=\",\n";
        let lock = LOCK.replace("HASHES", hashes);
        tree.write(&format!("{MODULE}/.terraform.lock.hcl"), &lock);
        tree.write(".gitignore", ".terraform.lock.hcl\n");
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!("TF-001 {MODULE}/.terraform.lock.hcl:1")],
        "{found:?}"
    );
}

/// A file of a module that cannot be read is told apart from a copy that cannot be written: only the second blames the folder that holds the copies.
///
/// Scenario: `layout` runs over the module twice: once where nobody may read its `main.tf`; and once where its files can be read, and the run may write no byte into any file, by the system's limit on a file's size.
///
/// Expected behavior:
/// - each run exits 2, with no finding;
/// - the first says in one line that `main.tf` cannot be read, with the machine's words, and to see that it can be;
/// - the second says in one line that `target/xtask` cannot hold the copy, with the machine's words, and to make it a folder that can be written to.
#[test]
fn a_file_that_cannot_be_read_is_told_apart_from_a_copy_that_cannot_be_written() {
    let tree = moduled("modules-unwritten", |_| {});
    let main = format!("{MODULE}/main.tf");
    // The signal of the limit is passed over, so that the write itself fails.
    tree.write(
        "full.sh",
        "trap '' XFSZ\nulimit -f 0\nexec \"$1\" modules layout\n",
    );

    tree.run(&format!("chmod 000 {main}"));
    let unread = tree.xtask("modules layout");
    tree.run(&format!("chmod 644 {main}"));
    let unwritten = tree.run(&format!("sh full.sh {}", env!("CARGO_BIN_EXE_xtask")));

    let failed = |why: &str| (Some(2), "", format!("tool `xtask` failed: {why}\n"));
    assert_eq!(
        (unread.exit, unread.out.as_str(), unread.err),
        failed(&format!(
            "`{main}` cannot be read: Permission denied (os error 13). — fix: See that it can be read."
        ))
    );
    assert_eq!(
        (unwritten.exit, unwritten.out.as_str(), unwritten.err),
        failed(
            "`target/xtask` cannot hold a copy of the files of `terraform/`: File too large (os error 27). — fix: Make `target/xtask` a folder that can be written to."
        )
    );
}

/// Two modules whose paths differ only in where a `/` and a `-` stand are each judged by their own files.
///
/// Scenario: `terraform/p-col` is a module that every check takes, and `terraform/p/col` requires a Terraform provider at an exact version, with no lock.
///
/// Expected behavior:
/// - the findings are TF-001's, at the second's folder and at its lock, and no other check's.
#[test]
fn two_modules_of_like_paths_are_judged_apart() {
    let tree = bare("modules-like");
    for folder in ["terraform/p-col", "terraform/p/col"] {
        tree.takes(TAKEN, folder);
    }
    let main = "terraform/p/col/main.tf";
    let requires = NULL.replace("BOUND", "3.2.3");
    tree.write(main, &format!("{}\n{requires}", tree.read(main)));

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            "TF-001 terraform/p/col/.terraform.lock.hcl:1",
            "TF-001 terraform/p/col:1",
        ],
        "{found:?}"
    );
}
