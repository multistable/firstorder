// SPDX-License-Identifier: Apache-2.0
//! What the scan for secrets finds, and when it is not trusted.

use std::fs;
use std::path::Path;

use crate::tree::{Tree, unread};

mod listed;

/// How a file of each form opens that is no text, as `printf` writes it.
const FORMS: [(&str, &str); 7] = [
    ("f.class", "\\312\\376\\272\\276\\0\\0\\0\\101"),
    ("g.elf", "\\177ELF\\2\\1\\1\\0"),
    ("h.macho", "\\317\\372\\355\\376\\14\\0\\0\\1"),
    ("i.pdf", "%%PDF-1.7"),
    ("j.exe", "MZ\\220\\0\\3\\0\\0\\0"),
    ("k.sqlite", "SQLite format 3\\0"),
    ("l.wasm", "\\0asm\\1\\0\\0\\0"),
];

/// The names of archives, most of which the scanner passes over where they hold a text.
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
/// - the last exits 2, since the scan did not find what was planted for it, and says how the scanner ended, as one that found nothing does, and what its exit says.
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
    let ended = "It ended with exit status: 0; 1 says that it found a secret or broke off, and 0 that it did neither. ";
    assert!(blind.err.contains(ended), "{}", blind.err);
}

/// A scan that reads no file of one form is a failed tool, though it finds what was planted in every other.
///
/// Scenario: a repository whose files are clean, and the scanner's settings pass over one path: the copy that is planted last, by its place after the files.
///
/// Expected behavior:
/// - the scan exits 2, with no finding, and says in one line which form it did not find the token in, how the scanner ended and what its exit says, and what to do.
#[test]
fn a_scan_that_reads_no_file_of_one_form_is_not_trusted() {
    let tree = Tree::new("one-form", "");
    for file in ["tools/xtask/tools.toml", "tools/xtask/betterleaks.toml"] {
        tree.takes(file, file);
    }
    tree.tools();
    tree.write(".gitignore", "/target/\n");
    tree.run("git init --quiet");
    let files = tree.run("git ls-files --others --exclude-standard").out;
    // The forms are ten.
    let last = files.lines().count() + 9;
    let settings = tree.read("tools/xtask/betterleaks.toml");
    let passes = format!("'''matchesAny(attributes[\"path\"], [`/{last}\\.txt$`])'''");
    let partly = settings.replace("'''false'''", &passes);
    assert_ne!(partly, settings);
    tree.write("tools/xtask/betterleaks.toml", &partly);

    let said = tree.xtask("secrets");

    let failed = "tool `betterleaks` failed: It did not find the token that was planted for it in a file such as `a.zip`, so it cannot be trusted. It ended with exit status: 1; 1 says that it found a secret or broke off, and 0 that it did neither. — fix: See what `tools/xtask/betterleaks.toml` and the version of `betterleaks` pass over.\n";
    assert_eq!((said.exit, said.out.as_str()), (Some(2), ""));
    assert_eq!(said.err, failed);
}

