// SPDX-License-Identifier: Apache-2.0
//! The built tool, run in repositories of the tests' own: what it says of a check, and how it ends.

#[cfg(test)]
mod change;
#[cfg(test)]
mod charts;
#[cfg(test)]
mod ci;
#[cfg(test)]
mod doctor;
#[cfg(test)]
mod explain;
#[cfg(test)]
mod github;
#[cfg(test)]
mod guides;
#[cfg(test)]
mod hooks;
#[cfg(test)]
mod land;
#[cfg(test)]
mod map;
#[cfg(test)]
mod modules;
#[cfg(test)]
mod planted;
#[cfg(test)]
mod reports;
#[cfg(test)]
mod repository;
#[cfg(test)]
mod secrets;
#[cfg(test)]
mod shape;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tree;
#[cfg(test)]
mod verify;

#[cfg(test)]
use crate::tree::Tree;
#[cfg(test)]
use nix::{
    errno::Errno,
    sys::signal::{Signal, kill},
    unistd::Pid,
};

/// Two members. The tool of `zebra` names the files of `found.txt` and ends badly; those of `ant` print the same, and are content.
#[cfg(test)]
const MEMBERS: &str = r#"
[member.zebra]
holds = "A member."
[member.zebra.check.layout]
run = "sh says.sh found.txt 1 1"
report = "files"
fix = "run `{code}`"
[member.ant]
holds = "Another."
[member.ant.check.layout]
run = "sh says.sh found.txt 0 1"
report = "files"
fix = "lay it out"
[member.ant.check.tests]
run = "sh says.sh found.txt 0 1"
kind = "test"
report = "files"
fix = "mend it"
"#;

/// A fault is one line in each form, with the rule, the place, what is wrong and what to do.
///
/// Scenario: both members are checked once for each form. The file that is found has a name that holds what GitHub's commands reserve.
///
/// Expected behavior:
/// - each run exits 1 and prints that one fault: in words, as JSON by its fields, and as GitHub's command with the reserved characters escaped;
/// - standard error says what each command came to, where all that a tool with a fault printed is, and the sum.
#[test]
fn a_fault_is_one_line_in_each_form() {
    let tree = Tree::new("forms", MEMBERS);
    tree.write("b, c%.txt", "");
    tree.write("found.txt", "{root}/b, c%.txt\n");
    let says = "The file is not laid out as its tool lays it out.";
    let text = format!("[layout] b, c%.txt:1: {says} — fix: Run `layout`.\n");
    let json = format!(
        r#"{{"path":"b, c%.txt","line":1,"rule":"layout","message":"{says}","fix":"Run `layout`."}}"#
    ) + "\n";
    let github = "::error file=b%2C c%25.txt,line=1,title=layout::";
    let github = format!("{github}{}", text.replace('%', "%25"));

    for (form, line) in [("text", text), ("json", json), ("github", github)] {
        let said = tree.xtask(&format!("verify --format {form}"));

        assert_eq!((said.exit, said.out), (Some(1), line));
        assert!(said.err.contains("note: zebra/layout: 1 finding, "));
        assert!(
            said.err
                .contains(" s; `target/xtask/zebra-layout.log` may hold more\n")
        );
        let sum = "verify: 1 finding and no failed tool in 3 commands, the checks of zebra, ant, ";
        assert!(said.err.contains(sum), "{}", said.err);
    }
}

/// The words choose which checks run, and a tool that is content finds nothing, whatever it prints.
///
/// Scenario: the member whose tools are content is checked alone, whole, then fast, then its tests alone.
///
/// Expected behavior:
/// - each run exits 0 and prints nothing on standard output;
/// - the first says that it ran both checks, the second that it ran the one that is no test, and the third the one that is.
#[test]
fn the_words_choose_which_checks_run() {
    let tree = Tree::new("chosen", MEMBERS);
    tree.write("found.txt", "{root}/b.txt\n");
    let sums = [
        ("verify --member ant", "in 2 commands, the checks of ant, "),
        (
            "verify --fast --member ant",
            "in 1 command, the checks that run no test, of ant, ",
        ),
        (
            "verify --tests --member ant",
            "in 1 command, the checks of ant, ",
        ),
    ];
    for (line, sum) in sums {
        let said = tree.xtask(line);

        assert_eq!((said.exit, said.out), (Some(0), String::new()));
        assert!(said.err.contains(sum), "{}", said.err);
    }
}

