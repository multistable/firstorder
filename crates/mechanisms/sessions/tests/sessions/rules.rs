// SPDX-License-Identifier: Apache-2.0
//! The rules (of redaction): each of the binary's rules blanks a credential of its form and passes over a near miss, and the set's digest moves with any change to it.
//!
//! Every credential here is made up for a test: it is put together from parts while the test runs, of the letters `MadeUpForATest`, so that no file holds one that a scan for secrets would take for real.

use firstorder_sessions::{Rule, Rules, Unreadable};

/// Returns `count` letters of `MadeUpForATest`, over and over.
fn made_up(count: usize) -> String {
    "MadeUpForATest".chars().cycle().take(count).collect()
}

/// Returns `count` capitals of `MADEUPFORATEST`, over and over.
fn made_up_capitals(count: usize) -> String {
    made_up(count).to_uppercase()
}

/// Each rule of the binary by its name, with a made-up credential of its form and a near miss, which falls short of the form by a character or a part.
fn planted() -> Vec<(&'static str, String, String)> {
    let key = |opening: [&str; 2], count: usize| {
        format!("{}{}{}", opening[0], opening[1], made_up(count))
    };
    let pem = |end: &str| format!("{}PRIVATE KEY-----\n{}\n{end}", "-----BEGIN ", made_up(64));
    let jwt = |signature: usize| {
        let (header, claims) = (made_up(12), made_up(20));
        format!(
            "{0}{header}.{0}{claims}.{1}",
            "ey".to_owned() + "J",
            made_up(signature)
        )
    };
    vec![
        (
            "firstorder-token",
            key(["fo_", "laptop_"], 43),
            key(["fo_", "laptop_"], 42),
        ),
        ("github-token", key(["gh", "p_"], 36), key(["gh", "p_"], 35)),
        (
            "github-fine-grained-token",
            key(["github", "_pat_"], 82),
            key(["github", "_pat_"], 81),
        ),
        (
            "aws-access-key-id",
            format!("{}{}", "AK".to_owned() + "IA", made_up_capitals(16)),
            format!("{}{}", "AK".to_owned() + "IA", made_up_capitals(15)),
        ),
        (
            "anthropic-key",
            key(["sk-ant-", "api03-"], 32),
            key(["sk-ant-", "api03-"], 31),
        ),
        (
            "openai-key",
            key(["sk-", "proj-"], 32),
            key(["sk-", "proj-"], 31),
        ),
        ("slack-token", key(["xo", "xb-"], 10), key(["xo", "xb-"], 9)),
        (
            "slack-webhook",
            key(["https://hooks.", "slack.com/services/"], 20),
            key(["https://hooks.", "slack.com/services/"], 19),
        ),
        (
            "linear-key",
            key(["lin_", "api_"], 32),
            key(["lin_", "api_"], 31),
        ),
        (
            "sentry-token",
            key(["sntry", "s_"], 32),
            key(["sntry", "s_"], 31),
        ),
        (
            "google-api-key",
            key(["AI", "za"], 35),
            key(["AI", "za"], 34),
        ),
        (
            "stripe-key",
            key(["sk_", "live_"], 24),
            key(["sk_", "live_"], 23),
        ),
        ("npm-token", key(["np", "m_"], 36), key(["np", "m_"], 35)),
        ("pypi-token", key(["py", "pi-"], 50), key(["py", "pi-"], 49)),
        ("jwt", jwt(16), jwt(15)),
        (
            "private-key",
            pem(&format!("{}PRIVATE KEY-----", "-----END ")),
            pem(""),
        ),
    ]
}

/// Every rule of the binary is planted here, in the binary's order.
///
/// Scenario: the names of [`planted`], beside the names of [`Rules::BINARY`].
///
/// Expected behavior:
/// - they are the same names, in the same order, so that a rule added to the binary owes a planted credential and a near miss.
#[test]
fn every_rule_of_the_binary_is_planted() {
    let names: Vec<&str> = planted().into_iter().map(|(name, _, _)| name).collect();
    let binary: Vec<&str> = Rules::BINARY.iter().map(Rule::name).collect();

    assert_eq!(names, binary);
}

/// Each rule of the binary blanks a credential of its form, and says its name.
///
/// Scenario: for each rule, a made-up credential between two words.
///
/// Expected behavior:
/// - the credential becomes `[redacted:` and the rule's name and `]`, and the words stay.
#[test]
fn each_rule_blanks_a_credential_of_its_form() {
    let rules = Rules::binary();

    for (name, credential, _) in planted() {
        let text = format!("before {credential} after");
        let expected = format!("before [redacted:{name}] after");
        assert_eq!(rules.redact(&text), expected, "{name}");
    }
}

