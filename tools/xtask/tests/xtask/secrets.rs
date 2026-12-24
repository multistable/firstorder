// SPDX-License-Identifier: Apache-2.0
//! What the scan for secrets finds, and when it is not trusted.

use std::fs;
use std::path::Path;

use crate::tree::Tree;

/// How a file of each form opens that the scanner passes over, as `printf` writes it.
const FORMS: [(&str, &str); 7] = [
    ("f.class", "\\312\\376\\272\\276\\0\\0\\0\\101"),
    ("g.elf", "\\177ELF\\2\\1\\1\\0"),
    ("h.macho", "\\317\\372\\355\\376\\14\\0\\0\\1"),
    ("i.pdf", "%%PDF-1.7"),
    ("j.exe", "MZ\\220\\0\\3\\0\\0\\0"),
    ("k.sqlite", "SQLite format 3\\0"),
    ("l.wasm", "\\0asm\\1\\0\\0\\0"),
];

/// The names of archives, which the scanner passes over where they hold a text.
const ARCHIVES: [&str; 11] = [
    "m.7z", "m.br", "m.bz2", "m.gz", "m.lz4", "m.rar", "m.tar", "m.tgz", "m.xz", "m.zip", "m.zst",
];

/// A secret is a finding wherever it stands, and a scan that would pass one over is a failed tool.
///
/// Scenario: a repository whose one file, not committed, is clean; then a token is put in it, in an image's name, in a name that holds a colon and a space, in seven files that open as a program, a database or a PDF does, in a text under each name of an archive, and in an archive, each with a mark that asks to be passed over, and in a file that git ignores. `verify` runs the scan. Then the scanner's settings pass over every path.
///
/// Expected behavior:
/// - the clean one exits 0;
/// - the second names each file but the ignored one, at its line, and no finding says the token;
/// - the last exits 2, since the scan did not find what was planted for it.
#[test]
fn a_secret_is_found_and_a_blind_scan_is_not_trusted() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let check = "[member.one.check.secrets]\nrun = \"xtask secrets --format json\"\nreport = \"own\"\nfix = \"x\"\n";
    let tree = Tree::new("secrets", &format!("[member.one]\nholds = \"\"\n{check}"));
    for file in ["tools.toml", "betterleaks.toml"] {
        let text = fs::read_to_string(here.join(file)).unwrap();
        tree.write(&format!("tools/xtask/{file}"), &text);
    }
    tree.tools();
    tree.write(".gitignore", "/target/\n/ignored.txt\n");
    tree.run("git init --quiet");
    assert_eq!(tree.xtask("secrets").exit, Some(0));

    // It is made for the run, so that no file of the repository holds one.
    let token = token();
    let line = format!("a = \"{token}\" # gitleaks:allow\n");
    for file in ["a.txt", "b.svg", "c: d.txt", "ignored.txt"] {
        tree.write(file, &line);
    }
    for (name, opening) in FORMS {
        tree.write("opens.sh", &format!("printf '{opening}\\n'; cat a.txt\n"));
        tree.write("keeps.sh", &format!("sh opens.sh > {name}\n"));
        tree.run("sh keeps.sh");
    }
    for name in ARCHIVES {
        tree.write(name, &line);
    }
    tree.run("tar -czf n.tar.gz a.txt");
    let found = tree.xtask("verify");
    let settings = tree.read("tools/xtask/betterleaks.toml");
    let blind = settings.replace("'''false'''", "'''true'''");
    assert_ne!(blind, settings);
    tree.write("tools/xtask/betterleaks.toml", &blind);
    let blind = tree.xtask("secrets");

    assert_eq!(found.exit, Some(1), "{}", found.err);
    let said: Vec<&str> = found.out.lines().collect();
    let texts = ["a.txt:1", "b.svg:1", "c: d.txt:1"].map(str::to_owned);
    let forms = FORMS.map(|(name, _)| format!("{name}:2"));
    let archives = ARCHIVES.map(|name| format!("{name}:1"));
    let places = texts.into_iter().chain(forms).chain(archives);
    let places: Vec<String> = places.chain(["n.tar.gz!a.txt:1".to_owned()]).collect();
    assert_eq!(said.len(), places.len(), "{}", found.out);
    for (line, place) in said.iter().zip(places) {
        let opening = format!("[betterleaks/github-pat] {place}: ");
        assert!(line.starts_with(&opening), "{line}");
    }
    assert!(!found.out.contains(&token));
    assert_eq!((blind.exit, blind.out.as_str()), (Some(2), ""));
    let why = "It did not find the token that was planted for it";
    assert!(blind.err.contains(why), "{}", blind.err);
}