/// Words that ask for nothing are refused, and so is a list of members that cannot be read: neither passes as a clean run.
///
/// Scenario: an unknown command, option, form and member, and an option without its value; the checks that are no test asked with the tests alone, or with crates, some or every crate; in a workspace, a crate that it does not have, and no crate, as an empty word, where a member's tests run under nextest; the checks that are no test, where each is one; a member that owes none; then a `members.toml` with a key that is none; then no word at all.
///
/// Expected behavior:
/// - each of the first exits 2, prints nothing on standard output, and names what is not understood, or says that nothing was checked;
/// - no word lists the commands, and exits 0.
#[test]
fn words_that_ask_for_nothing_are_refused() {
    let tree = Tree::new("refused", MEMBERS);
    let refused = |line: &str, why: &str| {
        let said = tree.xtask(line);
        assert_eq!((said.exit, said.out), (Some(2), String::new()), "{line}");
        assert!(said.err.contains(why), "{line}: {}", said.err);
    };
    refused("verfy", "`verfy` is no command");
    refused("verify --quick", "`verify` takes no `--quick`");
    refused("verify --format xml", "`--format` takes no `xml`");
    refused(
        "verify --member bee",
        "`bee` is no member: the members are `zebra`, `ant`",
    );
    refused("verify --member", "`--member` takes a value");
    let both = "`verify` takes `--fast` or `--tests`, not both";
    refused("verify --fast --tests", both);
    refused("verify --fast --crates a", both);
    refused("verify --fast --crates *", both);
    tree.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"c\"]\n",
    );
    tree.write(
        "c/Cargo.toml",
        "[package]\nname = \"c\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    );
    tree.write("c/src/lib.rs", "//! A crate.\n");
    refused(
        "verify --tests --crates d",
        "`--crates` names `d`, which is no crate of the workspace",
    );
    // An empty word, which a shell gives where a list of crates was lost.
    tree.write("empty.sh", "exec \"$1\" verify --tests --crates ''\n");
    let nextest = "[member.ant.check.crates]\nrun = \"cargo-nextest nextest run --workspace\"\nkind = \"test\"\nreport = \"cargo\"\nfix = \"x\"\n";
    tree.write("members.toml", &(MEMBERS.to_owned() + nextest));
    let empty = tree.run(&format!("sh empty.sh {}", env!("CARGO_BIN_EXE_xtask")));
    assert_eq!((empty.exit, empty.out), (Some(2), String::new()));
    assert!(
        empty
            .err
            .contains("`--crates` names no crate, so the tests of `ant`"),
        "{}",
        empty.err
    );
    tree.write("members.toml", MEMBERS);
    let tests = MEMBERS.replace("kind = \"test\"\n", "");
    let tests = tests.replace("report =", "kind = \"test\"\nreport =");
    tree.write("members.toml", &tests);
    refused("verify --fast", "Nothing was checked: ");
    tree.write(
        "members.toml",
        &(MEMBERS.to_owned() + "[member.bare]\nholds = \"\"\n"),
    );
    refused("verify --member bare", "Nothing was checked: ");
    tree.write("members.toml", &MEMBERS.replace("kind =", "kin ="));
    refused("verify", "`tests`: unknown field `kin`");

    let listed = tree.xtask("");
    assert_eq!(listed.exit, Some(0));
    assert!(listed.out.contains("\ncargo xtask verify "));
}

