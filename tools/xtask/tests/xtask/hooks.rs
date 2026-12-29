// SPDX-License-Identifier: Apache-2.0
//! The hooks: what a session is refused and told, and what git's hook runs before a push.

use serde_json::{Value, json};

use crate::tree::{Said, Tree, unread};

/// The tool, as a hook starts it.
const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

/// Returns a repository of git's on the branch `branch`, with what `members.toml` holds and this repository's hooks.
fn repository(name: &str, branch: &str, members: &str) -> Tree {
    let tree = Tree::new(name, members);
    tree.run(&format!("git init --quiet --initial-branch {branch}"));
    tree.write(".gitignore", "/target\n/given\n/heard\n/global\n/cache\n");
    tree.write("feed.sh", "input=$1\nshift\nexec \"$@\" < \"$input\"\n");
    for file in [
        "tools/hooks/pre-push",
        "tools/hooks/session",
        "tools/xtask/door.toml",
    ] {
        tree.takes(file, file);
        tree.run(&format!("chmod +x {file}"));
    }
    tree.write("Cargo.lock", "");
    tree.commit("all");
    tree
}

/// Runs the words of `line` with `given` on standard input.
fn fed(tree: &Tree, line: &str, given: &str) -> Said {
    tree.write("given", given);
    tree.run(&format!("sh feed.sh given {line}"))
}

/// Returns why the hook `event` refuses a call with these words, in a session of this mode, or nothing where it does not.
fn refused(tree: &Tree, event: &str, mode: &str, words: &Value) -> Option<String> {
    let given = json!({
        "cwd": tree.run("pwd").out.trim(),
        "permission_mode": mode,
        "tool_input": words,
    });
    let said = fed(tree, &format!("{XTASK} hook {event}"), &given.to_string());
    assert_eq!((said.exit, said.err.as_str()), (Some(0), ""));
    (!said.out.is_empty()).then(|| refusal(&said.out))
}

/// Returns the reason of an answer that refuses a call.
fn refusal(answer: &str) -> String {
    let answer: Value = serde_json::from_str(answer).unwrap();
    let of = &answer["hookSpecificOutput"];
    assert_eq!(of["permissionDecision"], "deny");
    of["permissionDecisionReason"].as_str().unwrap().to_owned()
}

/// What the guard refuses on every branch: a part of the reason, and the lines.
const SLIPS: [(&str, &str); 6] = [
    (
        "pushes to `main`",
        "git push origin main\ngit push origin work:main\ngit -C . push origin HEAD:refs/heads/main\necho a && git push --all\ngit push --branches\ngit push origin 'refs/heads/*'\nbash -c 'git push origin main'\necho \"$(git push origin main)\"\nX=1 timeout 5 git push origin main 2>&1 | tail\ngit push origin --delete main",
    ),
    (
        "takes away commits",
        "git push --force\ngit push -uf origin work\ngit push --force-with-lease=work origin work\ngit push origin +work\ngit push --forc\ngit push --mirror far\ndiff <(a) <(b); git push --force\ngit push origin work >&- ; git push -f\ngit push --force-if-includes origin work",
    ),
    (
        "is merged by `cargo xtask land <number>` alone",
        "gh pr merge 3 --squash\ngh -R o/r pr merge 3\ngh api -X PUT repos/o/r/pulls/3/merge\ngh api graphql -f query='mutation { enqueuePullRequest }'\ngh api graphql -f query='mutation { mergePullRequest }'\ngh api graphql -f query='mutation { enablePullRequestAutoMerge }'",
    ),
    (
        "approves no review",
        "gh pr review 3 --approve\ngh pr review -a 3\ngh api repos/o/r/pulls/3/reviews -f event=APPROVE\ngh api --method PUT 'repos/o/r/pulls/3/reviews/1/events?event=APPROVE'",
    ),
    (
        "skips git's hooks",
        "git push --no-verify\ngit commit -nm a\ngit commit --no-veri -m a\ngit merge --no-verify work\ngit am -n a.patch\ngit commit -s -n -m x\ngit commit -sn -m x",
    ),
    (
        "points git away",
        "git config core.hooksPath /dev/null\ngit config --unset core.hookspath\ngit -c core.hooksPath=a push origin work\nGIT_CONFIG_KEY_0=core.hooksPath git push origin work\ngit -ccore.hooksPath=a push origin work",
    ),
];

