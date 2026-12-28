// SPDX-License-Identifier: Apache-2.0
//! The pinned tools: what `doctor` says of them, what it installs, and which tool a check runs.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use crate::tree::{Tree, unread};

mod unpacked;
mod whole;
mod whose;

/// A member whose check runs the tool `pinned`, which names what it finds.
const MEMBERS: &str = "[member.one]\nholds = \"\"\n[member.one.check.its]\nrun = \"pinned\"\nreport = \"files\"\nfix = \"mend it\"\n";

/// Returns a repository of git's, whose `tools.toml` pins the tool `pinned` 1.2.3, from an archive beside it. Another `pinned`, of version 1.2.4, is the first on `PATH`.
fn pinned(name: &str) -> Tree {
    let tree = Tree::new(name, MEMBERS);
    tree.run("git init --quiet");
    tree.write("tools/hooks/pre-push", "");
    tree.run("git config core.hooksPath tools/hooks");
    tree.write("pinned", &says("1.2.3"));
    tree.run("chmod +x pinned");
    tree.run("tar -czf pinned-1.2.3.tar.gz pinned");
    let program = sum(&tree, "pinned");
    tree.write("pinned", &says("1.2.4"));
    tree.write("1.2.3", "");
    tree.write("1.2.4", "");
    pin(
        &tree,
        "file://{root}/pinned-1.2.3.tar.gz",
        [&sum(&tree, "pinned-1.2.3.tar.gz"), &program],
    );
    tree
}

/// Returns the text of the program `pinned` of `version`, which names a file of the tree's root by its version.
fn says(version: &str) -> String {
    format!("#!/bin/sh\necho {{root}}/{version}\nexit 1\n")
}

/// Returns the SHA-256 of a file.
fn sum(tree: &Tree, file: &str) -> String {
    let sums = if cfg!(target_os = "macos") {
        "shasum -a 256"
    } else {
        "sha256sum"
    };
    let said = tree.run(&format!("{sums} {file}")).out;
    said.split_whitespace().next().unwrap().to_owned()
}

/// Pins the tool to the archive at `url`, by the SHA-256 of the archive and of the program in it.
fn pin(tree: &Tree, url: &str, [sha256, program]: [&str; 2]) {
    let machine = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let keys = format!(
        "machine = \"{machine}\"\nurl = \"{url}\"\nsha256 = \"{sha256}\"\nprogram_sha256 = \"{program}\""
    );
    let tool =
        format!("[[tool]]\nname = \"pinned\"\nversion = \"1.2.3\"\nprogram = \"pinned\"\n{keys}\n");
    tree.write("tools/xtask/tools.toml", &tool);
}

/// The checks run the pinned tool from the checkout's own folder, whatever else is on `PATH`, and say so where it is not there.
///
/// Scenario: a new checkout is checked and judged; then two installs run at once, and one after them; then the checkout is checked and judged again.
///
/// Expected behavior:
/// - before, `verify` exits 2 and names the one command, and `doctor` exits 1 with the tool;
/// - each install exits 0, and nothing is left beside what they installed;
/// - after, the check runs version 1.2.3, and `doctor` exits 0.
#[test]
fn the_checks_run_the_pinned_tool() {
    let tree = pinned("pinned-tool");
    let absent = "`target/tools` does not hold `pinned` 1.2.3, which `tools/xtask/tools.toml` pins. — fix: Run `cargo xtask doctor --install`.\n";

    let [checked, judged] = ["verify", "doctor"].map(|line| tree.xtask(line));
    let two = std::thread::scope(|threads| {
        let run = || threads.spawn(|| tree.xtask("doctor --install"));
        [run(), run()].map(|one| one.join().unwrap())
    });
    let again = tree.xtask("doctor --install");
    let [checked_after, judged_after] = ["verify", "doctor"].map(|line| tree.xtask(line));

    assert_eq!(
        (checked.exit, checked.err),
        (Some(2), format!("tool `pinned` failed: {absent}"))
    );
    assert_eq!(
        (judged.exit, judged.out),
        (
            Some(1),
            format!("[PIN-001] tools/xtask/tools.toml:1: {absent}")
        )
    );
    for one in &two {
        assert_eq!(one.exit, Some(0), "{}", one.err);
    }
    assert_eq!(again.exit, Some(0), "{}", again.err);
    assert_eq!(tree.run("ls target/tools").out.lines().count(), 2);
    assert_eq!(
        (
            checked_after.exit,
            checked_after.out.contains("] 1.2.3:1: ")
        ),
        (Some(1), true)
    );
    assert_eq!(
        (judged_after.exit, judged_after.out),
        (Some(0), String::new())
    );
}