/// The tool's own commands still start once another file stands in the tool's place, as one does when Rust's tests have built the tool again.
///
/// Scenario: on Linux, where a running program no longer names its file once that is replaced, a copy of the tool checks a member. The first check puts a new file in the copy's place, and the second runs `xtask`.
///
/// Expected behavior:
/// - both commands run, no tool fails, and the run exits 0.
#[cfg(target_os = "linux")]
#[test]
fn the_tool_starts_itself_once_its_file_is_replaced() {
    let check = |name: &str, run: &str| {
        format!("[member.one.check.{name}]\nrun = \"{run}\"\nreport = \"files\"\nfix = \"x\"\n")
    };
    let checks = check("first", "sh swap.sh") + &check("second", "xtask");
    let tree = Tree::new("replaced", &format!("[member.one]\nholds = \"\"\n{checks}"));
    tree.write("swap.sh", "cp tool new && mv new tool\n");
    tree.run(&format!("cp {} tool", env!("CARGO_BIN_EXE_xtask")));

    let said = tree.run("tool verify");

    assert_eq!(said.exit, Some(0), "{}", said.err);
    assert!(
        said.err.contains("no failed tool in 2 commands"),
        "{}",
        said.err
    );
}

/// A check that runs for its limit is stopped with all that it started, and a program that outlives its check holds nothing.
///
/// Scenario: a `kill` that ends nothing stands first on the path. One member's check names a test, prints a line of 250 characters and one of JSON, starts a program that sleeps, and sleeps itself, with a limit of 1 second; another member's check, with no limit, starts a program that sleeps and ends at once. Each sleeping program writes its number to a file.
///
/// Expected behavior:
/// - the run ends within seconds, exits 1, and its one finding names the check, its limit and the last lines that it printed, each cut to 200 characters, with no JSON and no empty stream;
/// - the program that the stopped check started is ended too.
#[test]
fn a_check_past_its_limit_is_stopped_with_all_that_it_started() {
    let check = |member: &str, run: &str, limit: &str| {
        format!(
            "[member.{member}]\nholds = \"\"\n[member.{member}.check.test]\nrun = \"{run}\"\n{limit}report = \"files\"\nfix = \"x\"\n"
        )
    };
    let members = check("one", "sh waits.sh", "limit = 1\n") + &check("two", "sh leaves.sh", "");
    let tree = Tree::new("limit", &members);
    tree.write(
        "waits.sh",
        "echo started the_slow_test\nprintf '%0250d\\n' 0\necho '{\"reason\":\"x\"}'\nsleep 60 &\necho $! > waits.pid\nsleep 60\n",
    );
    tree.write("leaves.sh", "sleep 60 &\necho $! > leaves.pid\n");
    // A `kill` that ends nothing stands first on the path: the stop needs no program.
    tree.write("kill", "exit 0\n");
    tree.run("chmod +x kill");

    let said = tree.xtask("verify");

    let took = said.err.trim_end().rsplit(", ").next().unwrap();
    assert!(
        took.trim_end_matches(" s").parse::<f64>().unwrap() < 20.0,
        "{}",
        said.err
    );
    assert_eq!(said.exit, Some(1), "{}", said.err);
    let wide = "0".repeat(200);
    assert_eq!(
        said.out,
        format!(
            "[limit] one:1: `sh waits.sh` ran for its limit of 1 s, and was stopped. The last lines that it printed: started the_slow_test / {wide}. — fix: Read `target/xtask/one-test.log` for what waits without end, and correct it; raise the check's `limit` in `members.toml` only where it needs more time.\n"
        )
    );
    let pid = |file: &str| Pid::from_raw(tree.read(file).trim().parse().unwrap());
    assert!(
        is_gone(pid("waits.pid")),
        "the program that the stopped check started still runs"
    );
    kill(pid("leaves.pid"), Signal::SIGKILL).unwrap();
}

