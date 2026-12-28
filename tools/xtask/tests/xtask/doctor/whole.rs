// SPDX-License-Identifier: Apache-2.0
//! A tool whose row gives a `tree`: the folder that its program stands in is installed whole, and is held to that one digest at the install and before each use.

use super::unpacked::installed;
use super::{pin, pinned, says, sum};
use crate::tree::Tree;

/// The files of the folder `pack`, in the order of the bytes of their paths, which is not that of their parts: each with the mode that the archive gives it, and the one that the install does.
const FILES: [(&str, &str, &str); 4] = [
    ("a-b", "610", "644"),
    ("a/b", "755", "755"),
    ("beside", "664", "644"),
    ("pinned", "700", "755"),
];

/// Returns a repository of git's for the test `name` that has a tarball and a zip of the folder `pack`, which holds the program among [`FILES`]; beside that folder each archive holds a file of its own, and an entry whose name climbs three folders.
fn packed(name: &str) -> Tree {
    let tree = pinned(name);
    for (file, mode, _) in FILES {
        let text = if file == "pinned" {
            says("1.2.3")
        } else {
            format!("{file}\n")
        };
        tree.write(&format!("deep/er/top/pack/{file}"), &text);
        tree.run(&format!("chmod {mode} deep/er/top/pack/{file}"));
    }
    tree.write("deep/er/top/other", "other\n");
    tree.write("escaped", "escaped\n");
    archived(&tree, "pack other ../../../escaped");
    tree.run("rm escaped");
    tree
}

/// Writes the tarball and the zip anew, with `entries` of the folder `deep/er/top`.
fn archived(tree: &Tree, entries: &str) {
    tree.run("rm -f pinned-1.2.3.tar.gz pinned-1.2.3.zip");
    tree.run(&format!(
        "tar -czPf pinned-1.2.3.tar.gz -C deep/er/top {entries}"
    ));
    let zip = "zip --quiet --recurse-paths --symlinks ../../../pinned-1.2.3.zip";
    tree.write("zipped.sh", &format!("cd deep/er/top && {zip} {entries}\n"));
    assert_eq!(tree.run("sh zipped.sh").exit, Some(0));
}

/// Returns the digest of the folder `pack`, worked out here as `tools.toml` says it.
fn digest(tree: &Tree) -> String {
    let said = FILES.map(|(file, _, mode)| {
        let sum = sum(tree, &format!("deep/er/top/pack/{file}"));
        format!("{mode} {sum} {file}\0")
    });
    tree.write("said", &said.concat());
    sum(tree, "said")
}

/// Pins the program `pack/pinned` of the archive `archive`, with the line `tree` in its row.
fn pin_whole(tree: &Tree, archive: &str, line: &str) {
    let sums = [archive, "deep/er/top/pack/pinned"].map(|file| sum(tree, file));
    let url = format!("file://{{root}}/{archive}");
    pin(tree, &url, [&sums[0], &sums[1]]);
    let row = tree.read("tools/xtask/tools.toml");
    let row = row.replace("program = \"pinned\"", "program = \"pack/pinned\"");
    tree.write("tools/xtask/tools.toml", &format!("{row}{line}\n"));
}

/// Returns the line of a row that gives `digest`.
fn line(digest: &str) -> String {
    format!("tree = \"{digest}\"")
}

/// Returns what the tools' folder holds, from the folder that the archive's SHA-256 names, where `files` of the folder `pack` are installed.
fn alone(tree: &Tree, archive: &str, files: &[&str]) -> Vec<String> {
    let archive = sum(tree, archive);
    let placed = files
        .iter()
        .map(|file| format!("target/tools/{archive}/pack/{file}"));
    let mut all: Vec<String> = placed.collect();
    all.push("target/tools/bin/pinned".to_owned());
    all.sort();
    all
}

/// A row that gives a `tree` has the program's folder installed whole, and nothing beside it; and a row of the same archive that gives none has the program alone.
///
/// Scenario: a tarball and a zip each hold the folder of the program, with three files beside it, one of them in a folder of its own, and beside that folder a file, and an entry whose name climbs three folders. The archives give the files other modes than an install does. Each archive is pinned with the folder's digest, worked out by the test, and installed; then without it, and installed anew.
///
/// Expected behavior:
/// - each install exits 0, `doctor` finds nothing, and the check runs version 1.2.3;
/// - with the digest, the tools' folder holds the four files of the folder and the link alone, and without it the program and the link alone;
/// - the climbing entry is written nowhere in the tree.
#[test]
fn a_folder_with_a_tree_is_installed_whole_and_nothing_beside_it() {
    let tree = packed("pinned-whole");
    let digest = line(&digest(&tree));
    let whole = FILES.map(|(file, ..)| file);

    for archive in ["pinned-1.2.3.tar.gz", "pinned-1.2.3.zip"] {
        for (row, files) in [(digest.as_str(), whole.as_slice()), ("", &["pinned"])] {
            tree.run("rm -rf target");
            pin_whole(&tree, archive, row);

            let said = tree.xtask("doctor --install");

            assert_eq!(said.exit, Some(0), "{archive}, `{row}`: {}", said.err);
            assert_eq!(tree.xtask("doctor").exit, Some(0), "{archive}, `{row}`");
            let checked = tree.xtask("verify").out;
            assert!(checked.contains("] 1.2.3:1: "), "{archive}, `{row}`");
            let alone = alone(&tree, archive, files);
            assert_eq!(installed(&tree), alone, "{archive}, `{row}`");
            let escaped = tree.run("find . -name escaped").out;
            assert_eq!(escaped, "", "{archive}, `{row}`");
        }
    }
}