/// A program that is no longer the pinned one is not run, and is put back.
///
/// Scenario: the installed program is replaced by one that is content with everything; the checkout is checked and judged; then it is installed again.
///
/// Expected behavior:
/// - the check does not run, and `doctor` names the tool;
/// - the install puts the pinned program back, and the check runs it.
#[test]
fn a_program_that_was_replaced_is_not_run() {
    let tree = pinned("pinned-replaced");
    assert_eq!(tree.xtask("doctor --install").exit, Some(0));
    let folder = tree.run("ls target/tools").out;
    let folder = folder.lines().find(|name| *name != "bin").unwrap();
    tree.write(
        &format!("target/tools/{folder}/pinned"),
        "#!/bin/sh\nexit 0\n",
    );

    let [checked, judged] = ["verify", "doctor"].map(|line| tree.xtask(line).exit);
    let again = tree.xtask("doctor --install");

    assert_eq!((checked, judged), (Some(2), Some(1)));
    assert_eq!(again.exit, Some(0), "{}", again.err);
    assert!(tree.xtask("verify").out.contains("] 1.2.3:1: "));
}

/// A machine that no tool is pinned for is told so.
///
/// Scenario: every row is of another kind of machine.
///
/// Expected behavior:
/// - `verify` and `doctor` exit 2, and say which machines the checks run on.
#[test]
fn another_machine_is_told_which_ones_the_checks_run_on() {
    let tree = pinned("pinned-elsewhere");
    let row = tree.read("tools/xtask/tools.toml");
    let machine = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    tree.write(
        "tools/xtask/tools.toml",
        &row.replace(&machine, "plan9-mips"),
    );
    for line in ["verify", "doctor"] {
        let said = tree.xtask(line);
        assert_eq!((said.exit, said.out.as_str()), (Some(2), ""));
        let why = format!("The checks run on `plan9-mips` alone, and this machine is `{machine}`.");
        assert!(said.err.contains(&why), "{}", said.err);
    }
}

/// An archive that is not whole, or not the pinned one, is not unpacked, and the next install is not in its way.
///
/// Scenario: an install whose archive has another SHA-256; one whose server ends in the middle; one whose address holds nothing; then the right one.
///
/// Expected behavior:
/// - each of the first exits 2, says what failed, and leaves nothing that reads as installed;
/// - the last exits 0.
#[test]
fn an_archive_that_is_not_the_pinned_one_is_not_unpacked() {
    let tree = pinned("pinned-refused");
    let right = tree.read("tools/xtask/tools.toml");
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let cut = format!(
        "http://{}/pinned-1.2.3.tar.gz",
        server.local_addr().unwrap()
    );
    std::thread::spawn(move || {
        let (mut caller, _) = server.accept().unwrap();
        let mut lines = BufReader::new(&caller).lines().map(Result::unwrap);
        lines.find(String::is_empty).unwrap();
        caller
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 9999\r\n\r\nhalf")
            .unwrap();
    });
    let sum = "0".repeat(64);
    let refusals = [
        (
            "file://{root}/pinned-1.2.3.tar.gz",
            "and `tools/xtask/tools.toml` pins 0000",
        ),
        (cut.as_str(), "`curl` ended with exit status: 18: "),
        (
            "file://{root}/none-1.2.3.tar.gz",
            "`curl` ended with exit status: 37: ",
        ),
    ];
    for (url, why) in refusals {
        pin(&tree, url, [&sum, &sum]);
        let said = tree.xtask("doctor --install");

        assert_eq!((said.exit, said.out), (Some(2), String::new()));
        assert!(said.err.contains(why), "{}", said.err);
        assert_eq!(tree.run("find target/tools -type f -o -type l").out, "");
    }
    tree.write("tools/xtask/tools.toml", &right);
    assert_eq!(tree.xtask("doctor --install").exit, Some(0));
}

