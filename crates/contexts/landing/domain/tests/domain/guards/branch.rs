// SPDX-License-Identifier: Apache-2.0
//! Law 37, of a default branch: each thing that is told of it, in the case that gives it and in the nearest one that does not, whole.

use firstorder_landing_domain::guards::{
    BranchRule, Bypass, GuardsRead, LaterPush, OlderProtection, OwnersAsked, OwnersFile, PullRule,
    RuleAsks, RulesRead, TeamsAsked, guard_lines,
};
use firstorder_landing_domain::workflows::Workflows;
use wire::LineLevel;
use wire::landing::{BranchName, GuardLine};

/// What a pull request has to meet where nothing is asked of it.
const PULL: PullRule = PullRule {
    approvals: 0,
    owners: OwnersAsked::No,
    teams: TeamsAsked::No,
    later_push: LaterPush::TakesItBack,
};

/// Returns a rule that asks for a pull request that meets `pull`, which the account that asked may not bypass.
fn rule(pull: PullRule) -> BranchRule {
    BranchRule {
        asks: RuleAsks::Pull(pull),
        bypass: Bypass::Never,
    }
}

/// Returns a rule that asks for an approval of an owner of the code, whose file says `file`.
fn owned(file: OwnersFile) -> BranchRule {
    rule(PullRule {
        owners: OwnersAsked::Yes(file),
        ..PULL
    })
}

/// Returns a rule that asks for a named team's approval, as `teams` says.
fn of_teams(teams: TeamsAsked) -> BranchRule {
    rule(PullRule { teams, ..PULL })
}

/// Returns a rule that asks for `approvals` approvals, whoever gives them.
fn counted(approvals: u32) -> BranchRule {
    rule(PullRule { approvals, ..PULL })
}

/// Returns a rule that has nobody change the branch.
fn closed() -> BranchRule {
    BranchRule {
        asks: RuleAsks::Nothing,
        bypass: Bypass::Never,
    }
}

/// Returns `rule`, whose approvals still count after a later push.
fn kept(rule: &BranchRule) -> BranchRule {
    after(rule, LaterPush::KeepsIt)
}

/// Returns `rule`, of which `later_push` says what becomes of an approval after a later push.
fn after(rule: &BranchRule, later_push: LaterPush) -> BranchRule {
    let asks = match &rule.asks {
        RuleAsks::Nothing => RuleAsks::Nothing,
        RuleAsks::Pull(pull) => RuleAsks::Pull(PullRule {
            later_push,
            ..pull.clone()
        }),
    };
    let bypass = rule.bypass;
    BranchRule { asks, bypass }
}

/// Returns `rule`, of which `bypass` says whether the account that asked may bypass it.
fn bypassed(rule: &BranchRule, bypass: Bypass) -> BranchRule {
    BranchRule {
        bypass,
        ..rule.clone()
    }
}

/// Returns what is told of the branch `main` of `acme/core` whose rules are `rules` and whose older protection is `older`. Its repository has no workflow, and the line that says so is left off.
fn told_of(rules: RulesRead, older: OlderProtection) -> Vec<GuardLine> {
    let read = GuardsRead {
        branch: "main".parse().unwrap(),
        commit: "1a2b3c4d5e6f1a2b3c4d5e6f1a2b3c4d5e6f1a2b".parse().unwrap(),
        rules,
        older,
        workflows: Workflows::Read(Vec::new()),
    };
    let repository = "acme/core".parse().unwrap();
    let mut told = guard_lines(&repository, &read, &BranchName::of_a_card());
    let last = told.pop().unwrap();
    assert!(last.says.contains("has no workflow"), "{last:?}");
    told
}

/// Returns what is told of the branch whose rules are `rules`, which has no older protection.
fn told(rules: &[BranchRule]) -> Vec<GuardLine> {
    told_of(RulesRead::Read(rules.to_vec()), OlderProtection::None)
}

/// Returns the line at `level` that says `says`, and how it is mended, `mend`.
fn line(level: LineLevel, says: &str, mend: &str) -> GuardLine {
    GuardLine {
        level,
        says: says.to_owned(),
        mend: Some(mend.to_owned()),
    }
}

/// Returns the line that says that all is well, `says`.
fn well(says: &str) -> GuardLine {
    GuardLine {
        level: LineLevel::Ok,
        says: says.to_owned(),
        mend: None,
    }
}