/// What only looks like one of them.
const FINE: [&str; 25] = [
    "git push",
    "git push -u origin work",
    "git push origin work 2>&1",
    "git push origin main-2",
    "git commit -m 'git push --force origin main'",
    "git commit -F - <<'E'\ngit push origin main\nE",
    "git commit -m a --author 'a <a@b>'",
    "git merge -n main",
    "git log main -n 3",
    "git config --get core.hooksPath",
    "gh pr view 3",
    "gh pr review 3 --comment -b 'merge and approve'",
    "gh api repos/o/r/pulls/3/reviews",
    "cargo test",
    "cargo nextest run --workspace",
    "git commit -uno -m a",
    "git commit -s -m a",
    "gh api -X GET 'repos/o/r/pulls/3/reviews?state=APPROVED'",
    "gh api repos/o/r/pulls/3/reviews --jq '.[] | select(.state == \"APPROVED\")'",
    "tools/hooks/session build",
    "cargo build --workspace",
    "cargo xtask verify",
    "echo git push origin main",
    "grep -r 'gh pr merge' .",
    "# git push origin main",
];

/// The guard refuses each of its six slips however it is written, and lets the work go on.
///
/// Scenario: on `main`, the guard is given pushes that name no branch; then, on a branch, lines that push to `main`, force a push, merge, approve, skip a hook or move the hooks; and then lines that only look like them, some of which hold the same words in a message or a here-document.
///
/// Expected behavior:
/// - each of the first two kinds is refused for its own reason;
/// - none of the last is.
#[test]
fn the_guard_refuses_each_slip_and_nothing_else() {
    let tree = repository("guard", "main", "");
    let says = |line: &str| refused(&tree, "shell", "default", &json!({ "command": line }));
    for line in [
        "git push",
        "git push origin HEAD",
        "cd . && git push -u origin",
    ] {
        assert!(says(line).unwrap().contains("pushes to `main`"), "{line}");
    }
    tree.run("git switch --quiet --create work");
    for (why, lines) in SLIPS {
        for line in lines.lines() {
            let said = says(line);
            assert!(
                said.as_ref().is_some_and(|said| said.contains(why)),
                "{line}: {said:?}"
            );
        }
    }
    for line in FINE {
        assert_eq!(says(line), None, "{line}");
    }
}

/// A call that the guard cannot read is refused.
///
/// Scenario: the guards of a shell line and of an edit are given no JSON, and a call with no words.
///
/// Expected behavior:
/// - each is refused.
#[test]
fn a_call_that_cannot_be_read_is_refused() {
    let tree = repository("unread", "work", "");
    for event in ["shell", "edit"] {
        let said = fed(&tree, &format!("{XTASK} hook {event}"), "no JSON");
        assert!(refusal(&said.out).contains("cannot read the call"));
        assert!(refused(&tree, event, "dontAsk", &json!({})).is_some());
    }
}

/// A session that can ask nobody does not write the files that judge a change.
///
/// Scenario: a file of the tool, one that is not there yet, one reached by way of another folder, the session's two settings files, the page of the contexts, the root manifest, a file of a crate, a context's own page and a card of guidance are edited, by a session that asks nobody and by each of the four whose edits of those files go ahead.
///
/// Expected behavior:
/// - the first seven are refused to the first session;
/// - nothing is refused to a session of `default`, `plan`, `acceptEdits` or `auto`; a session of a mode that is not known, or of none, is refused as the first.
#[test]
fn the_files_that_judge_a_change_are_written_with_leave() {
    let tree = repository("edits", "work", "");
    let held = [
        "tools/xtask/door.toml",
        "tools/hooks/new",
        "tools/../members.toml",
        ".claude/settings.json",
        ".claude/settings.local.json",
        "docs/spec/contexts.md",
        "Cargo.toml",
    ];
    let free = [
        "crates/wire/src/lib.rs",
        "docs/spec/board.md",
        ".claude/rules/card.md",
    ];
    for file in held.into_iter().chain(free) {
        let says = |mode: &str| refused(&tree, "edit", mode, &json!({ "file_path": file }));
        assert_eq!(
            says("bypassPermissions").is_some(),
            held.contains(&file),
            "{file}"
        );
        for mode in ["default", "plan", "acceptEdits", "auto"] {
            assert_eq!(says(mode), None, "{file} {mode}");
        }
        // A mode that is not known, or none, asks nobody.
        for mode in ["", "someNewMode"] {
            assert_eq!(says(mode).is_some(), held.contains(&file), "{file} {mode}");
        }
    }
}