/// A row whose address is of another version is refused.
///
/// Scenario: the version of the row changes, and its address does not.
///
/// Expected behavior:
/// - the run exits 2, and says which address it is.
#[test]
fn an_address_is_of_its_version() {
    let tree = pinned("pinned-version");
    let row = tree.read("tools/xtask/tools.toml");
    let newer = row.replace("version = \"1.2.3\"", "version = \"1.2.4\"");
    tree.write("tools/xtask/tools.toml", &newer);

    let refused = tree.xtask("doctor");

    assert_eq!(refused.exit, Some(2));
    assert!(
        refused
            .err
            .contains("1.2.3.tar.gz` is not of the version 1.2.4")
    );
}

/// A row's version is never empty, though every address holds the empty text.
///
/// Scenario: the version of the row is empty, and its address is of 1.2.3.
///
/// Expected behavior:
/// - `verify` and `doctor` exit 2, and name the address.
#[test]
fn an_empty_version_is_of_no_address() {
    let tree = pinned("pinned-empty");
    let row = tree.read("tools/xtask/tools.toml");
    let empty = row.replace("version = \"1.2.3\"", "version = \"\"");
    tree.write("tools/xtask/tools.toml", &empty);
    for line in ["verify", "doctor"] {
        let said = tree.xtask(line);

        assert_eq!(said.exit, Some(2), "{line}: {}", said.err);
        let why = "pinned-1.2.3.tar.gz` is not of the version.";
        assert!(said.err.contains(why), "{}", said.err);
    }
}

/// A row's version is refused where its address holds only another version, of which it is a part.
///
/// Scenario: the address stays at 1.2.3 and the row's version is each of four parts of it, beside a digit, or beside a dot and a digit; then the version stays at 1.2.3, and the address is of 11.2.3, of 1.2.31, of 4.1.2.3 and of 1.2.3.4; then the address holds 1.2.3 in 1.2.31, and whole after it; then whole, and in 1.2.31 after it.
///
/// Expected behavior:
/// - for each but the last two, `verify` and `doctor` exit 2, and name the address and the version;
/// - for the last two, the row passes, and `doctor` says only that the tool is not installed.
#[test]
fn a_part_of_a_version_is_not_the_version() {
    let tree = pinned("pinned-part");
    let row = tree.read("tools/xtask/tools.toml");
    let parts = ["1.2", "1.2.", "2.3", ".2.3"].map(|version| ("1.2.3", version));
    let others = ["11.2.3", "1.2.31", "4.1.2.3", "1.2.3.4"].map(|address| (address, "1.2.3"));
    for (address, version) in parts.into_iter().chain(others) {
        let of = row
            .replace("pinned-1.2.3.tar.gz", &format!("pinned-{address}.tar.gz"))
            .replace("version = \"1.2.3\"", &format!("version = \"{version}\""));
        tree.write("tools/xtask/tools.toml", &of);
        for line in ["verify", "doctor"] {
            let said = tree.xtask(line);
            assert_eq!(said.exit, Some(2), "{line}: {address}, {version}");
            let why = format!("pinned-{address}.tar.gz` is not of the version {version}");
            assert!(said.err.contains(&why), "{}", said.err);
        }
    }
    for address in ["1.2.31/pinned-1.2.3.tar.gz", "1.2.3/pinned-1.2.31.tar.gz"] {
        let whole = row.replace("pinned-1.2.3.tar.gz", address);
        tree.write("tools/xtask/tools.toml", &whole);

        let passed = tree.xtask("doctor");

        assert_eq!(passed.exit, Some(1), "{address}: {}", passed.err);
        assert!(
            passed.out.contains("does not hold `pinned` 1.2.3"),
            "{address}: {}",
            passed.out
        );
    }
}

/// The rows of one tool share one version.
///
/// Scenario: a second row of the tool, for another machine, pins another version.
///
/// Expected behavior:
/// - the run exits 2, and names the tool and both versions.
#[test]
fn a_tool_has_one_version() {
    let tree = pinned("pinned-split");
    let row = tree.read("tools/xtask/tools.toml");
    let other = row.replace("1.2.3", "1.2.4").replace(
        &format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
        "plan9-mips",
    );
    tree.write("tools/xtask/tools.toml", &format!("{row}\n{other}"));

    let refused = tree.xtask("doctor");

    assert_eq!(refused.exit, Some(2));
    assert!(
        refused
            .err
            .contains("`pinned` has rows of the versions 1.2.3 and 1.2.4"),
        "{}",
        refused.err
    );
}

