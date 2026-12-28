// SPDX-License-Identifier: Apache-2.0
//! What an install takes out of a tool's archive: its one program, and nothing else, whatever the archive holds.

use super::{pin, pinned, says, sum};
use crate::tree::Tree;

/// Returns what `find` lists of the tools' folder: its files and its links.
pub(super) fn installed(tree: &Tree) -> Vec<String> {
    let listed = tree.run("find target/tools -type f -o -type l").out;
    let mut listed: Vec<String> = listed.lines().map(str::to_owned).collect();
    listed.sort();
    listed
}

/// An archive gives its program alone: no other entry is written, whatever path the archive gives it, and a zip gives it as a tarball does.
///
/// Scenario: a tarball and a zip each hold the program beside a file of its own and an entry whose name climbs three folders, so that an unpacker that wrote it from the install's own folder would put it at the tree's root; each entry holds bytes of its own; each archive is pinned and installed in turn.
///
/// That a zip is read by `unzip` is held on Linux alone: macOS's `tar` reads a zip too.
///
/// Expected behavior:
/// - each install exits 0, and the check runs version 1.2.3;
/// - the tools' folder holds the program and its link alone, and the climbing entry is written nowhere in the tree.
#[test]
fn an_archive_gives_its_program_alone() {
    let tree = pinned("pinned-alone");
    tree.write("deep/er/pack/pinned", &says("1.2.3"));
    tree.run("chmod +x deep/er/pack/pinned");
    tree.write("deep/er/pack/other", "other\n");
    tree.write("escaped", "escaped\n");
    let entries = "pinned other ../../../escaped";
    tree.run(&format!(
        "tar -czPf pinned-1.2.3.tar.gz -C deep/er/pack {entries}"
    ));
    tree.write(
        "zipped.sh",
        &format!("cd deep/er/pack && zip --quiet ../../../pinned-1.2.3.zip {entries}\n"),
    );
    tree.run("sh zipped.sh");
    tree.run("rm escaped");
    let program = sum(&tree, "deep/er/pack/pinned");

    for archive in ["pinned-1.2.3.tar.gz", "pinned-1.2.3.zip"] {
        tree.run("rm -rf target");
        let url = format!("file://{{root}}/{archive}");
        let archived = sum(&tree, archive);
        pin(&tree, &url, [&archived, &program]);

        let said = tree.xtask("doctor --install");

        assert_eq!(said.exit, Some(0), "{archive}: {}", said.err);
        assert!(
            tree.xtask("verify").out.contains("] 1.2.3:1: "),
            "{archive}"
        );
        let mut alone = vec![
            format!("target/tools/{archived}/pinned"),
            "target/tools/bin/pinned".to_owned(),
        ];
        alone.sort();
        assert_eq!(installed(&tree), alone, "{archive}");
        assert_eq!(tree.run("find . -name escaped").out, "", "{archive}");
    }
}

/// An archive that does not hold the row's program is refused in its unpacker's words, and the row's program is the first thing to see to.
///
/// Scenario: a tarball and a zip hold the program, and the row names another, which neither holds; each is pinned and installed in turn.
///
/// Expected behavior:
/// - each install exits 2, says that its unpacker failed taking that program out, and asks to see that the archive holds it as the table names it;
/// - nothing is installed.
#[test]
fn an_archive_that_lacks_the_row_s_program_is_refused() {
    let tree = pinned("pinned-lacking");
    tree.write("pack/pinned", &says("1.2.3"));
    tree.run("tar -czf pinned-1.2.3.tar.gz -C pack pinned");
    tree.write(
        "zipped.sh",
        "cd pack && zip --quiet ../pinned-1.2.3.zip pinned\n",
    );
    tree.run("sh zipped.sh");
    let program = sum(&tree, "pack/pinned");

    for (archive, unpacker) in [
        ("pinned-1.2.3.tar.gz", "tar"),
        ("pinned-1.2.3.zip", "unzip"),
    ] {
        let url = format!("file://{{root}}/{archive}");
        pin(&tree, &url, [&sum(&tree, archive), &program]);
        let row = tree.read("tools/xtask/tools.toml");
        let lacking = row.replace("program = \"pinned\"", "program = \"absent\"");
        tree.write("tools/xtask/tools.toml", &lacking);

        let said = tree.xtask("doctor --install");

        assert_eq!((said.exit, said.out), (Some(2), String::new()), "{archive}");
        let why = format!("tool `pinned` failed: `{unpacker}` ended with exit status: ");
        let taking = "taking `absent` out of its archive: ";
        let fix = "fix: See that its archive holds `absent`, as `tools/xtask/tools.toml` names it, and mend what";
        for words in [why.as_str(), taking, fix] {
            assert!(said.err.contains(words), "{archive}: {}", said.err);
        }
        assert_eq!(installed(&tree), Vec::<String>::new(), "{archive}");
    }
}