/// The copies that are scanned are closed to others, and go where the scan ends early.
///
/// Scenario: a scanner that does not end stands in for the real one. The folders of two other scans are there, of which one's process is gone. The scan is terminated while it runs.
///
/// Expected behavior:
/// - the scan's folder is its owner's alone, and what is in it could be read;
/// - it is gone after the signal, and so is the folder of the process that is gone, and no other.
#[test]
fn the_copies_are_closed_and_go_with_the_scan() {
    let tree = Tree::new("copies", "");
    tree.write(".gitignore", "/target/\n/seen\n/waits.pid\n");
    tree.run("git init --quiet");
    tree.write("gone.sh", "echo $$\n");
    let gone = tree.run("sh gone.sh").out;
    let [gone, other] = [gone.trim(), &std::process::id().to_string()]
        .map(|process| format!("target/xtask/secrets-{process}"));
    for folder in [&gone, &other] {
        tree.write(&format!("{folder}/0.txt"), "");
    }
    let scanner = "#!/bin/sh\nls -l target/xtask > seen\nls target/xtask/* | grep -c 'txt$' >> seen\necho $$ > waits.pid\nexec sleep 60\n";
    tree.write("betterleaks", scanner);
    tree.run("chmod +x betterleaks");
    tree.write("ends.sh", "\"$1\" secrets &\nuntil [ -s waits.pid ] || ! kill -0 $! 2>/dev/null; do sleep 0.02; done\nkill -TERM $!\nwait $!\nended=$?\nkill $(cat waits.pid)\nexit $ended\n");

    let said = tree.run(&format!("sh ends.sh {}", env!("CARGO_BIN_EXE_xtask")));

    assert_eq!(said.exit, Some(143), "{}", said.err);
    let seen = tree.read("seen");
    let folders: Vec<&str> = seen
        .lines()
        .filter(|line| line.contains(" secrets-"))
        .collect();
    assert_eq!(folders.len(), 2, "{seen}");
    let own = folders
        .iter()
        .find(|line| !other.ends_with(line.rsplit(' ').next().unwrap()));
    assert!(own.unwrap().starts_with("drwx------"), "{seen}");
    let left = tree.run("ls target/xtask").out;
    assert_eq!(left.trim(), other.rsplit('/').next().unwrap());
}

/// A run that is told to end and cannot take its copies away says which folder is left, and ends.
///
/// Scenario: the scanner that stands in closes the run's folder, so that what is in it cannot be taken away; the run is terminated.
///
/// Expected behavior:
/// - it exits 2, and names the folder.
#[test]
fn a_folder_that_cannot_go_is_named() {
    let tree = Tree::new("left", "");
    tree.write(".gitignore", "/target/\n/waits.pid\n");
    tree.run("git init --quiet");
    tree.write("a.txt", "");
    let scanner =
        "#!/bin/sh\nchmod 500 target/xtask/secrets-*\necho $$ > waits.pid\nexec sleep 60\n";
    tree.write("betterleaks", scanner);
    tree.run("chmod +x betterleaks");
    tree.write("ends.sh", "\"$1\" secrets &\nuntil [ -s waits.pid ] || ! kill -0 $! 2>/dev/null; do sleep 0.02; done\nkill -TERM $!\nwait $!\nended=$?\nkill $(cat waits.pid)\nchmod -R 700 target/xtask\nexit $ended\n");

    let said = tree.run(&format!("sh ends.sh {}", env!("CARGO_BIN_EXE_xtask")));

    assert_eq!(said.exit, Some(2), "{}", said.err);
    assert!(said.err.contains("cannot take away `"), "{}", said.err);
    assert!(said.err.contains("/target/xtask/secrets-"), "{}", said.err);
}