/// A folder that is no longer the pinned one is not used, whichever of its files differs, and is put back.
///
/// Scenario: the folder is installed; then, one at a time, it gains a file, gains one in a folder of its own, gains a link, has a file changed, has the program changed, loses a file, has a file renamed, has a file made one that runs, has the program made one that runs as its owner, and is itself made a link to a copy of it; each time the checkout is checked and judged, and installed again.
///
/// Expected behavior:
/// - each time, the check does not run and `verify` exits 2, and `doctor` exits 1 with one finding of the tool, which says to install;
/// - each install exits 0 and leaves the pinned files alone, and `doctor` then finds nothing.
#[test]
fn a_folder_that_differs_is_not_used_and_is_put_back() {
    let tree = packed("pinned-whole-differs");
    let archive = "pinned-1.2.3.tar.gz";
    pin_whole(&tree, archive, &line(&digest(&tree)));
    assert_eq!(tree.xtask("doctor --install").exit, Some(0));
    let pack = format!("target/tools/{}/pack", sum(&tree, archive));
    let whole = alone(&tree, archive, &FILES.map(|(file, ..)| file));
    let absent = "`target/tools` does not hold `pinned` 1.2.3, which `tools/xtask/tools.toml` pins";
    let root = tree.run("pwd").out;
    let link = format!(
        "`{}/{pack}/more` is neither a file nor a folder",
        root.trim()
    );
    let linked = format!("`{}/{pack}` is no folder", root.trim());
    let moved = format!("mv {pack} copied\nln -s {{root}}/copied {pack}\n");
    tree.write("linked.sh", &moved);
    let plants = [
        (format!("cp {pack}/beside {pack}/more"), absent),
        (format!("cp -R {pack}/a {pack}/more"), absent),
        (format!("ln -s beside {pack}/more"), link.as_str()),
        (format!("cp {pack}/a-b {pack}/beside"), absent),
        (format!("cp {pack}/a-b {pack}/pinned"), absent),
        (format!("rm {pack}/beside"), absent),
        (format!("mv {pack}/beside {pack}/besides"), absent),
        (format!("chmod 755 {pack}/beside"), absent),
        (format!("chmod 4755 {pack}/pinned"), absent),
        ("sh linked.sh".to_owned(), linked.as_str()),
    ];

    for (plant, why) in plants {
        assert_eq!(tree.run(&plant).exit, Some(0), "{plant}");

        let checked = tree.xtask("verify");
        let judged = tree.xtask("doctor");
        let again = tree.xtask("doctor --install");

        let fix = "fix: Run `cargo xtask doctor --install`.";
        assert_eq!(
            (checked.exit, checked.err),
            (Some(2), format!("tool `pinned` failed: {why}. — {fix}\n")),
            "{plant}"
        );
        let finding = format!("[PIN-001] tools/xtask/tools.toml:1: {why}. — {fix}\n");
        assert_eq!((judged.exit, judged.out), (Some(1), finding), "{plant}");
        assert_eq!(again.exit, Some(0), "{plant}: {}", again.err);
        assert_eq!(installed(&tree), whole, "{plant}");
        assert_eq!(tree.xtask("doctor").exit, Some(0), "{plant}");
    }
}