/// No token that is planted is one that the scanner passes over by chance.
///
/// Scenario: a scanner stands in for the real one, and names each file that holds a planted token, but one whose token holds an `l`, in either case: without that letter no token holds the alphabet in order, for which the scanner's own filter would pass it over. So it holds a token to the letters that it is drawn from, and not to the filter: another part of it that a token could meet is seen by whoever reads it again where the scanner's pin moves.
///
/// Expected behavior:
/// - the scan finds every token that it planted, and exits 0.
#[test]
fn a_planted_token_is_never_one_that_the_scanner_passes_over() {
    let tree = Tree::new("by-chance", "");
    // The stand-in says how a token opens, so it is not scanned itself.
    tree.write(".gitignore", "/target/\n/betterleaks\n");
    tree.run("git init --quiet");
    let scanner = "#!/bin/sh
export LC_ALL=C
printf '{\"findings\": ['
comma=
for file in target/xtask/secrets-*/*.txt; do
  if grep -aq 'ghp_' \"$file\" && ! grep -aiq 'ghp_[0-9a-z]*l' \"$file\"; then
    printf '%s{\"location\": {\"path\": \"%s\"}}' \"$comma\" \"$file\"
    comma=,
  fi
done
echo ']}'
";
    tree.write("betterleaks", scanner);
    tree.run("chmod +x betterleaks");

    let said = tree.xtask("secrets");

    assert_eq!(said.exit, Some(0), "{}", said.err);
}

/// A token that spells `false` or `null` is found: the scanner's own filter passes over a secret that is such a word, and none that holds one.
///
/// Scenario: a repository holds two files, each with one token whose letters are written out here: the first token holds `false`, and the second ends in `null`.
///
/// Expected behavior:
/// - the scan names each of the two files at its line, and nothing else, and exits 1.
#[test]
fn a_token_that_holds_false_or_ends_in_null_is_found() {
    let tree = Tree::new("spelled", "");
    for file in ["tools/xtask/tools.toml", "tools/xtask/betterleaks.toml"] {
        tree.takes(file, file);
    }
    tree.tools();
    tree.write(".gitignore", "/target/\n");
    tree.run("git init --quiet");
    // What a token opens with stands apart from its letters, so that this file holds none.
    let write = |file, letters| tree.write(file, &format!("a = \"ghp_{letters}\"\n"));
    write("a.txt", "3tKq7Vb9Xwfalse4mZ2cN8yHj5Rd1Gs6Pu0E");
    write("b.txt", "8Wd2Rk5YfTz9Qh4Xc7Mb1Vn6Gj3Ps0Aenull");

    let said = tree.xtask("secrets");

    let both = ["a.txt:1", "b.txt:1"].map(|place| format!("[betterleaks/github-pat] {place}"));
    assert_eq!(said.placed(), both, "{}", said.err);
    assert_eq!(said.exit, Some(1));
}

/// A file that cannot be read is told apart from a copy that cannot be written: only the second blames the folder that holds the copies.
///
/// Scenario: a repository holds `a.txt`, in a commit that a remote lacks. The files are scanned where nobody may read `a.txt`; where the run may write no byte into any file, by the system's limit on a file's size; and where a file stands in the place of `target/xtask`. Then the commit is scanned as a push where nobody may read what git keeps of `a.txt`.
///
/// Expected behavior:
/// - each run exits 2, with no finding;
/// - the first says in one line that `a.txt` cannot be read, with the machine's words, and to see that it can be;
/// - the next two each say in one line that `target/xtask` cannot hold the copy, with the machine's words, and to make it a folder that can be written to;
/// - the last says that git failed, and to see that the commits are there, and blames neither.
#[test]
fn a_file_that_cannot_be_read_is_told_apart_from_a_copy_that_cannot_be_written() {
    let tree = Tree::new("uncopied", "");
    tree.write(".gitignore", "/target/\n");
    tree.write("a.txt", "a\n");
    // The signal of the limit is passed over, so that the write itself fails.
    tree.write(
        "full.sh",
        "trap '' XFSZ\nulimit -f 0\nexec \"$1\" secrets\n",
    );
    tree.run("git init --quiet");
    tree.run("git add .");
    tree.run("git commit --quiet --message one");
    let blob = tree.run("git rev-parse HEAD:a.txt").out;
    let (folder, name) = blob.trim().split_at(2);
    let kept = format!(".git/objects/{folder}/{name}");

    tree.run("chmod 000 a.txt");
    let unread = tree.xtask("secrets");
    tree.run("chmod 644 a.txt");
    let unwritten = tree.run(&format!("sh full.sh {}", env!("CARGO_BIN_EXE_xtask")));
    tree.run("rm -r target");
    tree.write("target/xtask", "");
    let unmade = tree.xtask("secrets");
    tree.run("rm -r target");
    tree.run(&format!("chmod 000 {kept}"));
    let unpushed = tree.xtask("secrets --pushed far HEAD");

    let failed = |why: &str| (Some(2), "", format!("tool `xtask` failed: {why}\n"));
    let unheld = |why: &str| {
        failed(&format!(
            "`target/xtask` cannot hold a copy of the files that are scanned: {why}. — fix: Make `target/xtask` a folder that can be written to."
        ))
    };
    assert_eq!(
        (unread.exit, unread.out.as_str(), unread.err),
        failed(
            "`a.txt` cannot be read: Permission denied (os error 13). — fix: See that it can be read."
        )
    );
    assert_eq!(
        (unwritten.exit, unwritten.out.as_str(), unwritten.err),
        unheld("File too large (os error 27)")
    );
    assert_eq!(
        (unmade.exit, unmade.out.as_str(), unmade.err),
        unheld("File exists (os error 17)")
    );
    assert_eq!((unpushed.exit, unpushed.out.as_str()), (Some(2), ""));
    let err = unpushed.err;
    assert!(err.starts_with("tool `git` failed: "), "{err}");
    let fix = " — fix: See that the commits are there.\n";
    assert!(err.ends_with(fix), "{err}");
    assert_eq!(err.matches(" — fix: ").count(), 1, "{err}");
}

/// A file in a folder that cannot be opened is a failure of the scan, which never answers for files that it did not read.
///
/// Scenario: git holds a file in a folder, and the files are scanned while nobody may open the folder.
///
/// Expected behavior:
/// - the scan exits 2, with no finding, and says in one line that the file cannot be read.
#[test]
fn a_file_in_a_closed_folder_is_never_passed_over() {
    let tree = Tree::new("closed-folder", "");
    tree.write(".gitignore", "/target/\n");
    tree.write("held/a.txt", "a\n");
    tree.run("git init --quiet");
    tree.run("git add .");

    let said = tree.closed("held", || tree.xtask("secrets"));

    assert_eq!(said.whole(), unread("held/a.txt"));
}

/// One file too large to be copied is a failure of the folder that would hold the copy, though every other copy can be written.
///
/// Scenario: a repository holds small files and one of 100,000 bytes, and the files are scanned where no file may grow past 64 blocks, by the system's limit on a file's size: a shell's block is 512 bytes or 1,024.
///
/// Expected behavior:
/// - the scan exits 2, with no finding, and says in one line that `target/xtask` cannot hold the copy, with the machine's words, and to make it a folder that can be written to;
/// - it leaves no copy behind.
#[test]
fn one_file_too_large_to_be_copied_is_the_folders_failure() {
    let tree = Tree::new("too-large", "");
    tree.write(".gitignore", "/target/\n");
    tree.write("large.txt", &"a\n".repeat(50_000));
    // The signal of the limit is passed over, so that the write itself fails.
    tree.write(
        "full.sh",
        "trap '' XFSZ\nulimit -f 64\nexec \"$1\" secrets\n",
    );
    tree.run("git init --quiet");

    let said = tree.run(&format!("sh full.sh {}", env!("CARGO_BIN_EXE_xtask")));

    let failed = "tool `xtask` failed: `target/xtask` cannot hold a copy of the files that are scanned: File too large (os error 27). — fix: Make `target/xtask` a folder that can be written to.\n";
    assert_eq!(said.whole(), (Some(2), String::new(), failed.to_owned()));
    assert_eq!(tree.run("ls target/xtask").out, "");
}

/// Where the scanner prints no report, the failure says how it ended, and nothing of what it wrote to standard error, which might quote a file.
///
/// Scenario: a scanner stands in for the real one: it writes a line of a file to standard error, prints nothing on standard output, and exits 3.
///
/// Expected behavior:
/// - the scan exits 2, with no finding, and says in one line how the scanner ended and the command that runs it by hand with the repository's own settings and the two flags that keep what it finds on the machine, and not the line of the file.
#[test]
fn what_a_scanner_with_no_report_wrote_is_not_said() {
    let tree = Tree::new("unreported", "");
    tree.write(".gitignore", "/target/\n/betterleaks\n");
    tree.write(
        "betterleaks",
        "#!/bin/sh\necho 'a line of a file' >&2\nexit 3\n",
    );
    tree.run("chmod +x betterleaks");
    tree.run("git init --quiet");

    let said = tree.xtask("secrets");

    let failed = "tool `betterleaks` failed: It ended with exit status: 3, and printed no report that can be read. — fix: Run `target/tools/bin/betterleaks filesystem --config tools/xtask/betterleaks.toml --redact --validate=false --analyze=false` by hand, and correct what stops it.\n";
    assert_eq!((said.exit, said.out.as_str()), (Some(2), ""));
    assert_eq!(said.err, failed);
}

/// Where the scanner's report is cut short, the failure says how it ended, and nothing of the report, which might quote a file.
///
/// Scenario: a scanner stands in for the real one: it prints a report that breaks off inside a line of a file, and exits 1.
///
/// Expected behavior:
/// - the scan exits 2, with no finding, and says in one line how the scanner ended and the command that runs it by hand, with the same settings and flags, and nothing of the report.
#[test]
fn a_report_that_is_cut_short_is_not_said() {
    let tree = Tree::new("cut-short", "");
    tree.write(".gitignore", "/target/\n/betterleaks\n");
    let scanner = "#!/bin/sh\nprintf '{\"findings\": [{\"match\": \"a line of a file'\nexit 1\n";
    tree.write("betterleaks", scanner);
    tree.run("chmod +x betterleaks");
    tree.run("git init --quiet");

    let said = tree.xtask("secrets");

    let failed = "tool `betterleaks` failed: It ended with exit status: 1, and printed no report that can be read. — fix: Run `target/tools/bin/betterleaks filesystem --config tools/xtask/betterleaks.toml --redact --validate=false --analyze=false` by hand, and correct what stops it.\n";
    assert_eq!((said.exit, said.out.as_str()), (Some(2), ""));
    assert_eq!(said.err, failed);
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

/// Returns a new token of GitHub's form, with no `l`, so that it cannot hold the alphabet, for which the scanner's own filter would pass it over.
pub(crate) fn token() -> String {
    use std::io::Read as _;
    let mut bytes = [0_u8; 36];
    fs::File::open("/dev/urandom")
        .unwrap()
        .read_exact(&mut bytes)
        .unwrap();
    let letters = bytes.map(|byte| char::from_digit(u32::from(byte % 36), 36).unwrap());
    let letters = letters.iter().collect::<String>().replace('l', "0");
    format!("ghp_{letters}")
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