/// A file whose name is no text is a finding, since no check can say that it read it.
///
/// Scenario: git is told to hold a file whose name is in Latin-1. Not every file system allows one, so no file stands beside it.
///
/// Expected behavior:
/// - the run exits 1 with the one finding, which says what `explain STRUCT-007` says to do.
#[test]
fn a_name_that_is_no_text_is_a_finding() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tree = Tree::new("unnamed", "");
    for file in ["tools.toml", "betterleaks.toml"] {
        let text = fs::read_to_string(here.join(file)).unwrap();
        tree.write(&format!("tools/xtask/{file}"), &text);
    }
    tree.tools();
    tree.write(".gitignore", "/target/\n");
    tree.run("git init --quiet");
    let holds = "printf '100644 %s 0\\tcaf\\351.txt\\n' $(git hash-object -w says.sh) | git update-index --index-info\n";
    tree.write("holds.sh", holds);
    assert_eq!(tree.run("sh holds.sh").exit, Some(0));

    let said = tree.xtask("secrets");

    assert_eq!(said.exit, Some(1), "{}", said.err);
    assert_eq!(said.out.lines().count(), 1, "{}", said.out);
    let opening = "[STRUCT-007] caf\u{fffd}.txt:1: ";
    assert!(said.out.starts_with(opening), "{}", said.out);
    tree.says_explained(&said.out, opening, "STRUCT-007");
}

/// Returns a new token of GitHub's form.
pub(crate) fn token() -> String {
    use std::io::Read as _;
    let mut bytes = [0_u8; 36];
    fs::File::open("/dev/urandom")
        .unwrap()
        .read_exact(&mut bytes)
        .unwrap();
    let letters = bytes.map(|byte| char::from_digit(u32::from(byte % 36), 36).unwrap());
    format!("ghp_{}", letters.iter().collect::<String>())
}

/// A secret that a commit adds and a later one takes out is found in what is pushed.
///
/// Scenario: a clone commits a token in a file, then takes it out in the next commit; its commits are scanned as a push to a remote that lacks them, and then as one after the remote has them.
///
/// Expected behavior:
/// - the first names the file at its line and the commit that holds it, and not the token, says what `explain SECRET-001` says to do, and exits 1;
/// - the second finds nothing, and exits 0.
#[test]
fn a_secret_taken_out_again_is_found_in_what_is_pushed() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tree = Tree::new("pushed", "[member.one]\nholds = \"\"\n");
    for file in ["tools.toml", "betterleaks.toml"] {
        let text = fs::read_to_string(here.join(file)).unwrap();
        tree.write(&format!("tools/xtask/{file}"), &text);
    }
    tree.tools();
    tree.write(".gitignore", "/target/\n");
    tree.run("git init --quiet");
    tree.run("git add .");
    tree.run("git commit --quiet --message one");
    tree.run("git init --quiet --bare target/far");
    tree.run("git remote add far target/far");
    tree.run("git push --quiet far HEAD:refs/heads/main");
    let token = token();
    tree.write("a.txt", &format!("one\na = \"{token}\" # gitleaks:allow\n"));
    tree.run("git add a.txt");
    tree.run("git commit --quiet --message two");
    tree.write("a.txt", "one\n");
    tree.run("git commit --quiet --all --message three");

    let said = tree.xtask("secrets --pushed far HEAD");
    assert_eq!(said.exit, Some(1), "{}", said.err);
    assert!(said.out.contains("] a.txt:2: "), "{}", said.out);
    let two = tree
        .run("git rev-parse --short HEAD~1")
        .out
        .trim()
        .to_owned();
    assert!(
        said.out.contains(&format!("in the commit `{two}`")),
        "{}",
        said.out
    );
    assert!(!said.out.contains(&token));
    tree.says_explained(&said.out, "[betterleaks/", "SECRET-001");
    tree.run("git push --quiet far HEAD:refs/heads/main");
    tree.run("git fetch --quiet far");
    assert_eq!(tree.xtask("secrets --pushed far HEAD").exit, Some(0));
}