/// An archive whose folder is not the one that the row pins is not installed.
///
/// Scenario: the row gives another digest than the folder's; then the folder's own, and another SHA-256 of the program; then both as they are, and another folder, which the archive does not hold; then an archive whose folder holds a link beside the program: in a tarball, to a file outside the tools' folder that only its owner may read; in a zip, to the program, since an `unzip` may itself refuse a link that leaves the folder; then a tarball whose folder is itself a link, to a folder outside the tools' folder that holds the pinned files, one of which only its owner may read, and whose row names the program with one `/` after the folder, and with two.
///
/// Expected behavior:
/// - each install exits 2, says which of them is not the pinned one, or what stands there, and leaves nothing installed; of another digest it says the one that it found beside the one that is pinned;
/// - the file that the link points at keeps its mode, and so does the one in the folder that the last link points at.
#[test]
fn an_archive_whose_folder_is_not_the_pinned_one_is_refused() {
    let tree = packed("pinned-whole-refused");
    let archive = "pinned-1.2.3.tar.gz";
    let found = digest(&tree);
    let right = line(&found);
    pin_whole(&tree, archive, &right);
    let row = tree.read("tools/xtask/tools.toml");
    let program = sum(&tree, "deep/er/top/pack/pinned");
    let none = "0".repeat(64);
    let other = format!(
        "tool `pinned` failed: The `tree` of its archive's folder `pack` is {found}, and `tools/xtask/tools.toml` pins {none}. — fix: Correct `tools/xtask/tools.toml`.\n"
    );
    let planted = [
        (row.replace(&right, &line(&none)), other.as_str()),
        (
            row.replace(&program, &none),
            "The `pack/pinned` of its archive is not the one that `program_sha256` pins",
        ),
        (
            row.replace("pack/pinned", "absent/pinned"),
            "taking `absent` out of its archive: ",
        ),
    ];
    let refused = |why: &str| {
        let said = tree.xtask("doctor --install");
        assert_eq!((said.exit, said.out), (Some(2), String::new()), "{why}");
        assert!(said.err.contains(why), "{why}: {}", said.err);
        assert_eq!(installed(&tree), Vec::<String>::new(), "{why}");
    };

    for (row, why) in planted {
        tree.write("tools/xtask/tools.toml", &row);
        refused(why);
    }
    tree.write("own", "own\n");
    tree.run("chmod 600 own");
    let own = format!("{}/own", tree.run("pwd").out.trim());
    for (archive, to) in [(archive, own.as_str()), ("pinned-1.2.3.zip", "pinned")] {
        tree.run(&format!("ln -sf {to} deep/er/top/pack/more"));
        archived(&tree, "pack");
        pin_whole(&tree, archive, &right);
        refused(" is neither a file nor a folder. — fix: Correct `tools/xtask/tools.toml`.");
    }
    let kept = tree.run("find own -perm 600").out;
    assert_eq!(kept, "own\n");

    tree.run("rm deep/er/top/pack/more");
    tree.run("mv deep/er/top/pack away");
    tree.run("chmod 600 away/beside");
    let away = format!("{}/away", tree.run("pwd").out.trim());
    tree.run(&format!("ln -s {away} deep/er/top/pack"));
    archived(&tree, "pack");
    pin_whole(&tree, archive, &right);
    let row = tree.read("tools/xtask/tools.toml");
    let expected = "pack` is no folder. — fix: Correct `tools/xtask/tools.toml`.\n";
    for program in ["pack/pinned", "pack//pinned"] {
        let named = row.replace("pack/pinned", program);
        tree.write("tools/xtask/tools.toml", &named);

        let said = tree.xtask("doctor --install");

        // Before `/files/` stands the install's own folder, which no two runs name alike.
        let why = said.err.split_once("/files/").map(|(_, why)| why);
        let kept = tree.run("find away -type f -perm 600").out;
        assert_eq!(
            (said.exit, said.out.as_str(), why, kept.as_str()),
            (Some(2), "", Some(expected), "away/beside\n"),
            "{program}: {}",
            said.err
        );
        assert_eq!(installed(&tree), Vec::<String>::new(), "{program}");
    }
}

/// A file whose SHA-256 the machine's program does not print is said to be one that cannot be read, and the rest of the folder is not judged without it.
///
/// Scenario: the folder is installed; then a stand-in for the program that prints a SHA-256, first on `PATH`, prints one line and ends well, however many files it is given.
///
/// Expected behavior:
/// - `doctor` exits 1, and says that the folder cannot be read.
#[test]
fn a_file_with_no_sum_leaves_its_folder_unread() {
    let tree = packed("pinned-whole-unsummed");
    let archive = "pinned-1.2.3.tar.gz";
    pin_whole(&tree, archive, &line(&digest(&tree)));
    assert_eq!(tree.xtask("doctor --install").exit, Some(0));
    let pack = format!("target/tools/{}/pack", sum(&tree, archive));
    for summing in ["shasum", "sha256sum"] {
        tree.write(summing, "#!/bin/sh\necho 0 -\n");
        tree.run(&format!("chmod +x {summing}"));
    }

    let judged = tree.xtask("doctor");

    assert_eq!(judged.exit, Some(1), "{}", judged.err);
    let why = format!(" cannot read `{}/{pack}`", tree.run("pwd").out.trim());
    assert!(judged.out.contains(&why), "{}", judged.out);
}

/// A row that gives a `tree` names its program in a folder.
///
/// Scenario: a row gives a digest, and its program stands at the top of its archive.
///
/// Expected behavior:
/// - `verify` and the install exit 2, and say what is wrong with the row;
/// - nothing is installed.
#[test]
fn a_tree_is_of_the_folder_that_the_program_stands_in() {
    let tree = pinned("pinned-whole-top");
    let row = tree.read("tools/xtask/tools.toml");
    let given = line(&"0".repeat(64));
    tree.write("tools/xtask/tools.toml", &format!("{row}{given}\n"));

    for line in ["verify", "doctor --install"] {
        let said = tree.xtask(line);

        assert_eq!(said.exit, Some(2), "{line}");
        let why =
            "`pinned` gives a `tree`, and its program `pinned` stands in no folder of its archive";
        assert!(said.err.contains(why), "{line}: {}", said.err);
    }
    assert_ne!(tree.run("ls target/tools").exit, Some(0));
}
