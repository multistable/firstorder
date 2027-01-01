// SPDX-License-Identifier: Apache-2.0
//! The bounds of a workflow's file: each is met, and passed by one, and no file costs more than they allow.

use std::fmt::Write as _;

use firstorder_landing_infrastructure::workflows::Unreadable;

use super::secrets::named;
use super::{job, read_text};

/// Returns a file that is read, with `env` as the workflow's own variables.
fn with(env: &str) -> String {
    format!("on: push\nenv: {env}\njobs: {{test: {{}}}}\n")
}

/// Returns why the file `text` did not read, or none where it did.
fn refused(text: &str) -> Option<Unreadable> {
    read_text(text).err()
}

/// A file is as long as its bound lets it be, and no longer.
///
/// Scenario: a file of 524,288 bytes, most of them a remark, and the same with one more.
///
/// Expected behavior:
/// - the first is read;
/// - the other is refused for its length.
#[test]
fn a_file_is_as_long_as_its_bound_and_no_longer() {
    let long = |bytes: usize| {
        let opens = format!("{}#", with("{}"));
        format!("{opens}{}", "x".repeat(bytes - opens.len()))
    };

    assert_eq!(refused(&long(524_288)), None);
    assert_eq!(refused(&long(524_289)), Some(Unreadable::TooLong));
}

/// A file holds as many values as its bound lets it hold, and no more.
///
/// Scenario: a file of 100,000 values, most of them one list's, and the same with one more.
///
/// Expected behavior:
/// - the first is read;
/// - the other is refused as no map within the program's limits.
#[test]
fn a_file_holds_as_many_values_as_its_bound_and_no_more() {
    // Beside the names: the file's map, `on`, `push`, `env`, its list, `jobs`, their map, `test` and its map.
    let values = |values: usize| with(&format!("[{}]", "a,".repeat(values - 9)));

    assert_eq!(refused(&values(100_000)), None);
    assert_eq!(refused(&values(100_001)), Some(Unreadable::NoMap));
}

/// A file holds as much text as its bound lets it hold, what its aliases repeat counted each time.
///
/// Scenario: a file of 8,388,608 bytes of text, most of them by an alias that repeats a text of 65,536 letters 126 times, and the same with one letter more.
///
/// Expected behavior:
/// - the first is read;
/// - the other is refused as no map within the program's limits.
#[test]
fn a_file_holds_as_much_text_as_its_bound_and_no_more() {
    // Beside the letters: `on`, `push`, `env`, `a`, `b`, `c`, `jobs` and `test`.
    let text = |bytes: usize| {
        with(&format!(
            "{{a: &a {}, b: [{}], c: {}}}",
            "x".repeat(65_536),
            "*a,".repeat(126),
            "x".repeat(bytes - 127 * 65_536 - 20)
        ))
    };

    assert_eq!(refused(&text(8_388_608)), None);
    assert_eq!(refused(&text(8_388_609)), Some(Unreadable::NoMap));
}

/// A file goes as deep as its bound lets it go, and no deeper, by an alias as by its own brackets.
///
/// Scenario: a file of 64 maps and lists one inside another, and the same with one more; one of 42 lists around an alias of 41 more; and one that opens 100,000 lists by brackets, and one by dashes.
///
/// Expected behavior:
/// - the first is read;
/// - each of the others is refused as no map within the program's limits, and none runs out of room.
#[test]
fn a_file_goes_as_deep_as_its_bound_and_no_deeper() {
    let lists =
        |deep: usize, holds: &str| format!("{}{holds}{}", "[".repeat(deep), "]".repeat(deep));

    // Beside the lists: the file's map.
    assert_eq!(refused(&with(&lists(63, ""))), None);
    for env in [
        lists(64, ""),
        format!("{{a: &a {}, b: {}}}", lists(41, "x"), lists(42, "*a")),
        "[".repeat(100_000),
        format!("\n  {}x", "- ".repeat(100_000)),
    ] {
        assert_eq!(
            refused(&with(&env)),
            Some(Unreadable::NoMap),
            "{}",
            env.get(..40).unwrap()
        );
    }
}

/// A file's anchors keep as much as their bound lets them keep, and no more.
///
/// Scenario: a file whose list of 29,900 names stands inside ten anchors, which keep 299,000 names and the beginnings and ends of their own lists; and the same with 30,000 names.
///
/// Expected behavior:
/// - the first is read;
/// - the other is refused as no map within the program's limits.
#[test]
fn a_files_anchors_keep_as_much_as_their_bound_and_no_more() {
    let kept = |names: usize| {
        let anchors = (0..10).fold(String::new(), |mut anchors, level| {
            write!(anchors, "&a{level} [").unwrap();
            anchors
        });
        with(&format!(
            "{anchors}{}{}",
            "x,".repeat(names),
            "]".repeat(10)
        ))
    };

    assert_eq!(refused(&kept(29_900)), None);
    assert_eq!(refused(&kept(30_000)), Some(Unreadable::NoMap));
}

