// SPDX-License-Identifier: Apache-2.0
//! What a workload's identity token claims, judged for the one workload that is expected: what is refused, in order, each bound of its times on both sides, and the form by which a signed token is told from a token of ours.

use std::collections::BTreeSet;

use firstorder_access_domain::Token;
use firstorder_access_domain::sign_in::{Issuer, Subject};
use firstorder_access_domain::token::TYPES;
use firstorder_access_domain::workload::{
    NotTheWorkload, Workload, WorkloadClaims, has_signed_form, judge_workload,
};

use crate::sign_in_requests::after;

/// The one audience that the tests' workload is expected to show a token for.
const AUDIENCE: &str = "firstorder:acme/pool/main";

/// Returns the workload that the tests expect: `runner` of the issuer `https://cluster.example`, for [`AUDIENCE`].
fn expected() -> Workload {
    Workload {
        issuer: Issuer::read("https://cluster.example").unwrap(),
        subject: Subject::read("runner").unwrap(),
        audience: AUDIENCE.to_owned(),
    }
}

/// Returns the audiences `names`.
fn audiences(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns the claims of a token of the tests' workload, as a cluster writes them: issued 30 seconds after noon, taken from then on, and ending an hour later.
fn right() -> WorkloadClaims {
    WorkloadClaims {
        subject: Subject::read("runner").unwrap(),
        audiences: audiences(&[AUDIENCE]),
        begins: Some(after(30)),
        issued: after(30),
        ends: after(3630),
    }
}

/// Judges `claims` for the tests' workload, `seconds` after noon.
fn judged(claims: &WorkloadClaims, seconds: u32) -> Result<(), NotTheWorkload> {
    judge_workload(claims, &expected(), after(seconds))
}

/// A workload is proven by the claims of its own token, made for its audience alone, and by no other; and claims that are wrong in several things are refused for the first, in one order.
///
/// Scenario: a minute after noon, the right claims are judged, with a time before which the token is not taken and with none; then with one thing changed: another subject, and the same with a capital; and the audience of another pool, of the same pool of another organisation, the right one with a second beside it, and none. Then claims with everything wrong are judged, and each thing is put right in turn, the first refused first.
///
/// Expected behavior:
/// - the right claims are proven, both ways;
/// - the two subjects are refused as `Subject`, and the four of audiences as `Audience`;
/// - the refusals of the last are `Subject`, `Audience`, `Ended`, `Ahead`, `Early` and `Lasting`, and then the claims are proven.
#[test]
fn a_workload_is_proven_by_a_token_of_its_own_for_one_audience_alone() {
    let begun_unsaid = WorkloadClaims {
        begins: None,
        ..right()
    };
    assert_eq!(judged(&right(), 60), Ok(()));
    assert_eq!(judged(&begun_unsaid, 60), Ok(()));

    let subjects = ["other", "Runner"].map(|subject| {
        let claims = WorkloadClaims {
            subject: Subject::read(subject).unwrap(),
            ..right()
        };
        judged(&claims, 60)
    });
    assert_eq!(subjects, [Err(NotTheWorkload::Subject); 2]);

    let four: [&[&str]; 4] = [
        &["firstorder:acme/pool/other"],
        &["firstorder:beta/pool/main"],
        &[AUDIENCE, "https://cluster.example"],
        &[],
    ];
    let of_audiences = four.map(|names| {
        let claims = WorkloadClaims {
            audiences: audiences(names),
            ..right()
        };
        judged(&claims, 60)
    });
    assert_eq!(of_audiences, [Err(NotTheWorkload::Audience); 4]);

    let mut claims = WorkloadClaims {
        subject: Subject::read("other").unwrap(),
        audiences: audiences(&["other"]),
        begins: Some(after(122)),
        issued: after(121),
        ends: after(60),
    };
    let mends: [fn(&mut WorkloadClaims); 6] = [
        |claims| claims.subject = right().subject,
        |claims| claims.audiences = right().audiences,
        |claims| claims.ends = after(3631),
        |claims| claims.issued = right().issued,
        |claims| claims.begins = right().begins,
        |claims| claims.ends = right().ends,
    ];
    let mut refused = vec![judged(&claims, 60).err()];
    for mend in mends {
        mend(&mut claims);
        refused.push(judged(&claims, 60).err());
    }
    assert_eq!(
        refused,
        [
            Some(NotTheWorkload::Subject),
            Some(NotTheWorkload::Audience),
            Some(NotTheWorkload::Ended),
            Some(NotTheWorkload::Ahead),
            Some(NotTheWorkload::Early),
            Some(NotTheWorkload::Lasting),
            None,
        ]
    );
}

/// A workload's token is taken until the second that it ends, where it was issued, and begins, at most 60 seconds ahead of the program's time, and where it lasts an hour at the most.
///
/// Scenario: a token that ends 3,630 seconds after noon is judged at 3,629 and at 3,630. Then, a minute after noon, tokens issued 60 and 61 seconds later; tokens that begin 60 and 61 seconds later; and tokens that last 3,600 and 3,601 seconds.
///
/// Expected behavior:
/// - the first of each two is proven;
/// - the second of each two is refused: as `Ended`, `Ahead`, `Early` and `Lasting`.
#[test]
fn a_workloads_token_is_held_to_its_times_on_both_sides_of_each_bound() {
    let ended = [3_629, 3_630].map(|seconds| judged(&right(), seconds));
    let ahead = [120, 121].map(|seconds| {
        let claims = WorkloadClaims {
            issued: after(seconds),
            ..right()
        };
        judged(&claims, 60)
    });
    let early = [120, 121].map(|seconds| {
        let claims = WorkloadClaims {
            begins: Some(after(seconds)),
            ..right()
        };
        judged(&claims, 60)
    });
    let lasting = [3_630, 3_631].map(|seconds| {
        let claims = WorkloadClaims {
            ends: after(seconds),
            ..right()
        };
        judged(&claims, 60)
    });

    assert_eq!(ended, [Ok(()), Err(NotTheWorkload::Ended)]);
    assert_eq!(ahead, [Ok(()), Err(NotTheWorkload::Ahead)]);
    assert_eq!(early, [Ok(()), Err(NotTheWorkload::Early)]);
    assert_eq!(lasting, [Ok(()), Err(NotTheWorkload::Lasting)]);
}

/// A token that an issuer signs is told by its form from every token of ours, so that a text with another form is asked of no issuer.
///
/// Scenario: the empty text and texts of one, two, three and four parts that a `.` parts are each held to the form; and so are a token of each type (of a token) that a store keeps, a text of three parts that opens as each token of ours does, as an attempt's does, and one that opens with the first two of those three characters alone.
///
/// Expected behavior:
/// - the texts of three parts have the form, whatever their parts hold, but not the one that opens as ours do;
/// - no other text has it.
#[test]
fn a_signed_token_is_three_parts_that_no_token_of_ours_is() {
    let of_parts = ["", "a", "a.b", "a.b.c", "a.b.c.d", ".."].map(has_signed_form);
    assert_eq!(of_parts, [false, false, false, true, false, true]);
    let opening = ["fo_attempt_acme_key.body.signature", "foa.body.signature"];
    assert_eq!(opening.map(has_signed_form), [false, true]);

    let organisation = "acme".parse().unwrap();
    for r#type in TYPES {
        let token = Token::made(r#type, &organisation, &[7; 32]);
        assert!(!has_signed_form(token.written()), "{type:?}");
    }
}
