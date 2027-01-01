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
            key(["fo_", "laptop_acme_"], 49),
            key(["fo_", "laptop_acme_"], 42),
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

/// The older key of a user of `OpenAI`'s, which no word of its opening tells, is blanked by the rule of `OpenAI`'s keys, by its middle.
///
/// Scenario: between two words, a made-up key of `sk-`, 20 letters, the middle and 20 letters; the same with 21 letters at its end; and with 19.
///
/// Expected behavior:
/// - the first two become `[redacted:openai-key]`, and the words stay;
/// - the third stays as it was.
#[test]
fn an_older_key_of_openais_is_blanked_whole() {
    let rules = Rules::binary();
    let text = |after: usize| {
        let key = ["sk-", &made_up(20), "T3Blbk", "FJ", &made_up(after)].concat();
        format!("before {key} after")
    };

    let redacted = [20, 21, 19].map(|after| rules.redact(&text(after)).into_owned());

    let whole = "before [redacted:openai-key] after";
    assert_eq!(redacted, [whole, whole, &text(19)]);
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

/// This program's own token is blanked wherever its secret is whole, with as much of its checksum as is there, and is left where its secret is cut short.
///
/// Scenario: a made-up token between two words, cut after 42, 43 and 48 of its 49 characters, the first 43 of which are its secret, then whole, then with one letter more; and one cut after 43 with a whole one written against it, nothing between them.
///
/// Expected behavior:
/// - cut after 42, it stays as it was;
/// - cut after 43 or 48, and whole, it becomes `[redacted:firstorder-token]`, and the words stay;
/// - with one letter more, that letter alone is left after the blank;
/// - the cut one and the whole one written against it are one blank.
#[test]
fn a_token_is_blanked_wherever_its_secret_is_whole() {
    let rules = Rules::binary();
    let token = |count: usize| format!("{}{}{}", "fo_", "laptop_acme_", made_up(count));
    let redacted = |text: &str| rules.redact(&format!("before {text} after")).into_owned();

    let left = [42, 43, 48, 49, 50].map(|count| redacted(&token(count)));
    let against = redacted(&(token(43) + &token(49)));

    assert_eq!(
        left,
        [
            format!("before {} after", token(42)).as_str(),
            "before [redacted:firstorder-token] after",
            "before [redacted:firstorder-token] after",
            "before [redacted:firstorder-token] after",
            "before [redacted:firstorder-token]o after",
        ]
    );
    assert_eq!(against, "before [redacted:firstorder-token] after");
}

/// A signed token of this program's is blanked whole, its body and its signature with its opening, and with as much of the two as is there; and what follows a token that is not signed stays.
///
/// Scenario: a made-up signed token between two words, of a key's name of 43 characters, a body of 203 and a signature of 86: whole, with one letter more, cut in its signature, cut before its signature, and cut in its body; two whole ones written one against the other; one cut in its signature with a whole one written against it; and a laptop's token at the end of a sentence, and before a file's ending.
///
/// Expected behavior:
/// - whole and at each cut, it becomes `[redacted:firstorder-token]`, and the words stay;
/// - with one letter more, that letter alone is left after the blank;
/// - two, one against the other, are one blank;
/// - after a laptop's token, the full stop stays, and so does the ending `.json`.
#[test]
fn a_signed_token_is_blanked_whole() {
    let rules = Rules::binary();
    let redacted = |text: &str| rules.redact(&format!("before {text} after")).into_owned();
    let signed = |body: usize| {
        let opening = "ey".to_owned() + "J";
        let named = format!("{}{}{}", "fo_", "attempt_acme_", made_up(43));
        format!("{named}.{opening}{}", made_up(body))
    };
    let whole = |signature: usize| format!("{}.{}", signed(200), made_up(signature));
    let laptops = format!("{}{}{}", "fo_", "laptop_acme_", made_up(49));

    let cases = [
        ("whole", whole(86), ""),
        ("one letter more", whole(87), "d"),
        ("cut in its signature", whole(85), ""),
        ("cut before its signature", signed(200) + ".", ""),
        ("cut in its body", signed(120), ""),
        ("two whole ones", whole(86) + &whole(86), ""),
        ("a cut one and a whole one", whole(40) + &whole(86), ""),
        ("at the end of a sentence", laptops.clone() + ".", "."),
        ("before a file's ending", laptops + ".json", ".json"),
    ];

    for (case, text, left) in cases {
        let expected = format!("before [redacted:firstorder-token]{left} after");
        assert_eq!(redacted(&text), expected, "{case}");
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

/// Credentials side by side are each blanked whole, whatever lies between them, and a second redaction changes nothing.
///
/// Scenario: every ordered pair of the made-up credentials of [`planted`], a credential beside itself among them, with nothing between the two, and with one space.
///
/// Expected behavior:
/// - with nothing between, the two touch and become one `[redacted:` with the first's rule's name `]`, so that no part of the second's body is left;
/// - with one space, each becomes its own rule's, and the space stays;
/// - redacting what was redacted gives it back as it was.
#[test]
fn credentials_side_by_side_are_each_blanked_whole() {
    let rules = Rules::binary();

    for (first, one, _) in planted() {
        for (second, other, _) in planted() {
            let touching = rules.redact(&format!("{one}{other}")).into_owned();
            let spaced = rules.redact(&format!("{one} {other}")).into_owned();

            assert_eq!(touching, format!("[redacted:{first}]"), "{first}, {second}");
            let expected = format!("[redacted:{first}] [redacted:{second}]");
            assert_eq!(spaced, expected, "{first} and {second}");
            assert_eq!(rules.redact(&touching), touching, "{first}, {second}");
            assert_eq!(rules.redact(&spaced), spaced, "{first} and {second}");
        }
    }
}

/// A rule's search goes on inside its own match as far back as its reach, and no further.
///
/// Scenario: a rule that matches `k` and exactly 300 letters, and a text of two such, the second beginning inside the first: once 256 bytes before the first's end, as far as [`Rules::REACH`] goes, and once 257 bytes before it.
///
/// Expected behavior:
/// - where the second begins within the reach, the two are one blank;
/// - where it begins a byte further back, the first is blanked and the second's last 44 letters, past the first's end, are left.
#[test]
fn a_rules_search_goes_on_inside_its_match_as_far_as_its_reach() {
    let rules = Rules::of(&[Rule::new("k", "k[a-z]{300}")]).unwrap();
    let two = |at: usize| format!("k{}k{}", "a".repeat(at - 1), "a".repeat(300));

    let within = rules.redact(&two(45)).into_owned();
    let beyond = rules.redact(&two(44)).into_owned();

    assert_eq!(within, "[redacted:k]");
    assert_eq!(beyond, format!("[redacted:k]{}", "a".repeat(44)));
    assert_eq!(Rules::REACH, 256);
}

/// The reach is counted back from the end of a match, so a credential written against a short one of its own rule is left where its opening is longer than the reach.
///
/// Scenario: a made-up JSON web token of 56 bytes, its header 12 letters, its claims 20 and its signature 16, with a second written against it, nothing between them, whose header is 253 letters, and then one whose header is 254. The first's signature runs on over the second's `eyJ` and header to the second's first `.`, so the second begins 56 bytes after the first match's start, and 256 or 257 bytes before its end.
///
/// Expected behavior:
/// - with a header of 253 letters, the second begins within [`Rules::REACH`] bytes before the first match's end, and the two are one blank;
/// - with one of 254, it begins a byte further back, and its claims and its signature are left after the blank.
#[test]
fn the_reach_is_counted_back_from_the_end_of_a_match() {
    let rules = Rules::binary();
    let opening = "ey".to_owned() + "J";
    let jwt = |header: usize| {
        let (header, claims) = (made_up(header), made_up(20));
        format!("{opening}{header}.{opening}{claims}.{}", made_up(16))
    };
    let first = jwt(12);
    assert_eq!(first.len(), 56);

    let within = rules.redact(&format!("{first}{}", jwt(253))).into_owned();
    let beyond = rules.redact(&format!("{first}{}", jwt(254))).into_owned();

    assert_eq!(within, "[redacted:jwt]");
    let left = format!(".{opening}{}.{}", made_up(20), made_up(16));
    assert_eq!(beyond, format!("[redacted:jwt]{left}"));
}

/// A set's digest is the SHA-256 of what a match becomes and of its rules, as its documentation writes them.
///
/// Scenario: a set of two rules, and a set of none. The expected digests were printed by `shasum -a 256` for the texts `{"becomes":"[redacted:<rule>]","rules":[["one","a+"],["two","b+"]]}` and `{"becomes":"[redacted:<rule>]","rules":[]}`.
///
/// Expected behavior:
/// - each set's digest is the one printed for its text.
#[test]
fn a_sets_digest_is_the_digest_of_its_text() {
    let two = Rules::of(&[Rule::new("one", "a+"), Rule::new("two", "b+")]).unwrap();
    let none = Rules::of(&[]).unwrap();

    assert_eq!(
        two.digest().as_str(),
        "b6eb31797e90b5befe4c237694cba7e32b527d84322738669ddc4392fcd5b9af"
    );
    assert_eq!(
        none.digest().as_str(),
        "6e1145851d0f4acae70647d02b057846fcf883eb7acce2d677aefba72b050853"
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
    repatterned[0] = Rule::new(
        binary[0].name(),
        "fo_[a-z]+_[a-z][a-z0-9-]{1,38}_[A-Za-z0-9_-]{43,50}",
    );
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
