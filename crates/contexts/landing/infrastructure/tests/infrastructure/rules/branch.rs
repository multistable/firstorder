// SPDX-License-Identifier: Apache-2.0
//! The default branch: its name, its older protection, its rules, and who may bypass each.

use landing_domain::guards::{
    BranchRule, Bypass, LaterPush, OlderProtection, OwnersAsked, PullRule, RuleAsks, RulesRead,
    TeamsAsked,
};
use serde_json::{Value, json};
use wiremock::ResponseTemplate;

use crate::stand_in::{answer, forge_at};

use super::{
    COMMIT, OWNERS, RULES, RULESET, asked, guarded, of_one, parameters, read, read_by, refusal,
    rule, well, with,
};

/// Returns the rules that are read where GitHub gives `answer` of them, with the questions that were asked.
async fn rules(answer: ResponseTemplate) -> (RulesRead, Vec<String>) {
    let (read, asked) = with(RULES, answer).await;
    (read.unwrap().rules, asked)
}

/// Returns the rules that are read where the one rule asks [`parameters`] of a pull request with each of `changes` made to them, a field and its value.
async fn planted(changes: &[(&str, Value)]) -> RulesRead {
    let mut parameters = parameters();
    for (field, value) in changes {
        parameters[*field] = value.clone();
    }
    let listed = json!([rule("pull_request", &parameters)]);
    rules(answer(200, &listed)).await.0
}

/// A default branch is asked for by the name that it has, whatever characters that holds.
///
/// Scenario: a repository whose default branch is `release/1.0#a b`, which GitHub gives at the path that writes each of them so.
///
/// Expected behavior:
/// - the branch is read by its name, with its rules, and nothing was asked of another.
#[tokio::test]
async fn a_default_branch_of_any_name_is_asked_for_by_it() {
    let mut answers = guarded();
    let of = json!({"default_branch": "release/1.0#a b"});
    answers.insert("", answer(200, &of));
    let branch = answers.remove("/branches/main").unwrap();
    answers.insert("/branches/release/1.0%23a%20b", branch);
    let listed = answers.remove(RULES).unwrap();
    answers.insert("/rules/branches/release/1.0%23a%20b", listed);

    let (read, asked) = read(answers).await;

    let read = read.unwrap();
    assert_eq!(read.branch.as_str(), "release/1.0#a b");
    assert_eq!(read.rules, well().rules);
    assert_eq!(
        asked.get(1..3).unwrap(),
        [
            "/branches/release/1.0%23a%20b",
            "/rules/branches/release/1.0%23a%20b?per_page=100"
        ]
    );
}

/// An older protection is none only where GitHub says so, since it shows what one asks to an administrator alone, and to everybody else no more than that the branch is protected.
///
/// Scenario: GitHub gives the default branch as not protected; as protected, with an older protection that is not enabled, with one that is, and with nothing of one; and with no word of either.
///
/// Expected behavior:
/// - the first two have none, and of each other it was not shown.
#[tokio::test]
async fn an_older_protection_is_none_only_where_github_says_so() {
    let (none, not_shown) = (OlderProtection::None, OlderProtection::NotShown);
    for (said, older) in [
        (json!({"protected": false}), none),
        (
            json!({"protected": true, "protection": {"enabled": false}}),
            none,
        ),
        (
            json!({"protected": true, "protection": {"enabled": true}}),
            not_shown,
        ),
        (json!({"protected": true}), not_shown),
        (json!({}), not_shown),
    ] {
        let mut branch = said.clone();
        branch["commit"] = json!({"sha": COMMIT});

        let (read, _) = with("/branches/main", answer(200, &branch)).await;

        assert_eq!(read.unwrap().older, older, "{said}");
    }
}