/// Where the guard cannot read the list of the files that judge a change, it refuses the edit and says why.
///
/// Scenario: a session that asks nobody edits a file of a crate, while nobody may open the list; then while the list is not of its form, while it is no text, and while it is not there.
///
/// Expected behavior:
/// - each is refused, since the guard cannot tell which files judge a change;
/// - the first reason says that the list cannot be read, and to see that it can be; each of the others says what is wrong with the list, and to ask a person to mend it.
#[test]
fn an_edit_is_refused_where_the_list_of_what_judges_cannot_be_read() {
    let tree = repository("unlisted", "work", "");
    let list = "tools/xtask/door.toml";
    let edit = json!({
        "cwd": tree.run("pwd").out.trim(),
        "permission_mode": "bypassPermissions",
        "tool_input": { "file_path": "crates/wire/src/lib.rs" },
    });
    let edit = edit.to_string();
    let asked = || fed(&tree, &format!("{XTASK} hook edit"), &edit);

    let closed = refusal(&tree.closed(list, asked).out);
    tree.write(list, "held = \n");
    let wrong = refusal(&asked().out);
    tree.garble(list);
    let garbled = refusal(&asked().out);
    tree.run(&format!("rm {list}"));
    let gone = refusal(&asked().out);

    let why = "The guard cannot tell which files judge a change: ";
    let (_, _, line) = unread(list);
    assert_eq!(closed, format!("{why}{}", line.trim_end()));
    for (said, what) in [
        (wrong, " is not of its form: TOML parse error"),
        (
            garbled,
            " is not of its form: stream did not contain valid UTF-8. —",
        ),
        (gone, ": No such file or directory (os error 2). —"),
    ] {
        let opening = format!("{why}tool `xtask` failed: `{list}`{what}");
        assert!(said.starts_with(&opening), "{said}");
        let fix = " — fix: Ask a person to mend it.";
        assert!(said.ends_with(fix), "{said}");
    }
}

/// A stop runs the checks that need no test, and the turn goes on where they find something.
///
/// Scenario: a turn ends where a check names a file; again, as the turn that this sent on; where the check fails; and where it finds nothing.
///
/// Expected behavior:
/// - the first is blocked with the finding, and the second ends;
/// - the third is told what failed, and the last is told nothing.
#[test]
fn a_stop_is_answered_with_what_the_checks_found() {
    let members = "[member.one]\nholds = \"\"\n[member.one.check.its]\nrun = \"sh says.sh found.txt 1 1\"\nreport = \"files\"\nfix = \"mend it\"\n";
    let tree = repository("stops", "work", members);
    tree.write("a.txt", "");
    let stops = |active: bool| {
        let given = json!({ "cwd": ".", "stop_hook_active": active });
        fed(&tree, &format!("{XTASK} hook stop"), &given.to_string()).out
    };
    tree.write("found.txt", "a.txt\n");
    let blocked: Value = serde_json::from_str(&stops(false)).unwrap();
    assert_eq!(blocked["decision"], "block");
    assert!(
        blocked["reason"]
            .as_str()
            .unwrap()
            .contains("[its] a.txt:1: ")
    );
    assert_eq!(stops(true), "");

    tree.write("found.txt", "");
    let failed: Value = serde_json::from_str(&stops(false)).unwrap();
    let text = failed["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(
        text.contains("Not every check ran") && text.contains("tool `sh` failed"),
        "{text}"
    );

    tree.write(
        "members.toml",
        &members.replace("found.txt 1 1", "found.txt 0 1"),
    );
    assert_eq!(stops(false), "");
}