/// An unpacker that fails for a reason of its own is refused in its own words, and the archive is not said to lack the program.
///
/// Scenario: the archive holds the row's program, and the `tar` first on `PATH` says that the disk is full and fails.
///
/// Expected behavior:
/// - the install exits 2, and its refusal carries the unpacker's last line of error;
/// - it does not say that the archive holds no such program;
/// - nothing is installed.
#[test]
fn an_unpacker_that_fails_is_refused_in_its_own_words() {
    let tree = pinned("pinned-unpacker");
    let full = "#!/bin/sh\necho 'tar: write error: No space left on device' >&2\nexit 1\n";
    tree.write("tar", full);
    tree.run("chmod +x tar");

    let said = tree.xtask("doctor --install");

    assert_eq!((said.exit, said.out), (Some(2), String::new()));
    let why = "taking `pinned` out of its archive: tar: write error: No space left on device";
    assert!(said.err.contains(why), "{}", said.err);
    assert!(!said.err.contains("holds no"), "{}", said.err);
    assert_eq!(installed(&tree), Vec::<String>::new());
}

/// An entry in the program's place that is a link is no program: what it points at is not taken, and the install fails.
///
/// Scenario: the archive's entry of the program's name is a link that climbs out of the tools' folder to a file whose bytes are the pinned program's.
///
/// Expected behavior:
/// - the install exits 2, and says that the archive holds no such program;
/// - nothing is left in the tools' folder that reads as installed.
#[test]
fn a_link_in_the_program_s_place_is_refused() {
    let tree = pinned("pinned-linked");
    tree.write("escaped", &says("1.2.3"));
    tree.write("pack/.keep", "");
    tree.run("ln -s ../../../../escaped pack/pinned");
    tree.run("tar -czf pinned-1.2.3.tar.gz -C pack pinned");
    let url = "file://{root}/pinned-1.2.3.tar.gz";
    let archive = sum(&tree, "pinned-1.2.3.tar.gz");
    pin(&tree, url, [&archive, &sum(&tree, "escaped")]);

    let said = tree.xtask("doctor --install");

    assert_eq!((said.exit, said.out), (Some(2), String::new()));
    let why = "Its archive holds no `pinned` that `tar` can take out";
    assert!(said.err.contains(why), "{}", said.err);
    assert_eq!(installed(&tree), Vec::<String>::new());
}

/// A program is named from its archive's top by plain names, never outside the tools' folder, and never as what an unpacker reads as an option or a pattern.
///
/// Scenario: the row names its program as a path that climbs out at its start and after its first part, as one from the root, with a `.`, as nothing, as an option, and with each of a pattern's characters.
///
/// Expected behavior:
/// - `verify` and the install exit 2, and say what is wrong with the row;
/// - nothing is installed.
#[test]
fn a_program_named_outside_its_archive_s_folder_is_refused() {
    let tree = pinned("pinned-outside");
    let row = tree.read("tools/xtask/tools.toml");
    let refused = [
        "../pinned",
        "pinned/../../../../pinned",
        "/pinned",
        "./pinned",
        "",
        "-v",
        "--to-command=touch pwned",
        "bin/-v",
        "pin*",
        "pin?ed",
        "pin[n]ed",
        "pin\\ned",
    ];

    for program in refused {
        let named = format!("program = '{program}'");
        let wrong = row.replace("program = \"pinned\"", &named);
        tree.write("tools/xtask/tools.toml", &wrong);

        for line in ["verify", "doctor --install"] {
            let said = tree.xtask(line);

            assert_eq!(said.exit, Some(2), "{program}: {line}");
            let why = format!(
                "the program `{program}` of `pinned` is not a path of plain names within its archive's folder"
            );
            assert!(said.err.contains(&why), "{program}: {}", said.err);
        }
    }
    assert_ne!(tree.run("ls target/tools").exit, Some(0));
}
