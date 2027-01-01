// SPDX-License-Identifier: Apache-2.0
//! The answer of `ci-ok`: the run is green only where the plan succeeded and every job that it owes succeeded. A job that was skipped, cancelled, ran out of time or is missing is no success, and a job that it did not owe may only be skipped or succeed. A list of owed jobs that lacks the one that every run owes is a plan that was lost, and is never green; nor is one that names one of the two jobs that run tests and leaves out the other, whose tests the run owes: that job is skipped, and its tests run nowhere.

use serde::Deserialize;

use super::plan;
use crate::finding::Finding;

/// The rule of every finding.
const RULE: &str = "CI-001";

/// The jobs that answer for themselves, and that no plan names.
const PLAN: &str = "plan";

/// The job that every run owes, so a list without it is no plan.
const VERIFY: &str = "verify";

/// The job that this answers for, which is still running as it reads the list.
const OWN: &str = "ci-ok";

/// The list of the run's jobs, as GitHub's API gives it.
#[derive(Deserialize)]
struct Listed {
    /// Each job.
    jobs: Vec<Job>,
}

/// One job of the run.
#[derive(Deserialize)]
struct Job {
    /// Its name, as the workflow gives it.
    name: String,
    /// How it ended, or none for a job that has not.
    conclusion: Option<String>,
}

/// Returns a finding for each job that keeps the run from green, given the jobs it is `due` with the `members` whose tests it owes, the run's `listed` jobs, and the workflow's text, for the lines. A list `due` that does not name `verify` is no plan but one that was lost on its way: that is the one finding, at the job `plan`, and no job is judged by such a list. A job that `due` leaves out, though one of `members` owes it ([`plan::left_out`]), is a finding however it ended.
pub(crate) fn judge(
    (due, members): (&str, &str),
    listed: &str,
    workflow: &str,
) -> Result<Vec<Finding>, String> {
    let Listed { jobs } = serde_json::from_str(listed)
        .map_err(|error| format!("the list of jobs cannot be read: {error}"))?;
    let due: Vec<&str> = due
        .trim_start_matches("due=")
        .split_whitespace()
        .chain([PLAN])
        .collect();
    if !due.contains(&VERIFY) {
        let what = format!(
            "The list of the jobs that the run owes does not name `{VERIFY}`, which every run owes: the plan was lost on its way from the job `{PLAN}`, so nothing says what this run had to pass."
        );
        return Ok(vec![Finding {
            fix: "Run every job of the workflow again, and not the failed ones alone: the log of the job `plan` shows the plan that it gave."
                .to_owned(),
            ..finding(PLAN, workflow, &what)
        }]);
    }
    let mut found = Vec::new();
    for name in plan::left_out(&due, members) {
        let what = format!(
            "The run owes the tests of `{members}`, part of which the job `{name}` runs, and the list of the jobs that it owes names the other job of tests and not this one: so nothing says that those tests ran."
        );
        found.push(Finding {
            fix: "Run every job of the workflow again, and not the failed ones alone; where the job `plan` prints the same list, correct what plans it, `tools/xtask/src/ci/plan.rs`."
                .to_owned(),
            ..finding(name, workflow, &what)
        });
    }
    for name in &due {
        let ended = jobs
            .iter()
            .find(|job| job.name == *name)
            .map(|job| job.conclusion.as_deref());
        let what = match ended {
            Some(Some("success")) => continue,
            Some(Some(other)) => format!("The job `{name}`, which the run owes, ended `{other}`."),
            Some(None) => format!("The job `{name}`, which the run owes, has not ended."),
            None => format!("The job `{name}`, which the run owes, is not in the run."),
        };
        found.push(finding(name, workflow, &what));
    }
    for job in jobs
        .iter()
        .filter(|job| job.name != OWN && !due.contains(&job.name.as_str()))
    {
        if let Some(other) = job
            .conclusion
            .as_deref()
            .filter(|ended| !["success", "skipped"].contains(ended))
        {
            let what = format!(
                "The job `{}`, which the run does not owe, ended `{other}`.",
                job.name
            );
            found.push(finding(&job.name, workflow, &what));
        }
    }
    Ok(found)
}

