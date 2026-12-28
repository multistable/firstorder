// SPDX-License-Identifier: Apache-2.0
//! A small repository of a test's own, in which the built tool runs. Its checks run `says.sh`, which prints a file and ends as it is told, so that no test needs the tools themselves.

use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The root of this repository.
pub(crate) const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Prints the file `$1` on the stream `$3`, and exits with `$2`.
const SAYS: &str = "cat \"$1\" >&\"$3\"\nexit \"$2\"\n";

/// A repository, by its root.
pub(crate) struct Tree(PathBuf);

/// What the tool said, and how it ended.
pub(crate) struct Said {
    /// Its exit, or none where a signal ended it.
    pub(crate) exit: Option<i32>,
    /// Its standard output.
    pub(crate) out: String,
    /// Its standard error.
    pub(crate) err: String,
}

impl Said {
    /// Returns the rule and the place of each finding, as `[<rule>] <path>:<line>`, in order.
    pub(crate) fn placed(&self) -> Vec<&str> {
        let place = |line| str::split_once(line, ": ").map_or(line, |(place, _)| place);
        let mut placed: Vec<&str> = self.out.lines().map(place).collect();
        placed.sort_unstable();
        placed
    }

    /// Returns how it ended, and all that it said on each stream, as [`unread`] says them.
    pub(crate) fn whole(self) -> (Option<i32>, String, String) {
        (self.exit, self.out, self.err)
    }
}

/// Returns how the tool ends, and all that it says, where nobody may open `path`: it exits 2 with no finding, and says in one line that `path` cannot be read, with the machine's words, and to see that it can be.
pub(crate) fn unread(path: &str) -> (Option<i32>, String, String) {
    let line = format!(
        "tool `xtask` failed: `{path}` cannot be read: Permission denied (os error 13). — fix: See that it can be read.\n"
    );
    (Some(2), String::new(), line)
}

/// Returns the rule and the place of each finding of [`Tree::found`], as `<rule> <path>:<line>`.
pub(crate) fn placed(found: &[String]) -> Vec<&str> {
    found
        .iter()
        .map(|line| {
            line.split_once(": ")
                .map_or(line.as_str(), |(place, _)| place)
        })
        .collect()
}