/// Returns the line of an approval that still counts after a later push.
fn kept_line() -> GuardLine {
    line(
        LineLevel::Warn,
        "An approval in `acme/core` still counts after a later push. An agent can add code to a pull request that was approved, and it can be merged though whoever approved it never saw that code.",
        "In the ruleset that asks for approvals, have GitHub dismiss them when new commits are pushed.",
    )
}

/// Returns the line of a count of approvals that names nobody.
fn count_line() -> GuardLine {
    line(
        LineLevel::Warn,
        "The main branch of `acme/core` is guarded by a count of approvals alone. firstorder's app can approve a pull request that somebody else opened, and an agent that writes code holds that right while it works.",
        "Ask for a code owner's approval, or a named team's.",
    )
}

/// Returns the line of a branch that a code owner guards.
fn owner_line() -> GuardLine {
    well(
        "`main` of `acme/core` takes changes by pull request alone, each approved by a code owner, and the account that asked cannot bypass its rules.",
    )
}

/// One line says what a default branch asks of a change, the first of them that lets an agent change it with nobody asked, and that it is well only where somebody named has to approve every change.
///
/// Scenario: a branch with no rule; one that asks for a pull request and nobody's approval; one that asks for a code owner's where there is no owners file, where the file leaves some paths without an owner and where it leaves none; one that asks for a named team's for some paths and for every one; one that asks for one approval of whoever it is; and one that nobody may change. Every approval is taken back at a later push, and the account that asked may bypass no rule.
///
/// Expected behavior:
/// - each is told by the one line below, whole, those that are well at `ok` and with nothing to mend, and each other a warning.
#[test]
fn what_a_branch_asks_of_a_change_is_told_in_one_line() {
    let warn = |says: &str, mend: &str| line(LineLevel::Warn, says, mend);
    let owners = ".github/CODEOWNERS".parse().unwrap();
    for (rules, said) in [
        (
            vec![],
            warn(
                "An agent that writes code can push straight to `main` of `acme/core`: no rule asks for a pull request. Nobody sees the change before it is part of the branch.",
                "In a ruleset of the branch, ask for a pull request, and for a code owner's approval, or a named team's.",
            ),
        ),
        (
            vec![rule(PULL)],
            warn(
                "An agent can open a pull request in `acme/core` and merge it by itself: no rule of `main` asks for anybody's approval.",
                "Ask for a code owner's approval, or a named team's.",
            ),
        ),
        (
            vec![owned(OwnersFile::Missing)],
            warn(
                "`main` of `acme/core` asks for a code owner's approval, and the repository has no file that names one. A change can be merged with no owner asked.",
                "Write the file `.github/CODEOWNERS`, and give every path an owner in its first line: `*`, and then who owns it.",
            ),
        ),
        (
            vec![owned(OwnersFile::SomePaths(owners))],
            warn(
                "`main` of `acme/core` asks for a code owner's approval, and `.github/CODEOWNERS` does not plainly name an owner for every path. A change to a path that it leaves out can be merged with no owner asked.",
                "Give every path an owner in the file's first line: `*`, and then who owns it; and leave no later line without one. Write each owner as `@name`, `@organisation/team` or an address of mail, parted by spaces alone: GitHub passes over a line of any other form.",
            ),
        ),
        (vec![owned(OwnersFile::EveryPath)], owner_line()),
        (
            vec![of_teams(TeamsAsked::SomePaths)],
            warn(
                "`main` of `acme/core` asks for a named team's approval of some paths, and not plainly of every one. A change to the others can be merged with nobody of that team asked.",
                "Ask for the team's approval of `**/*`, or for a code owner's approval too.",
            ),
        ),
        (
            vec![of_teams(TeamsAsked::EveryPath)],
            well(
                "`main` of `acme/core` takes changes by pull request alone, each approved by a named team, and the account that asked cannot bypass its rules.",
            ),
        ),
        (vec![counted(1)], count_line()),
        (
            vec![closed()],
            well(
                "`main` of `acme/core` takes a change only from those who may bypass its rules, and the account that asked may not.",
            ),
        ),
    ] {
        assert_eq!(told(&rules), [said], "{rules:?}");
    }
}