/// What is copied for a file's anchors is no more text than a file may hold.
///
/// Scenario: a file of 32 lists one inside another, each with its anchor, around one text of 262,143 letters and an escape, which makes 8,388,608 bytes of copies; the same with one letter more; and one of 22 such lists around 400,000 letters and an escape.
///
/// Expected behavior:
/// - the first is read;
/// - each of the others is refused as no map within the program's limits.
#[test]
fn what_is_copied_for_a_files_anchors_is_bound_as_its_text_is() {
    let copied = |lists: usize, letters: usize| {
        let anchors = (0..lists).fold(String::new(), |mut anchors, level| {
            write!(anchors, "&a{level} [").unwrap();
            anchors
        });
        let text = "x".repeat(letters);
        with(&format!("{anchors}\"{text}\\n\"{}", "]".repeat(lists)))
    };

    assert_eq!(refused(&copied(32, 262_143)), None);
    for (lists, letters) in [(32, 262_144), (22, 400_000)] {
        assert_eq!(
            refused(&copied(lists, letters)),
            Some(Unreadable::NoMap),
            "{lists}"
        );
    }
}

/// What a file says once and has read again and again counts each time.
///
/// Scenario: a file of nine lists, each but the first of nine aliases of the one before, which is 43,046,721 values at its end; and one whose map holds itself.
///
/// Expected behavior:
/// - each is refused as no map within the program's limits.
#[test]
fn what_an_alias_repeats_counts_each_time() {
    let mut lists = String::from("{l0: &l0 [x],");
    for level in 1..9 {
        let before = format!("*l{},", level - 1).repeat(9);
        write!(lists, "l{level}: &l{level} [{before}],").unwrap();
    }
    lists.push('}');

    for env in [lists.as_str(), "&a {b: *a}"] {
        assert_eq!(refused(&with(env)), Some(Unreadable::NoMap), "{env}");
    }
}

/// The secrets of a workflow's own variables, which each of its jobs is given, count once for each job.
///
/// Scenario: a workflow whose variables read 400 secrets, with 250 jobs, and with one more; and one whose variables read one secret of a name of 100,000 letters, with 83 jobs, and with one more.
///
/// Expected behavior:
/// - with the fewer jobs each job is given every secret of the variables;
/// - with one more, the first passes 100,000 values and the second 8,388,608 bytes of text, and each is refused as no map within the program's limits.
#[test]
fn a_workflows_own_secrets_count_once_for_each_job() {
    let many: String = (0..400).fold(String::new(), |mut read, key| {
        write!(read, "${{{{ secrets.KEY_{key} }}}}").unwrap();
        read
    });
    let long = format!("${{{{ secrets.{} }}}}", "K".repeat(100_000));
    for (reads, secrets, jobs) in [(many, 400, 250), (long, 1, 83)] {
        let of = |jobs: usize| {
            let named: String = (0..jobs).fold(String::new(), |mut named, job| {
                write!(named, "job-{job}: {{}},").unwrap();
                named
            });
            read_text(&format!(
                "on: push\nenv: {{A: '{reads}'}}\njobs: {{{named}}}\n"
            ))
        };
        let workflow = of(jobs).unwrap();
        assert_eq!(workflow.jobs.len(), jobs);
        assert!(
            workflow.jobs.iter().all(|job| job.secrets.len() == secrets),
            "{jobs}"
        );
        assert_eq!(of(jobs + 1), Err(Unreadable::NoMap), "{jobs}");
    }
}

/// A text is gone over once, however many names it holds, and a secret that it names again and again is kept once.
///
/// Scenario: a job whose script is one expression of 50,000 names and the secret `KEY`, and which has that script again in ten steps by an alias; and a job whose script of nearly the longest length reads `KEY` 32,000 times.
///
/// Expected behavior:
/// - each is read, within the time that a test has, and its job is given one secret.
#[test]
fn a_text_is_gone_over_once_however_many_names_it_holds() {
    let names = "abc,".repeat(50_000);
    let again = "{run: *a},".repeat(10);
    let many = format!("    steps: [{{run: &a '${{{{ f({names}secrets.KEY) }}}}'}},{again}]\n");
    let reads = "${{secrets.KEY}}".repeat(32_000);
    let often = format!("    steps: [{{run: '{reads}'}}]\n");

    for lines in [many, often] {
        assert_eq!(
            job(&lines).unwrap().secrets,
            named(&["KEY"]),
            "{}",
            lines.get(..60).unwrap()
        );
    }
}
