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

/// A file is read up to each of its bounds, and one that passes a bound by one is not.
///
/// Scenario: a file of 524,288 bytes, one of 100,000 values, one of 8,388,608 bytes of text, most of them by an alias that repeats a text of 65,536 letters 126 times, and one of 64 maps and lists one inside another; and each again with one more.
///
/// Expected behavior:
/// - each at its bound is read;
/// - the longer one is refused for its length, and each of the others as no map within the program's limits.
#[test]
fn a_file_is_read_up_to_each_bound_and_no_further() {
    let long = |bytes: usize| {
        let opens = format!("{}#", with("{}"));
        format!("{opens}{}", "x".repeat(bytes - opens.len()))
    };
    // Beside the names: the file's map, `on`, `push`, `env`, its list, `jobs`, their map, `test` and its map.
    let values = |values: usize| with(&format!("[{}]", "a,".repeat(values - 9)));
    // Beside the letters: `on`, `push`, `env`, `a`, `b`, `c`, `jobs` and `test`.
    let text = |bytes: usize| {
        with(&format!(
            "{{a: &a {}, b: [{}], c: {}}}",
            "x".repeat(65_536),
            "*a,".repeat(126),
            "x".repeat(bytes - 127 * 65_536 - 20)
        ))
    };
    // Beside the lists: the file's map.
    let deep = |deep: usize| with(&format!("{}{}", "[".repeat(deep - 1), "]".repeat(deep - 1)));

    for (at, over, why) in [
        (long(524_288), long(524_289), Unreadable::TooLong),
        (values(100_000), values(100_001), Unreadable::NoMap),
        (text(8_388_608), text(8_388_609), Unreadable::NoMap),
        (deep(64), deep(65), Unreadable::NoMap),
    ] {
        assert!(read_text(&at).is_ok(), "{why:?}, {} bytes", at.len());
        assert_eq!(read_text(&over), Err(why), "{} bytes", over.len());
    }
}

/// What a file says once and has read many times counts each time.
///
/// Scenario: a file of nine lists, each but the first of nine aliases of the one before; one whose map holds itself; one that goes deeper than the bound by an alias alone; one whose list of 30,000 names stands inside ten anchors, and the same with 29,900 names; one that lists 100,000 brackets, and one that lists as many dashes, one inside another.
///
/// Expected behavior:
/// - the one with 29,900 names is read;
/// - each of the others is refused as no map within the program's limits.
#[test]
fn what_an_alias_repeats_counts_each_time() {
    let mut lists = String::from("{l0: &l0 [x],");
    for level in 1..9 {
        let before = format!("*l{},", level - 1).repeat(9);
        write!(lists, "l{level}: &l{level} [{before}],").unwrap();
    }
    lists.push('}');
    let half = format!("{}x{}", "[".repeat(40), "]".repeat(40));
    let deeper = format!(
        "{{a: &a {half}, b: {}*a{}}}",
        "[".repeat(40),
        "]".repeat(40)
    );
    let kept = |names: usize| {
        let mut anchors = String::new();
        for level in 0..10 {
            write!(anchors, "&a{level} [").unwrap();
        }
        with(&format!(
            "{anchors}{}{}",
            "x,".repeat(names),
            "]".repeat(10)
        ))
    };

    assert!(read_text(&kept(29_900)).is_ok());
    for text in [
        with(&lists),
        with("&a {b: *a}"),
        with(&deeper),
        kept(30_000),
        with(&"[".repeat(100_000)),
        with(&format!("\n  {}x", "- ".repeat(100_000))),
    ] {
        assert_eq!(
            read_text(&text),
            Err(Unreadable::NoMap),
            "{}",
            text.get(..60).unwrap()
        );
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
        assert!(workflow.jobs.iter().all(|job| job.secrets.len() == secrets));
        assert_eq!(of(jobs + 1), Err(Unreadable::NoMap), "{jobs}");
    }
}

/// A text is gone over once, however many names it holds, and a secret that it names again and again is kept once.
///
/// Scenario: a job whose script is one expression of 50,000 names and the secret `KEY`, and which has that script again in 20 steps by an alias; and a job whose script of nearly the longest length reads `KEY` 32,000 times.
///
/// Expected behavior:
/// - each is read, within the time that a test has, and its job is given one secret.
#[test]
fn a_text_is_gone_over_once_however_many_names_it_holds() {
    let names = "abc,".repeat(50_000);
    let again = "{run: *a},".repeat(20);
    let many = format!("    steps: [{{run: &a '${{{{ f({names}secrets.KEY) }}}}'}},{again}]\n");
    let reads = "${{secrets.KEY}}".repeat(32_000);
    let often = format!("    steps: [{{run: '{reads}'}}]\n");

    for lines in [many, often] {
        assert_eq!(job(&lines).unwrap().secrets, named(&["KEY"]));
    }
}