/// The rules of a branch are judged together, since a change has to meet each of them, whichever comes first.
///
/// Scenario: a branch whose two rules ask, the one for three approvals of whoever it is, and the other for nobody's, for a code owner's and for a named team's, each for every path; and one of whose two rules asks for nobody's approval and the other lets nobody change it; each either way round.
///
/// Expected behavior:
/// - with nobody's, a count alone is warned of;
/// - with a code owner's or a team's, all is well, and so it is where nobody may change the branch.
#[test]
fn a_branchs_rules_are_judged_together() {
    let team = "`main` of `acme/core` takes changes by pull request alone, each approved by a named team, and the account that asked cannot bypass its rules.";
    let nobody = "`main` of `acme/core` takes a change only from those who may bypass its rules, and the account that asked may not.";
    for (one, other, said) in [
        (counted(3), rule(PULL), count_line()),
        (counted(3), owned(OwnersFile::EveryPath), owner_line()),
        (counted(3), of_teams(TeamsAsked::EveryPath), well(team)),
        (rule(PULL), closed(), well(nobody)),
    ] {
        for rules in [[one.clone(), other.clone()], [other, one]] {
            assert_eq!(told(&rules), std::slice::from_ref(&said), "{rules:?}");
        }
    }
}

/// An approval that still counts after a later push is warned of beside what the branch asks, where there is one to count and no rule takes it back.
///
/// Scenario: a branch whose approvals are kept, that asks for one of whoever it is, for a code owner's of every path, for a team's of every path, for nobody's, and for a code owner's where no file names one; one whose first rule keeps them and whose second takes them back; and one that nobody may change, beside a rule that keeps them.
///
/// Expected behavior:
/// - the count is warned of, and then that its approval still counts;
/// - of the owner's and of the team's, that they still count is the one line, and nothing is told as well;
/// - of the others, nothing is said of a later push.
#[test]
fn an_approval_that_a_later_push_leaves_standing_is_warned_of() {
    let every = owned(OwnersFile::EveryPath);
    let team = of_teams(TeamsAsked::EveryPath);

    assert_eq!(told(&[kept(&counted(1))]), [count_line(), kept_line()]);
    assert_eq!(told(&[kept(&every)]), [kept_line()]);
    assert_eq!(told(&[kept(&team)]), [kept_line()]);
    for rules in [
        vec![kept(&rule(PULL))],
        vec![kept(&owned(OwnersFile::Missing))],
        vec![kept(&every), every],
        vec![closed(), kept(&counted(1))],
    ] {
        let told = told(&rules);
        assert!(!told.contains(&kept_line()), "{rules:?}: {told:?}");
        assert_eq!(told.len(), 1, "{rules:?}: {told:?}");
    }
}

/// An approval of the last push is no owner's and no team's, since whoever did not push it may give it: so it takes the place of an approval that is taken back only where nobody is named.
///
/// Scenario: a branch whose approvals still count and whose last push somebody has to approve, that asks for a code owner's approval of every path, for a team's of every path, and for one of whoever it is; the first, where a second rule takes approvals back; and one of two rules, of which the one asks for an owner's and keeps it, and the other for a count and an approval of the last push.
///
/// Expected behavior:
/// - of the owner's and of the team's, that they still count is the one line, and nothing is told as well;
/// - of the count, no more is told than that it names nobody;
/// - where approvals are taken back too, all is well;
/// - of the two rules, that the owner's still counts is the one line.
#[test]
fn an_approval_of_the_last_push_is_not_an_owners() {
    let last = |rule: &BranchRule| after(rule, LaterPush::AsksAnybody);
    let every = owned(OwnersFile::EveryPath);
    let team = of_teams(TeamsAsked::EveryPath);

    for (rules, said) in [
        (vec![last(&every)], kept_line()),
        (vec![last(&team)], kept_line()),
        (vec![last(&counted(1))], count_line()),
        (vec![last(&every), rule(PULL)], owner_line()),
        (vec![kept(&every), last(&counted(1))], kept_line()),
    ] {
        assert_eq!(told(&rules), [said], "{rules:?}");
    }
}