impl Tree {
    /// Returns a new repository for the test `name`, with `members` in its `members.toml`.
    pub(crate) fn new(name: &str, members: &str) -> Self {
        let tree = Self(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name));
        if tree.0.exists() {
            fs::remove_dir_all(&tree.0).unwrap();
        }
        fs::create_dir_all(&tree.0).unwrap();
        tree.write("members.toml", members);
        tree.write("tools/xtask/tools.toml", "");
        tree.write("says.sh", SAYS);
        tree
    }

    /// Returns a repository of the test `name`, a checkout of git, with this repository's own `members.toml`.
    pub(crate) fn opened(name: &str) -> Self {
        let tree = Self::new(name, "");
        tree.takes("members.toml", "members.toml");
        tree.run("git init --quiet");
        tree
    }

    /// Returns a repository that holds each file of this one, as it stands, and a link to this one's pinned tools. Of what an earlier run left there, only `target/` stays, which is what was built: what git ignores beside it, as an environment that an install made, is taken away, so that the copy installs afresh.
    pub(crate) fn copy(name: &str) -> Self {
        let tree = Self(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name));
        fs::create_dir_all(&tree.0).unwrap();
        tree.run("git init --quiet");
        // Git takes away no file that it holds, and an earlier run may have committed one that this repository has no more.
        tree.run("git read-tree --empty");
        tree.run("git clean --quiet --force -d -x --exclude=/target/");
        let here = Path::new(ROOT);
        let listed = Command::new("git")
            .args(["ls-files", "--cached", "--others", "--exclude-standard"])
            .current_dir(here)
            .output()
            .unwrap();
        let listed = String::from_utf8(listed.stdout).unwrap();
        // Git still lists a file that is deleted and not committed.
        for file in listed.lines().filter(|file| here.join(file).is_file()) {
            let to = tree.0.join(file);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(here.join(file), to).unwrap();
        }
        tree.tools();
        tree
    }

    /// Returns a repository of the test `name` with one check, the check `check` of the member `member` as this repository's `members.toml` runs it, with the pinned tools and the files `settings` that it reads.
    pub(crate) fn checked(name: &str, [member, check]: [&str; 2], settings: &[&str]) -> Self {
        let members = fs::read_to_string(format!("{ROOT}/members.toml")).unwrap();
        let members: toml::Table = toml::from_str(&members).unwrap();
        let own = &members["member"][member]["check"][check];
        let [run, report] = ["run", "report"].map(|key| own[key].as_str().unwrap());
        let members = format!(
            "[member.one]\nholds = \"\"\n[member.one.check.{check}]\nrun = \"{run}\"\nreport = \"{report}\"\nfix = \"x\"\n"
        );
        let tree = Self::new(name, &members);
        for file in ["tools/xtask/tools.toml"].iter().chain(settings) {
            tree.takes(file, file);
        }
        tree.tools();
        tree
    }

    /// Returns a repository of the test `name` with one check, the member `member`'s of our rules, which reads the rule of the file `rule` alone, and with each folder that the check names.
    pub(crate) fn ruled(name: &str, member: &str, rule: &str) -> Self {
        let rule = format!("tools/xtask/rules/{rule}.yml");
        let tree = Self::checked(name, [member, "rules"], &["sgconfig.yml", &rule]);
        tree.run(
            "mkdir -p .github charts crates tools/xtask/src tools/xtask/tests tools/xtask/patterns",
        );
        tree
    }

    /// Links this repository's pinned tools there.
    pub(crate) fn tools(&self) {
        let tools = self.0.join("target/tools");
        if !tools.is_symlink() {
            let here = Path::new(ROOT).join("target/tools");
            fs::create_dir_all(self.0.join("target")).unwrap();
            std::os::unix::fs::symlink(here, tools).unwrap();
        }
    }

    /// Returns each file below `folder` that git holds, by its path from the root, in order.
    pub(crate) fn listed(&self, folder: &str) -> Vec<String> {
        let listed = self.run(&format!("git ls-files {folder}")).out;
        listed.lines().map(str::to_owned).collect()
    }

    /// Returns each file at or below `path` that git does not hold, one that it is told to ignore among them, by its path from the root, in order.
    pub(crate) fn untracked(&self, path: &str) -> Vec<String> {
        let listed = self.run(&format!("git ls-files --others {path}"));
        assert_eq!(listed.exit, Some(0), "{}", listed.err);
        listed.out.lines().map(str::to_owned).collect()
    }

    /// Writes a file, with the folders that it needs. In its text, `{root}` stands for the repository's root.
    pub(crate) fn write(&self, name: &str, text: &str) {
        let text = text.replace("{root}", self.0.to_str().unwrap());
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Writes over a file with one byte that is no UTF-8 text.
    pub(crate) fn garble(&self, name: &str) {
        fs::write(self.0.join(name), [0xff]).unwrap();
    }

    /// Copies the file or the folder `from` of this repository there, at `to`, each by its path from its own root. Each file is written as [`Self::write`] writes it.
    pub(crate) fn takes(&self, from: &str, to: &str) {
        let path = Path::new(ROOT).join(from);
        if path.is_file() {
            self.write(to, &fs::read_to_string(path).unwrap());
            return;
        }
        for entry in fs::read_dir(path).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            self.takes(&format!("{from}/{name}"), &format!("{to}/{name}"));
        }
    }

    /// Commits all that is there but `target/`, with `message`, and returns the commit.
    pub(crate) fn commit(&self, message: &str) -> String {
        self.write("target/message", message);
        self.run("git add --all -- :!target");
        let said = self.run("git commit --quiet --allow-empty --file target/message");
        assert_eq!(said.exit, Some(0), "{}", said.err);
        self.run("git rev-parse HEAD").out.trim().to_owned()
    }

    /// Returns what a file holds.
    pub(crate) fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }

    /// Runs the tool here with the words of `line`.
    pub(crate) fn xtask(&self, line: &str) -> Said {
        self.run(&format!("{} {line}", env!("CARGO_BIN_EXE_xtask")))
    }

    /// Returns what `run` says while nobody may open `path`, a file or a folder of this repository, which can then be opened as before.
    pub(crate) fn closed(&self, path: &str, run: impl FnOnce() -> Said) -> Said {
        let at = self.0.join(path);
        let open = fs::metadata(&at).unwrap().permissions();
        fs::set_permissions(&at, Permissions::from_mode(0o000)).unwrap();
        let said = run();
        fs::set_permissions(&at, open).unwrap();
        said
    }

    /// Returns each finding of a run of the checks of `member`, with the variables `with` too, as `<rule> <path>:<line>: <message>`, in order, once the run has said that no tool failed in its five checks.
    pub(crate) fn found(&self, member: &str, with: &[(&str, &str)]) -> Vec<String> {
        let line = format!(
            "{} verify --member {member} --format json",
            env!("CARGO_BIN_EXE_xtask")
        );
        let said = self.run_with(&line, with);
        assert!(
            said.err.contains(" and no failed tool in 5 commands"),
            "{}",
            said.err
        );
        let found = said.out.lines().map(|line| {
            let one: Value = serde_json::from_str(line).unwrap();
            let [rule, path, message] =
                ["rule", "path", "message"].map(|key| one[key].as_str().unwrap().to_owned());
            format!("{rule} {path}:{}: {message}", one["line"])
        });
        let mut found: Vec<String> = found.collect();
        found.sort();
        found
    }

    /// Asserts that each line of `out` that opens with `opening`, a finding's, says what `cargo xtask explain <rule>` says to do, and that `out` holds one such line.
    pub(crate) fn says_explained(&self, out: &str, opening: &str, rule: &str) {
        let explained = self.xtask(&format!("explain {rule}")).out;
        let fix = |line: &str| line.split_once(" — fix: ").map(|(_, fix)| fix.to_owned());
        let explained = explained.lines().next().and_then(fix);
        let found: Vec<&str> = out
            .lines()
            .filter(|line| line.starts_with(opening))
            .collect();
        assert!(!found.is_empty() && explained.is_some(), "{out}");
        for line in found {
            assert_eq!(fix(line), explained, "{line}");
        }
    }

    /// Runs the words of `line` here. Programs that stand in the repository's root are found before any other, and git reads no settings but the repository's and those of the file `global`.
    pub(crate) fn run(&self, line: &str) -> Said {
        self.run_with(line, &[])
    }

    /// Runs the words of `line` here, with these variables too. Of those that this test was started with, none that tells cargo, Rust or git what to do is there, and none of this repository's own, such as the server that a run of `verify` gives its tests. A person's linker stays, as the tool keeps it for its checks: the checkout's builds were made with it, and cargo would take each of them as stale without it.
    pub(crate) fn run_with(&self, line: &str, with: &[(&str, &str)]) -> Said {
        let told = |(name, _): &(OsString, OsString)| {
            let name = name.to_string_lossy();
            let is_place = ["CARGO_HOME", "RUSTUP_HOME"].contains(&&*name);
            let links = name.starts_with("CARGO_TARGET_") && name.ends_with("_LINKER");
            let opens = |opening: &&str| name.starts_with(opening);
            !is_place && !links && ["CARGO", "RUST", "GIT_", "FIRSTORDER_"].iter().any(opens)
        };
        let mut words = line.split_whitespace();
        let path = format!("{}:{}", self.0.display(), std::env::var("PATH").unwrap());
        let ended = Command::new(words.next().unwrap())
            .args(words)
            .current_dir(&self.0)
            .env_clear()
            .envs(std::env::vars_os().filter(|of| !told(of)))
            .env("PATH", path)
            .env("GIT_CEILING_DIRECTORIES", env!("CARGO_TARGET_TMPDIR"))
            .env("GIT_CONFIG_GLOBAL", self.0.join("global"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs([
                ("GIT_AUTHOR_NAME", "a"),
                ("GIT_AUTHOR_EMAIL", "a@example.com"),
            ])
            .envs([
                ("GIT_COMMITTER_NAME", "a"),
                ("GIT_COMMITTER_EMAIL", "a@example.com"),
            ])
            .envs(with.iter().copied())
            .output()
            .unwrap();
        let [out, err] = [ended.stdout, ended.stderr].map(|text| String::from_utf8(text).unwrap());
        Said {
            exit: ended.status.code(),
            out,
            err,
        }
    }
}