/// An image is pinned by its version and by the digest of its index, and `doctor` names it and asks nothing of Docker.
///
/// Scenario: beside the tool, `tools.toml` pins an image by its tag alone; then by a digest of 63 hex digits, and of 64 with one that is not hex; then by a digest under a tag that is not its version; then as it should be. A stand-in for Docker writes down each command that it is given.
///
/// Expected behavior:
/// - for each but the last, `verify` and `doctor` exit 2 and say what is wrong with the row;
/// - for the last, the install exits 0, `doctor` names the image beside the tool, and Docker is given nothing.
#[test]
fn an_image_is_pinned_by_its_digest() {
    let tree = pinned("pinned-image");
    tree.write("docker", "#!/bin/sh\necho $* >> docker.log\n");
    tree.run("chmod +x docker");
    let tool = tree.read("tools/xtask/tools.toml");
    let digest = "ca0bd484cb98bf4b24eb1010e73fb3fcbd6714d240fbc1a10eea5b7dbecb641d";
    let image = |reference: &str| {
        let row = format!(
            "[[image]]\nname = \"postgres\"\nversion = \"16.15\"\nreference = \"public.ecr.aws/docker/library/postgres:{reference}\"\n"
        );
        tree.write("tools/xtask/tools.toml", &format!("{tool}\n{row}"));
    };
    let refusals = [
        (
            "16.15".to_owned(),
            "the image `postgres` is not named by the digest of its index: `public.ecr.aws/docker/library/postgres:16.15` holds no `@sha256:` and 64 hex digits",
        ),
        (
            format!("16.15@sha256:{}", digest.get(1..).unwrap_or_default()),
            "the image `postgres` is not named by the digest of its index: `public.ecr.aws/docker/library/postgres:16.15@sha256:a0bd",
        ),
        (
            format!("16.15@sha256:{}g", digest.get(1..).unwrap_or_default()),
            "the image `postgres` is not named by the digest of its index: `public.ecr.aws/docker/library/postgres:16.15@sha256:a0bd",
        ),
        (
            format!("16.14@sha256:{digest}"),
            "the tag of the image `postgres`, in `public.ecr.aws/docker/library/postgres:16.14@sha256:",
        ),
    ];
    for (reference, why) in refusals {
        image(&reference);
        for line in ["verify", "doctor"] {
            let said = tree.xtask(line);
            assert_eq!((said.exit, said.out.as_str()), (Some(2), ""), "{line}");
            let failed = format!("tool `xtask` failed: `tools/xtask/tools.toml`: {why}");
            assert!(said.err.starts_with(&failed), "{}", said.err);
        }
    }
    image(&format!("16.15@sha256:{digest}"));

    let installed = tree.xtask("doctor --install");
    let judged = tree.xtask("doctor");

    assert_eq!(installed.exit, Some(0), "{}", installed.err);
    assert_eq!(
        (judged.exit, judged.err),
        (
            Some(0),
            "doctor: 0 out of place. The pinned tools: pinned 1.2.3. The pinned images, which `verify` pulls: postgres 16.15\n".to_owned()
        )
    );
    assert_eq!(tree.run("test -e docker.log").exit, Some(1));
}

/// An image's row gives a version.
///
/// Scenario: beside the tool, `tools.toml` pins an image whose version is empty, by a reference whose tag is empty too, and by a digest of its index.
///
/// Expected behavior:
/// - `verify` and `doctor` exit 2, and name the reference whose tag is not a version.
#[test]
fn an_image_with_no_version_is_refused() {
    let tree = pinned("pinned-image-unversioned");
    let tool = tree.read("tools/xtask/tools.toml");
    let reference = format!("example.org/postgres:@sha256:{}", "a".repeat(64));
    let row =
        format!("[[image]]\nname = \"postgres\"\nversion = \"\"\nreference = \"{reference}\"\n");
    tree.write("tools/xtask/tools.toml", &format!("{tool}\n{row}"));
    for line in ["verify", "doctor"] {
        let said = tree.xtask(line);

        assert_eq!(said.exit, Some(2), "{line}: {}", said.err);
        let why = format!("the tag of the image `postgres`, in `{reference}`, is not its version");
        assert!(said.err.contains(&why), "{}", said.err);
    }
}