/// Returns the finding about the job `name`, at the line of the workflow that opens it.
fn finding(name: &str, workflow: &str, what: &str) -> Finding {
    let opens = format!("  {name}:");
    let at = workflow.lines().position(|line| line == opens).unwrap_or(0);
    Finding {
        path: super::WORKFLOW.to_owned(),
        line: u32::try_from(at + 1).unwrap_or(1),
        rule: RULE.to_owned(),
        message: what.to_owned(),
        fix:
            "Open that job of the run: its log says what failed. Run it again where it was cut off."
                .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::judge;

    /// The jobs of a workflow that runs a pull request's tests in two jobs beside `verify`.
    const TWO: &str = "jobs:\n  plan:\n  verify:\n  tests:\n  other-tests:\n  ci-ok:\n";

    /// A job of tests that the plan left out is refused, though it was skipped, as each job that is not owed may be.
    ///
    /// Scenario: a run owes the tests of `crates` and of `tools`, and its list of jobs names `tests` and not `other-tests`, and then the other way about; the job that the list names succeeded, and the other was skipped. Then the list names both, and both succeeded; then it names `tests` alone, where the run owes the tests of `crates` alone; and then it names neither, as on `main`, where `verify` runs the tests.
    ///
    /// Expected behavior:
    /// - each of the first two has one finding, at the line of the job that the list leaves out, which names that job;
    /// - the last three are green.
    #[test]
    fn a_job_of_tests_that_the_plan_left_out_is_refused() {
        let run = |due: &str, members: &str| {
            let ended = |job: &str| {
                let owed = due.split(' ').any(|one| one == job);
                let ended = if owed { "success" } else { "skipped" };
                format!(r#"{{"name": "{job}", "conclusion": "{ended}"}}"#)
            };
            let jobs = ["verify", "tests", "other-tests"].map(ended).join(", ");
            let listed =
                format!(r#"{{"jobs": [{{"name": "plan", "conclusion": "success"}}, {jobs}]}}"#);
            judge((due, members), &listed, TWO).unwrap()
        };

        for (due, line, left_out) in [
            ("verify tests", 5, "the job `other-tests` runs"),
            ("verify other-tests", 4, "the job `tests` runs"),
        ] {
            let found = run(due, "crates tools");
            assert_eq!(found.len(), 1, "{due}");
            assert_eq!((found[0].line, found[0].rule.as_str()), (line, "CI-001"));
            assert!(found[0].message.contains(left_out), "{}", found[0].message);
        }
        for (due, members) in [
            ("verify tests other-tests", "crates tools"),
            ("verify tests", "crates"),
            ("verify", "crates tools"),
        ] {
            assert!(run(due, members).is_empty(), "{due}");
        }
    }

    /// The jobs of a workflow that runs the program's own job beside `verify`.
    const WORKFLOW: &str = "jobs:\n  plan:\n  verify:\n  program:\n  ci-ok:\n";

    /// Returns the run's list of jobs: `plan` and `verify` succeeded, and `program` ended as `program` says, or is not in the run.
    fn listed(program: Option<&str>) -> String {
        let mut jobs = vec![
            r#"{"name": "plan", "conclusion": "success"}"#.to_owned(),
            r#"{"name": "verify", "conclusion": "success"}"#.to_owned(),
        ];
        jobs.extend(
            program.map(|ended| format!(r#"{{"name": "program", "conclusion": {ended}}}"#)),
        );
        format!(r#"{{"jobs": [{}]}}"#, jobs.join(", "))
    }

    /// The program's own job is owed beside `verify`, and is summed as `verify` is.
    ///
    /// Scenario: a run that owes `verify` and `program`; in one, both succeed; in others, `program` is skipped, fails, or is not in the run, while `verify` succeeds.
    ///
    /// Expected behavior:
    /// - the first is green;
    /// - each other is not, with one finding at the line of `program` that says how it ended.
    #[test]
    fn the_program_s_job_is_summed_as_verify_is() {
        let due = "due=verify program";

        assert!(
            judge((due, ""), &listed(Some(r#""success""#)), WORKFLOW)
                .unwrap()
                .is_empty()
        );
        for (program, word) in [
            (Some(r#""skipped""#), "`skipped`"),
            (Some(r#""failure""#), "`failure`"),
            (None, "is not in the run"),
        ] {
            let found = judge((due, ""), &listed(program), WORKFLOW).unwrap();
            assert_eq!(found.len(), 1, "{program:?}");
            assert_eq!((found[0].line, found[0].rule.as_str()), (4, "CI-001"));
            assert!(found[0].message.contains(word), "{}", found[0].message);
        }
    }

    /// A list of owed jobs that does not name `verify` is a plan that was lost, and never a run that owed less.
    ///
    /// Scenario: the list is empty, then holds its key alone, then names `program` alone; `verify` succeeded beside `program`, and then both were skipped, as they are where the plan came through empty.
    ///
    /// Expected behavior:
    /// - no run is green: each has one finding, at the line of `plan`, that says that the plan was lost, and none that says that a job failed.
    #[test]
    fn a_list_without_verify_is_a_plan_that_was_lost() {
        let ran = listed(Some(r#""success""#));
        let skipped = r#"{"jobs": [{"name": "plan", "conclusion": "success"}, {"name": "verify", "conclusion": "skipped"}, {"name": "program", "conclusion": "skipped"}]}"#;
        for due in ["", "due=", "due=program"] {
            for jobs in [ran.as_str(), skipped] {
                let found = judge((due, ""), jobs, WORKFLOW).unwrap();
                assert_eq!(found.len(), 1, "{due:?}");
                assert_eq!((found[0].line, found[0].rule.as_str()), (2, "CI-001"));
                assert!(
                    found[0].message.contains("the plan was lost on its way"),
                    "{}",
                    found[0].message
                );
            }
        }
    }
}