/// That the account that asked may bypass a rule is warned of, and that it was not shown, or that no account asked, is said as not known: none of them is taken for an account that may not.
///
/// Scenario: a branch whose code owner approves every path, by two rules of which the account may bypass neither, one and the other not shown, and none and one not shown, whichever comes first, and of which no account asked; and a branch that asks for a count alone and whose rule it may bypass.
///
/// Expected behavior:
/// - where it may bypass neither, all is well;
/// - where it may bypass one, that is the one line, a warning, whatever the other is;
/// - where one was not shown, and where no account asked, that is the one line, each its own, at `not_known`;
/// - beside a count, both are told.
#[test]
fn who_may_bypass_the_rules_is_never_taken_for_nobody() {
    let own = owned(OwnersFile::EveryPath);
    let may = line(
        LineLevel::Warn,
        "The account that asked may bypass rules of `main` of `acme/core`. Where that account is firstorder's app, those rules hold no agent back.",
        "Look at who may bypass each ruleset of the branch, and take firstorder's app, and each role that it has, off that list.",
    );
    let not_shown = line(
        LineLevel::NotKnown,
        "Who may bypass the rules of `main` of `acme/core` is not known: it could not be read. This is no sign that all is well.",
        "Look at who may bypass each ruleset of the branch: firstorder's app must not be among them.",
    );
    let no_account = line(
        LineLevel::NotKnown,
        "Who may bypass the rules of `main` of `acme/core` is not known: the command asked with no token, so GitHub answered for no account. This is no sign that all is well.",
        "Look at who may bypass each ruleset of the branch: firstorder's app must not be among them. Or set `FIRSTORDER_FORGE_TOKEN` to a token of firstorder's app, and ask again.",
    );
    for (one, other, said) in [
        (Bypass::Never, Bypass::Never, owner_line()),
        (Bypass::NoAccount, Bypass::NoAccount, no_account),
        (Bypass::May, Bypass::NotShown, may.clone()),
        (Bypass::May, Bypass::Never, may.clone()),
        (Bypass::Never, Bypass::NotShown, not_shown),
    ] {
        for (one, other) in [(one, other), (other, one)] {
            let rules = [bypassed(&own, one), bypassed(&own, other)];
            assert_eq!(told(&rules), std::slice::from_ref(&said), "{rules:?}");
        }
    }

    assert_eq!(
        told(&[bypassed(&counted(1), Bypass::May)]),
        [count_line(), may]
    );
}

/// What the rules do not ask is never told as absent where an older protection may ask it, which the forge shows to an administrator alone; and what they do ask stays told.
///
/// Scenario: a branch that may have an older protection, with no rule, with a count alone, with a code owner's approval that a later push leaves standing, and with one that it does not; and then the first, of which the forge says that it has none.
///
/// Expected behavior:
/// - each of the first three is told by one line, at `not_known`, and nothing of it is warned of;
/// - the fourth is well, since what the older one adds takes nothing from it;
/// - the last is warned of, since anybody can push to it.
#[test]
fn a_rule_that_only_an_administrator_sees_is_not_told_as_absent() {
    let own = owned(OwnersFile::EveryPath);
    let not_shown = line(
        LineLevel::NotKnown,
        "What guards `main` of `acme/core` is not known: it may have an older branch protection, which GitHub shows to an administrator alone, and which this command does not ask for. This is no sign that all is well.",
        "Look at the branch protection in the repository's settings, or ask the same in a ruleset, which GitHub shows.",
    );
    let older =
        |rules: &[BranchRule]| told_of(RulesRead::Read(rules.to_vec()), OlderProtection::NotShown);

    for rules in [vec![], vec![counted(1)], vec![kept(&own)]] {
        assert_eq!(older(&rules), std::slice::from_ref(&not_shown), "{rules:?}");
    }
    assert_eq!(older(&[own]), [owner_line()]);
    assert_eq!(told(&[])[0].level, LineLevel::Warn);
}

/// Rules that the forge did not show, and an owners file that it did not show, are each said as not known, and never as a branch that is well or that asks nothing.
///
/// Scenario: a branch whose rules were not read, with no older protection; and one that asks for a code owner's approval whose file was not read, and whose approvals still count.
///
/// Expected behavior:
/// - each is told by its line, at `not_known`; and of the second it is warned beside it that an approval still counts, which its rule says.
#[test]
fn what_the_forge_did_not_show_of_a_branch_is_told_as_not_known() {
    let rules = line(
        LineLevel::NotKnown,
        "What the rules of `main` of `acme/core` ask is not known: they could not be read. This is no sign that all is well.",
        "Look at the rulesets of the repository and of its organisation: one of them must ask for a pull request, and for a code owner's approval, or a named team's.",
    );
    let owners = line(
        LineLevel::NotKnown,
        "Whose approval `main` of `acme/core` asks for is not known: it asks for a code owner's, and the file that names them could not be read. This is no sign that all is well.",
        "Look at the file `CODEOWNERS`, in `.github`, at the repository's root or in `docs`: it must give every path an owner.",
    );

    assert_eq!(told_of(RulesRead::NotRead, OlderProtection::None), [rules]);
    assert_eq!(
        told(&[kept(&owned(OwnersFile::NotRead))]),
        [owners, kept_line()]
    );
}