/// Before its program is built, the sessions' hook refuses what it could have to refuse, and nothing else.
///
/// Scenario: the hook is called with no program in the cache, in the harness's shape, for a push, a merge, an approval, a skipped hook and git's hooks moved, for a listing, the door's own command, the line that builds the program and a commit, for an edit and for a stop; then the program is put where the hook looks for it, and the push is made again.
///
/// Expected behavior:
/// - the first five are refused with the line that builds the program, the next four and the edit go ahead, and the stop says that nothing was checked;
/// - the program then refuses the push for its own reason.
#[test]
fn a_hook_with_no_program_lets_no_push_through() {
    let tree = repository("unbuilt", "work", "");
    let root = tree.run("pwd").out.trim().to_owned();
    tree.run("rm -rf cache");
    let hook = |event: &str, line: &str| {
        // As the harness gives it: its other fields name the hook, and folders that hold `hooks`.
        let given = json!({
            "session_id": "a", "transcript_path": format!("{root}/hooks/a.jsonl"), "cwd": root,
            "hook_event_name": "PreToolUse", "tool_name": "Bash", "permission_mode": "default",
            "tool_input": { "command": line },
        });
        let line = format!("env XDG_CACHE_HOME={root}/cache tools/hooks/session {event}");
        fed(&tree, &line, &given.to_string()).out
    };
    let push = "git push origin main";
    assert!(refusal(&hook("shell", push)).contains("`tools/hooks/session build`"));
    for line in [
        "git commit --no-verify",
        "gh pr merge 3",
        "gh pr review --approve 3",
        "gh pr review 3 -a",
        "git commit -n -m x",
        "git commit -sn -m x",
        "git am -n a.patch",
        "git config core.hooksPath a",
    ] {
        assert!(
            refusal(&hook("shell", line)).contains("`tools/hooks/session build`"),
            "{line}"
        );
    }
    for line in [
        "ls",
        "cargo xtask verify",
        "tools/hooks/session build",
        "git commit -m 'verify hooks'",
        "git commit -uno -m x",
    ] {
        assert_eq!(hook("shell", line), "", "{line}");
    }
    assert_eq!(hook("edit", push), "");
    let unattended =
        json!({ "cwd": root, "permission_mode": "dontAsk", "tool_input": { "file_path": "a" } });
    let line = format!("env XDG_CACHE_HOME={root}/cache tools/hooks/session edit");
    assert!(refusal(&fed(&tree, &line, &unattended.to_string()).out).contains("asks nobody"));
    let stop: Value = serde_json::from_str(&hook("stop", "")).unwrap();
    assert!(stop.to_string().contains("No check ran"));

    let sources = tree
        .run("git rev-parse HEAD:tools/xtask HEAD:Cargo.lock")
        .out;
    let key = fed(&tree, "git hash-object --stdin", &sources).out;
    let folder = format!("cache/firstorder/xtask/{}", key.trim());
    tree.run(&format!("mkdir -p {folder}"));
    tree.run(&format!("cp {XTASK} {folder}/xtask"));
    assert!(refusal(&hook("shell", push)).contains("pushes to `main`"));
}

/// Git's hook runs the clone's own first, with git's words and lines, and then the checks that run no test, in every worktree of the clone.
///
/// Scenario: `doctor` sets the hook in a clone whose folder holds `pre-push.local`; a worktree of it pushes its branch, whose commits are scanned for secrets and then judged; then the checks find a fault; then with a file that is not committed; then the clone's own hook refuses, and then cannot be run.
///
/// Expected behavior:
/// - the first push hands the clone's own hook the remote and git's line, runs the checks that run no test, with no variable that names a repository, and arrives: no test is started;
/// - none of the others arrives, and the checks do not run where the clone's own hook or the checkout stops the push.
#[test]
fn a_push_runs_the_clones_own_hook_and_then_the_checks() {
    let tree = repository("pushes", "main", "");
    let root = tree.run("pwd").out.trim().to_owned();
    tree.run("git init --quiet --bare target/far");
    tree.run(&format!("git remote add origin {root}/target/far"));
    tree.write(
        "cargo",
        "#!/bin/sh\necho \"checks: $* ${GIT_DIR-none}\" >> {root}/heard\n",
    );
    tree.run("chmod +x cargo");
    let own = ".git/hooks/pre-push.local";
    let listens = "#!/bin/sh\n{ echo \"own: $*\"; cat; } >> {root}/heard\n";
    tree.write(own, listens);
    tree.run(&format!("chmod +x {own}"));
    tree.commit("all");
    assert_eq!(tree.xtask("doctor --install").exit, Some(0));
    tree.run("git worktree add --quiet -b work target/beside");
    let push = || {
        tree.write("heard", "");
        let exit = tree
            .run("git -C target/beside push --quiet origin work")
            .exit;
        (exit == Some(0), tree.read("heard"))
    };
    let more = || {
        tree.run("git -C target/beside commit --quiet --allow-empty --message more");
        tree.run("git rev-parse work").out.trim().to_owned()
    };

    let head = more();
    let none = "0".repeat(40);
    let line = format!("refs/heads/work {head} refs/heads/work {none}");
    let scan = format!("checks: xtask secrets --pushed origin {head} {root}/.git/worktrees/beside");
    let all = format!(
        "own: origin {root}/target/far\n{line}\n{scan}\nchecks: xtask verify --fast none\n"
    );
    assert_eq!(push(), (true, all));

    // The checks find a fault: the push does not arrive.
    let checks = tree.read("cargo");
    tree.write(
        "cargo",
        &(checks.clone() + "case $* in *verify*) exit 1 ;; esac\n"),
    );
    more();
    let (arrived, said) = push();
    assert!(!arrived && said.contains("xtask verify --fast"), "{said}");
    tree.write("cargo", &checks);

    more();
    tree.write("target/beside/more", "");
    let (arrived, said) = push();
    assert!(
        !arrived && said.contains("own") && !said.contains("xtask verify"),
        "{said}"
    );
    tree.run("rm target/beside/more");

    tree.write(own, &(listens.to_owned() + "exit 1\n"));
    let (arrived, said) = push();
    assert!(
        !arrived && said.contains("own") && !said.contains("xtask verify"),
        "{said}"
    );
    tree.run(&format!("chmod -x {own}"));
    assert_eq!(push(), (false, String::new()));
}

