// SPDX-License-Identifier: Apache-2.0
//! What an install takes out of a tool's archive: its one program, and nothing else, whatever the archive holds.

use super::{pin, pinned, sum};
use crate::tree::Tree;

/// The program 1.2.3, as `pinned` writes it.
const PROGRAM: &str = "#!/bin/sh\necho {root}/1.2.3\nexit 1\n";

/// Returns what `find` lists of the tools' folder: its files and its links.
fn installed(tree: &Tree) -> Vec<String> {
    let listed = tree.run("find target/tools -type f -o -type l").out;
    let mut listed: Vec<String> = listed.lines().map(str::to_owned).collect();
    listed.sort();
    listed
}

/// An archive gives its program alone: no other entry is written, whatever path the archive gives it, and a zip gives it as a tarball does.
///
/// Scenario: a tarball and a zip each hold the program beside a file of its own and an entry whose name climbs out of the archive's folder; each is pinned and installed in turn.
///
/// Expected behavior:
/// - each install exits 0, and the check runs version 1.2.3;
/// - the tools' folder holds the program and its link alone, and the climbing entry is written nowhere.
#[test]
fn an_archive_gives_its_program_alone() {
    let tree = pinned("pinned-alone");
    tree.write("pack/pinned", PROGRAM);
    tree.run("chmod +x pack/pinned");
    tree.write("pack/other", "");
    tree.write("escaped", "");
    tree.run("tar -czPf pinned-1.2.3.tar.gz -C pack pinned other ../escaped");
    tree.write(
        "zipped.sh",
        "cd pack && zip --quiet ../pinned-1.2.3.zip pinned other ../escaped\n",
    );
    tree.run("sh zipped.sh");
    tree.run("rm escaped");
    let program = sum(&tree, "pack/pinned");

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

/// An entry in the program's place that is a link is no program: what it points at is not taken, and the install fails.
///
/// Scenario: the archive's entry of the program's name is a link that climbs out of the tools' folder to a file whose bytes are the pinned program's.
///
/// Expected behavior:
/// - the install exits 2, and says that the program is not the pinned one;
/// - nothing is left in the tools' folder that reads as installed.
#[test]
fn a_link_in_the_program_s_place_is_refused() {
    let tree = pinned("pinned-linked");
    tree.write("escaped", PROGRAM);
    tree.write("pack/.keep", "");
    tree.run("ln -s ../../../../escaped pack/pinned");
    tree.run("tar -czf pinned-1.2.3.tar.gz -C pack pinned");
    let url = "file://{root}/pinned-1.2.3.tar.gz";
    let archive = sum(&tree, "pinned-1.2.3.tar.gz");
    pin(&tree, url, [&archive, &sum(&tree, "escaped")]);

    let said = tree.xtask("doctor --install");

    assert_eq!((said.exit, said.out), (Some(2), String::new()));
    let why = "`pinned` of its archive is not the one that `program_sha256` pins";
    assert!(said.err.contains(why), "{}", said.err);
    assert_eq!(installed(&tree), Vec::<String>::new());
}

/// A program is named from its archive's top, and never outside the tools' folder.
///
/// Scenario: the row names its program as a path that climbs out, as one from the root, with a `.`, and as nothing.
///
/// Expected behavior:
/// - `verify` and the install exit 2, and say what is wrong with the row;
/// - nothing is installed.
#[test]
fn a_program_named_outside_its_archive_s_folder_is_refused() {
    let tree = pinned("pinned-outside");
    let row = tree.read("tools/xtask/tools.toml");

    for program in ["../pinned", "/pinned", "./pinned", ""] {
        let named = format!("program = \"{program}\"");
        let wrong = row.replace("program = \"pinned\"", &named);
        tree.write("tools/xtask/tools.toml", &wrong);

        for line in ["verify", "doctor --install"] {
            let said = tree.xtask(line);

            assert_eq!(said.exit, Some(2), "{program}: {line}");
            let why = format!(
                "the program `{program}` of `pinned` is not a path within its archive's folder"
            );
            assert!(said.err.contains(&why), "{program}: {}", said.err);
        }
    }
    assert_ne!(tree.run("ls target/tools").exit, Some(0));
}