/// The install puts each member's packages in place, by the member's check `install`, so that a test that installs offline finds them.
///
/// Scenario: a member's check `install` writes a file, and the checkout is installed; then that check is one that fails, and the checkout is installed again.
///
/// Expected behavior:
/// - the first install exits 0, and the file is there;
/// - the second exits 2, and names the member's check and what to run.
#[test]
fn the_install_puts_each_members_packages_in_place() {
    let tree = pinned("packages");
    let members = |run: &str| {
        format!(
            "{MEMBERS}[member.one.check.install]\nrun = \"{run}\"\nreport = \"files\"\nfix = \"mend it\"\n"
        )
    };
    tree.write("members.toml", &members("touch installed"));
    let filled = tree.xtask("doctor --install");
    let there = tree.run("test -f installed").exit;
    tree.write("members.toml", &members("false"));

    let failed = tree.xtask("doctor --install");

    assert_eq!((filled.exit, there), (Some(0), Some(0)), "{}", filled.err);
    assert_eq!(failed.exit, Some(2));
    let named = "tool `one/install` failed: `false` ended with exit status: 1. — fix: Run `false` and read what it says, then run `cargo xtask doctor --install` again.";
    assert!(failed.err.starts_with(named), "{}", failed.err);
}

/// Where no member owes the check `install`, the install puts no packages in place, and asks for no pinned tool.
///
/// Scenario: a repository of git's that pins no tool, in a folder whose name holds `:`, so that no `PATH` can name its pinned tools, is installed, first with a `members.toml` that is empty, then with one that does not read; then one that pins a tool and has no member is installed.
///
/// Expected behavior:
/// - each install exits 0: the first two, since they ask for no tool and so for no `PATH` that names one; and the last puts the pinned tool in place.
#[test]
fn an_install_with_no_packages_to_put_asks_for_no_tool() {
    let tree = Tree::new("no:packages", "");
    tree.run("git init --quiet");
    tree.write("tools/hooks/pre-push", "");
    let pinned = pinned("no-packages-pinned");
    pinned.write("members.toml", "");

    let empty = tree.xtask("doctor --install");
    tree.write("members.toml", "[member");
    let unread = tree.xtask("doctor --install");
    let installed = pinned.xtask("doctor --install");

    assert_eq!(empty.exit, Some(0), "{}", empty.err);
    assert_eq!(unread.exit, Some(0), "{}", unread.err);
    assert_eq!(installed.exit, Some(0), "{}", installed.err);
    assert!(
        installed
            .err
            .contains("doctor: 0 out of place. The pinned tools: pinned 1.2.3"),
        "{}",
        installed.err
    );
}

/// A folder of git's hooks that cannot be read stops the install, since it may hold a hook that git would no longer run; a file in its place holds none, and stops nothing.
///
/// Scenario: a repository of git's is installed while nobody may open its folder of hooks, and again once a file stands in the folder's place.
///
/// Expected behavior:
/// - the first exits 2, prints nothing, and says in one line that the folder cannot be read; and git is pointed at no other;
/// - the second exits 0, and git is pointed at the repository's own.
#[test]
fn hooks_that_cannot_be_read_are_not_switched_off() {
    let tree = Tree::new("hooks-unread", "");
    tree.run("git init --quiet");
    tree.write("tools/hooks/pre-push", "");
    let hooks = ".git/hooks";
    tree.run(&format!("mkdir -p {hooks}"));
    let root = tree.run("pwd -P").out;

    let said = tree.closed(hooks, || tree.xtask("doctor --install"));
    let set = tree.run("git config --get core.hooksPath");
    tree.run(&format!("rm -rf {hooks}"));
    tree.write(hooks, "");
    let filed = tree.xtask("doctor --install");

    let folder = format!("{}/{hooks}", root.trim());
    assert_eq!(said.whole(), unread(&folder));
    assert_eq!((set.exit, set.out.as_str()), (Some(1), ""));
    assert_eq!(filed.exit, Some(0), "{}", filed.err);
    let set = tree.run("git config --get core.hooksPath").out;
    assert_eq!(set, "tools/hooks\n");
}