/// `doctor` says that the hook is not set, and takes no other hook away to set it.
///
/// Scenario: `doctor` judges a clone; it is told to install where the clone has a hook of its own that is no `pre-push.local`, then three others, one a link, beside a file that cannot be run, a folder and a dangling link, which stay; where git is pointed at another folder, and where a worktree of the clone has no `tools/hooks`, which `doctor` also names; then with none of these.
///
/// Expected behavior:
/// - the first exits 1 and names the rule;
/// - each of the four exits 2, names what stands in the way, and changes nothing;
/// - the last exits 0, and `doctor` then finds nothing.
#[test]
fn doctor_takes_no_hook_away() {
    let tree = repository("hooked", "main", "");
    let set = || tree.run("git config --get core.hooksPath").out;
    let judged = tree.xtask("doctor");
    assert_eq!(judged.exit, Some(1));
    assert!(
        judged
            .out
            .starts_with("[HOOK-001] tools/hooks/pre-push:1: "),
        "{}",
        judged.out
    );
    let stands = |named: &str| {
        let was = set();
        let said = tree.xtask("doctor --install");
        assert_eq!((said.exit, set()), (Some(2), was));
        assert!(said.err.contains(named), "{}", said.err);
    };

    tree.write(".git/hooks/pre-push", "#!/bin/sh\n");
    tree.run("chmod +x .git/hooks/pre-push");
    stands("pre-push.local");
    tree.run("rm .git/hooks/pre-push");
    tree.write(".git/hooks/pre-commit", "#!/bin/sh\n");
    tree.write(".git/hooks/commit-msg", "#!/bin/sh\n");
    // Git runs neither a file that cannot be run nor a folder.
    tree.write(".git/hooks/.DS_Store", "");
    tree.write(".git/hooks/kept/a", "");
    tree.run("chmod +x .git/hooks/pre-commit .git/hooks/commit-msg");
    // Git runs a link to a file that can be run, and no dangling one.
    tree.write("target/post-merge", "#!/bin/sh\n");
    tree.run("chmod +x target/post-merge");
    tree.run("ln -s ../../target/post-merge .git/hooks/post-merge");
    tree.run("ln -s ../../target/gone .git/hooks/post-checkout");
    stands("`commit-msg`, `post-merge`, `pre-commit`");
    tree.run("rm .git/hooks/pre-commit .git/hooks/commit-msg .git/hooks/post-merge");
    tree.run("git config core.hooksPath elsewhere");
    stands("`elsewhere`");
    tree.run("git config --unset core.hooksPath");
    tree.run("git rm --quiet -r tools/hooks");
    tree.commit("all");
    tree.run("git worktree add --quiet -b old target/older");
    tree.run("git revert --no-edit HEAD");
    stands("target/older");
    assert!(tree.xtask("doctor").out.contains("target/older"));
    tree.run("git worktree remove target/older");

    assert_eq!(tree.xtask("doctor --install").exit, Some(0));
    assert_eq!(set(), "tools/hooks\n");
    assert_eq!(tree.xtask("doctor").exit, Some(0));
}