/// The account that asks may not bypass a ruleset only where GitHub says `never` of it: whatever else it says, or does not say, is not taken for that.
///
/// Scenario: GitHub says of the ruleset each of the four words that it documents, one that it does not, and none; does not show it, 403 and 404; and gives the rule with no ruleset's number.
///
/// Expected behavior:
/// - by `never` the account may not bypass it, by the three others it may, and of each of the rest it was not shown.
#[tokio::test]
async fn who_may_bypass_a_ruleset_is_known_by_githubs_word_alone() {
    let said = |word: &str| answer(200, &json!({"id": 42, "current_user_can_bypass": word}));
    for (answer, bypass) in [
        (said("never"), Bypass::Never),
        (said("always"), Bypass::May),
        (said("pull_requests_only"), Bypass::May),
        (said("exempt"), Bypass::May),
        (said("sometimes"), Bypass::NotShown),
        (answer(200, &json!({"id": 42})), Bypass::NotShown),
        (refusal(403), Bypass::NotShown),
        (refusal(404), Bypass::NotShown),
    ] {
        let (read, _) = with(RULESET, answer).await;

        let asks = RuleAsks::Pull(asked());
        let rule = BranchRule { asks, bypass };
        assert_eq!(read.unwrap().rules, RulesRead::Read(vec![rule]));
    }

    let mut unnumbered = rule("pull_request", &parameters());
    unnumbered.as_object_mut().unwrap().remove("ruleset_id");
    let (read, _) = rules(answer(200, &json!([unnumbered]))).await;
    let asks = RuleAsks::Pull(asked());
    let bypass = Bypass::NotShown;
    assert_eq!(read, RulesRead::Read(vec![BranchRule { asks, bypass }]));
}

/// Where no account asks, whether it may bypass the rules is not known, whatever GitHub says: its `never` is then said of nobody.
///
/// Scenario: a well guarded repository, whose ruleset GitHub answers with `never`, is read with no token.
///
/// Expected behavior:
/// - what the rule asks is read, and that no account asked whether it may bypass it;
/// - all else is read as by an account, and the ruleset was not asked for.
#[tokio::test]
async fn with_no_token_who_may_bypass_a_ruleset_is_not_known() {
    let (read, heard) = read_by(guarded(), forge_at).await;

    let asks = RuleAsks::Pull(asked());
    let bypass = Bypass::NoAccount;
    let mut expected = well();
    expected.rules = RulesRead::Read(vec![BranchRule { asks, bypass }]);
    assert_eq!(read, Ok(expected));
    assert!(!heard.iter().any(|asked| asked == RULESET), "{heard:?}");
}

/// What a rule asks of a pull request is read from each of its fields, apart.
///
/// Scenario: the rule is planted: for three approvals; for no owner's; with approvals that a later push leaves, with those and an approval of the last push, and with that and approvals that are taken back; and with teams: one for every file by `**/*`, and by `**`, one for one folder, one for every file but a folder, one of whom none has to approve, one for a folder beside one for every file, and GitHub's null.
///
/// Expected behavior:
/// - each changes its own part of what is read, and no other.
#[tokio::test]
async fn each_field_of_what_a_rule_asks_is_read_apart() {
    let team = |patterns: &[&str], approvals: u32| json!({"file_patterns": patterns, "minimum_approvals": approvals, "reviewer": {"id": 9, "type": "Team"}});
    let of_pull = |pull: PullRule| of_one(RuleAsks::Pull(pull));
    let left = ("dismiss_stale_reviews_on_push", json!(false));

    let three = planted(&[("required_approving_review_count", json!(3))]).await;
    let nobodys = planted(&[("require_code_owner_review", json!(false))]).await;
    let last = ("require_last_push_approval", json!(true));

    let (approvals, owners) = (3, OwnersAsked::No);
    assert_eq!(
        three,
        of_pull(PullRule {
            approvals,
            ..asked()
        })
    );
    assert_eq!(nobodys, of_pull(PullRule { owners, ..asked() }));
    for (changes, later_push) in [
        (vec![left.clone()], LaterPush::KeepsIt),
        (vec![left, last.clone()], LaterPush::AsksAnybody),
        (vec![last], LaterPush::TakesItBack),
    ] {
        let pull = PullRule {
            later_push,
            ..asked()
        };
        assert_eq!(planted(&changes).await, of_pull(pull), "{changes:?}");
    }
    for (reviews, teams) in [
        (json!([team(&["**/*"], 1)]), TeamsAsked::EveryPath),
        (json!([team(&["**"], 1)]), TeamsAsked::EveryPath),
        (json!([team(&["api/**"], 1)]), TeamsAsked::SomePaths),
        (
            json!([team(&["**/*", "!api/**"], 1)]),
            TeamsAsked::SomePaths,
        ),
        (json!([team(&["**/*"], 0)]), TeamsAsked::No),
        (
            json!([team(&["api/**"], 1), team(&["**/*"], 2)]),
            TeamsAsked::EveryPath,
        ),
        (Value::Null, TeamsAsked::No),
    ] {
        let read = planted(&[("required_reviewers", reviews.clone())]).await;
        assert_eq!(read, of_pull(PullRule { teams, ..asked() }), "{reviews}");
    }
}