/// Whether the program `pid` ends. A signal ends a program a moment after it is sent, so its end is waited for, 5 s at most.
#[cfg(test)]
fn is_gone(pid: Pid) -> bool {
    (0..250).any(|_| {
        if kill(pid, None) == Err(Errno::ESRCH) {
            return true;
        }
        #[expect(
            clippy::disallowed_methods,
            reason = "a non-child's death sends no event; polled for 5 s at most"
        )]
        std::thread::sleep(std::time::Duration::from_millis(20));
        false
    })
}

/// A tool that is told to end ends what it started, and then as it was told to.
///
/// Scenario: a check starts a program that sleeps, and sleeps itself; the run is interrupted, as by a person's Ctrl-C, and another is terminated.
///
/// Expected behavior:
/// - each run ends by its signal, and names no finding;
/// - the check and the program that it started are ended.
#[test]
fn a_tool_that_is_told_to_end_ends_its_checks() {
    let check = "run = \"sh waits.sh\"\nreport = \"files\"\nfix = \"x\"\n";
    let members = format!("[member.one]\nholds = \"\"\n[member.one.check.its]\n{check}");
    for (signal, exit) in [("INT", 130), ("TERM", 143)] {
        let tree = Tree::new(&format!("told-{signal}"), &members);
        tree.write(
            "waits.sh",
            "sleep 60 &\necho $! $$ > now && mv now waits.pid\nwait\n",
        );
        tree.write(
            "tells.sh",
            "\"$1\" verify &\nuntil [ -e waits.pid ] || ! kill -0 $! 2>/dev/null; do sleep 0.02; done\nkill -$2 $!\nwait $!\n",
        );

        let said = tree.run(&format!(
            "sh tells.sh {} {signal}",
            env!("CARGO_BIN_EXE_xtask")
        ));

        assert_eq!(
            (said.exit, said.out),
            (Some(exit), String::new()),
            "{}",
            said.err
        );
        for pid in tree.read("waits.pid").split_whitespace() {
            assert!(is_gone(Pid::from_raw(pid.parse().unwrap())), "{signal}");
        }
    }
}

/// A tool that could not judge is never a pass, and never a finding.
///
/// Scenario: a check whose program does not exist; one that ends badly and names no fault; one that prints one word, which is no file; and the second again, beside one that finds a file.
///
/// Expected behavior:
/// - the first three exit 2, print nothing on standard output, and say which tool failed and what to do;
/// - the second names the file that holds all that the tool printed, and the third takes no word for a file;
/// - the last exits 2, since a run that a tool did not judge whole is judged by nobody, and prints the finding and says which tool failed.
#[test]
fn a_tool_that_could_not_judge_is_a_failed_tool() {
    let keys = "report = \"files\"\nfix = \"lay it out\"\n";
    let check =
        |name: &str, run: &str| format!("[member.one.check.{name}]\nrun = \"{run}\"\n{keys}");
    let one = |check: &str| format!("[member.one]\nholds = \"\"\n{check}");
    let broken = check("layout", "sh says.sh said.txt 3 2");
    let tree = Tree::new("failed", "");
    tree.write("said.txt", "reading the files\nerror: no such rule\n\n");
    tree.write("b.txt", "");
    tree.write("found.txt", "{root}/b.txt\n");
    let fails = |members: &str, exit: i32, why: &str| {
        tree.write("members.toml", members);
        let said = tree.xtask("verify");
        assert_eq!(
            (said.exit, said.out.lines().count()),
            (Some(exit), usize::from(exit == 1))
        );
        assert!(said.err.contains(why), "{}", said.err);
    };

    fails(
        &one(&check("layout", "no-such-tool x")),
        2,
        "tool `no-such-tool` failed: It did not start: No such file or directory (os error 2). — fix: Install `no-such-tool`, and put it on `PATH`.",
    );
    fails(
        &one(&broken),
        2,
        "tool `sh` failed: `sh says.sh said.txt 3 2` ended with exit status: 3, and named no fault that can be read. Its last line: error: no such rule. — fix: Read `target/xtask/one-layout.log`, which holds all that it printed, and correct what stops it.",
    );
    assert!(
        tree.read("target/xtask/one-layout.log")
            .contains("reading the files\n")
    );
    tree.write("word.txt", "Aborted\n/no/such/file\n");
    fails(
        &one(&check("layout", "sh says.sh word.txt 1 1")),
        2,
        "named no fault that can be read. Its last line: /no/such/file. ",
    );
    let both = broken.clone() + &check("other", "sh says.sh found.txt 1 1");
    tree.write("members.toml", &one(&both));
    let said = tree.xtask("verify");
    assert!(
        said.exit == Some(2)
            && said.out.lines().count() == 1
            && said.err.contains("tool `sh` failed: ")
            && said.err.contains("verify: 1 finding and 1 failed tool"),
        "{}",
        said.err
    );
}