/// No rule of the binary blanks a near miss.
///
/// Scenario: for each rule, a text that falls short of its form by a character or a part.
///
/// Expected behavior:
/// - the text stays as it was.
#[test]
fn no_rule_blanks_a_near_miss() {
    let rules = Rules::binary();

    for (name, _, near) in planted() {
        let text = format!("before {near} after");
        assert_eq!(rules.redact(&text), text, "{name}");
    }
}

/// Every match is blanked, and a text with none is given back as it is.
///
/// Scenario: a text that holds two credentials of two rules, and a text that holds none.
///
/// Expected behavior:
/// - each credential is blanked by its own rule;
/// - the text with none is the same text.
#[test]
fn every_match_is_blanked() {
    let rules = Rules::binary();
    let github = format!("{}{}", "gh".to_owned() + "p_", made_up(36));
    let npm = format!("{}{}", "np".to_owned() + "m_", made_up(36));

    let text = format!("{github} and {npm}, {github}");

    let both = rules.redact(&text);
    let none = rules.redact("nothing secret here");

    assert_eq!(
        both,
        "[redacted:github-token] and [redacted:npm-token], [redacted:github-token]"
    );
    assert_eq!(none, "nothing secret here");
}

/// A set's digest is the SHA-256 of its form and its rules, as its documentation writes them.
///
/// Scenario: a set of two rules, and a set of none. The expected digests were printed by `shasum -a 256` for the texts `{"form":"[redacted:<rule>]","rules":[["one","a+"],["two","b+"]]}` and `{"form":"[redacted:<rule>]","rules":[]}`.
///
/// Expected behavior:
/// - each set's digest is the one printed for its text.
#[test]
fn a_sets_digest_is_the_digest_of_its_text() {
    let two = Rules::of(&[Rule::new("one", "a+"), Rule::new("two", "b+")]).unwrap();
    let none = Rules::of(&[]).unwrap();

    assert_eq!(
        two.digest().as_str(),
        "e5cbd23eadb00cfabb68391271a114d00d47218ae48fe4695509e0a504148ac8"
    );
    assert_eq!(
        none.digest().as_str(),
        "e6c865d550d6d7141d82296328e5b2b7e75d2aa0f97d74fb1e4f207161cc8291"
    );
}

/// The digest moves with any change to the set, and two sets alike have one.
///
/// Scenario: the binary's set, read twice; then the set with a rule renamed, with a pattern changed, with two rules swapped, with a rule taken away and with one added.
///
/// Expected behavior:
/// - the two reads of the binary's set have one digest;
/// - each changed set has a digest of its own, unlike the binary's and every other's.
#[test]
fn the_digest_moves_with_any_change_to_the_set() {
    let binary = Rules::BINARY.to_vec();
    let mut renamed = binary.clone();
    renamed[0] = Rule::new("renamed", binary[0].pattern());
    let mut repatterned = binary.clone();
    repatterned[0] = Rule::new(binary[0].name(), "fo_[a-z]+_[A-Za-z0-9_-]{44}");
    let mut swapped = binary.clone();
    swapped.swap(0, 1);
    let taken = binary[1..].to_vec();
    let mut added = binary.clone();
    added.push(Rule::new("added", "added_[a-z]{8}"));

    let digest = |rules: &[Rule]| Rules::of(rules).unwrap().digest().clone();
    let digests = [&renamed, &repatterned, &swapped, &taken, &added].map(|set| digest(set));

    assert_eq!(Rules::binary().digest(), &digest(&binary));
    for (place, one) in digests.iter().enumerate() {
        assert_ne!(one, &digest(&binary), "change {place}");
        for other in &digests[place + 1..] {
            assert_ne!(one, other, "change {place}");
        }
    }
}

/// A rule whose pattern is no pattern makes no set, and says its name.
///
/// Scenario: a set of a good rule, then a rule whose pattern opens a group that it never closes.
///
/// Expected behavior:
/// - the set is refused as unreadable, naming the second rule.
#[test]
fn a_rule_whose_pattern_is_none_makes_no_set() {
    let rules = Rules::of(&[Rule::new("good", "a+"), Rule::new("broken", "(a")]);

    assert_eq!(rules.map(|_| ()), Err(Unreadable("broken")));
}

/// A set gives its rules back in its order.
///
/// Scenario: the binary's set.
///
/// Expected behavior:
/// - its rules are [`Rules::BINARY`], in order.
#[test]
fn a_set_gives_its_rules_back_in_order() {
    let rules: Vec<Rule> = Rules::binary().rules().collect();

    assert_eq!(rules, Rules::BINARY.to_vec());
}