/// Only what guards a branch from a change is a rule of it, and the owners file is asked for only where a rule asks for an owner.
///
/// Scenario: GitHub gives no rule; rules of other sorts alone, of which one asks for a status; a rule by which nobody may change the branch; and one that asks for a pull request and for no owner.
///
/// Expected behavior:
/// - the first two are read as no rule, and no ruleset is asked for;
/// - the third asks for nothing that a pull request could meet;
/// - for none of the four is the owners file asked for.
#[tokio::test]
async fn a_rule_that_guards_from_something_else_is_no_rule_of_a_change() {
    let other = json!([
        {"type": "non_fast_forward", "ruleset_id": 42},
        rule("required_status_checks", &json!({"required_status_checks": []})),
    ]);
    let closed = json!([{"type": "update", "ruleset_id": 42}]);
    let mut nobodys = parameters();
    nobodys["require_code_owner_review"] = json!(false);
    let nobodys = json!([rule("pull_request", &nobodys)]);
    let never = |asks: RuleAsks| BranchRule {
        asks,
        bypass: Bypass::Never,
    };
    let owners = OwnersAsked::No;
    let pull = RuleAsks::Pull(PullRule { owners, ..asked() });
    for (listed, expected) in [
        (json!([]), vec![]),
        (other, vec![]),
        (closed, vec![never(RuleAsks::Nothing)]),
        (nobodys, vec![never(pull)]),
    ] {
        let (read, asked) = rules(answer(200, &listed)).await;

        let of_rulesets = asked.iter().filter(|asked| asked.as_str() == RULESET);
        assert_eq!(of_rulesets.count(), expected.len(), "{listed}");
        assert_eq!(read, RulesRead::Read(expected), "{listed}");
        assert!(!asked.iter().any(|asked| asked.starts_with(OWNERS)));
    }
}

/// Rules that GitHub does not show, or that may not be all of them, or of which one does not read, are not read, and are never taken for no rule; what else guards the repository is read all the same.
///
/// Scenario: GitHub does not show the rules, 403 and 404; gives them in no list; gives a rule of a pull request with no count of approvals, one with a reviewer that is an integration and no team, and one with a reviewer of no sort; and gives a hundred rules, the most that it gives in one answer.
///
/// Expected behavior:
/// - of each, the rules were not read, and the workflow was.
#[tokio::test]
async fn rules_that_are_not_shown_whole_are_not_read() {
    let mut uncounted = parameters();
    let fields = uncounted.as_object_mut().unwrap();
    fields.remove("required_approving_review_count").unwrap();
    let uncounted = json!([rule("pull_request", &uncounted)]);
    let reviewed = |reviewer: &Value| {
        let mut review = json!({"file_patterns": ["**/*"], "minimum_approvals": 1});
        if !reviewer.is_null() {
            review["reviewer"] = reviewer.clone();
        }
        let mut reviewed = parameters();
        reviewed["required_reviewers"] = json!([review]);
        answer(200, &json!([rule("pull_request", &reviewed)]))
    };
    let full = json!(vec![json!({"type": "deletion", "ruleset_id": 42}); 100]);
    for answer in [
        refusal(403),
        refusal(404),
        answer(200, &json!({"rules": []})),
        answer(200, &uncounted),
        reviewed(&json!({"id": 9, "type": "Integration"})),
        reviewed(&Value::Null),
        answer(200, &full),
    ] {
        let (read, _) = with(RULES, answer).await;

        let read = read.unwrap();
        assert_eq!(read.rules, RulesRead::NotRead);
        assert_eq!(read.workflows, well().workflows);
    }
}