/// A run that cannot write in `target/xtask` is a failed tool, which says what that folder cannot hold, and the one thing to do about it.
///
/// Scenario: a file stands in the folder's place, in a repository that holds a chart and a module; `verify` runs a check, `charts lint` helm over the chart, and `modules layout` Terraform over the module.
///
/// Expected behavior:
/// - each run exits 2, prints nothing on standard output, and says in one line that `target/xtask` cannot hold the check's log, helm's own folder or the copy of the modules' files, with the machine's words, and to make it a folder that can be written to.
#[test]
fn a_run_that_cannot_write_its_folder_says_what_it_cannot_hold() {
    let tree = Tree::new("unheld", MEMBERS);
    tree.run("git init --quiet");
    tree.write("found.txt", "");
    tree.write("charts/one/Chart.yaml", "");
    tree.write("terraform/one/main.tf", "");
    tree.write("target/xtask", "");
    for (line, what) in [
        (
            "verify --member ant --fast",
            "the log `target/xtask/ant-layout.log`",
        ),
        ("charts lint", "helm's own folder"),
        ("modules layout", "a copy of the files of `terraform/`"),
    ] {
        let said = tree.xtask(line);

        let failed = format!(
            "tool `xtask` failed: `target/xtask` cannot hold {what}: File exists (os error 17). — fix: Make `target/xtask` a folder that can be written to.\n"
        );
        assert_eq!((said.exit, said.out.as_str()), (Some(2), ""), "{line}");
        assert!(said.err.contains(&failed), "{line}: {}", said.err);
    }
}

/// Findings are sorted, one that is said twice is printed once, and a person is shown the first 50.
///
/// Scenario: a check that names 60 files from the last to the first, the last of them twice; and a check of the next member that names the same.
///
/// Expected behavior:
/// - the text is the first 50 files in order, with the fix of the first check, and says that 10 more are left;
/// - JSON holds all 60, and so does `target/xtask/findings.jsonl` after the run in text.
#[test]
fn findings_are_sorted_and_a_person_is_shown_the_first() {
    let both = MEMBERS.replacen("found.txt 0 1", "found.txt 1 1", 1);
    let tree = Tree::new("many", &both);
    let files = (10..70).rev().chain([69]);
    let files: Vec<String> = files.map(|n| format!("{n}.txt")).collect();
    for file in &files {
        tree.write(file, "");
    }
    tree.write("found.txt", &files.join("\n"));

    let text = tree.xtask("verify");
    let counted = tree.read("target/xtask/findings.jsonl");
    let json = tree.xtask("verify --format json");

    assert_eq!(
        (text.out.lines().count(), json.out.lines().count()),
        (50, 60)
    );
    assert_eq!(counted, json.out);
    let first = text.out.lines().next().unwrap();
    assert!(first.starts_with("[layout] 10.txt:1: "), "{first}");
    assert!(first.ends_with(" — fix: Run `layout`."), "{first}");
    assert!(
        text.err
            .contains("note: 10 more; `--format json` prints every one")
    );
}
