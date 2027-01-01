// SPDX-License-Identifier: Apache-2.0
//! What an identity token claims, judged for one request to sign in: what it proves where all is right, what it is refused for, in order, and each bound of its times; and, in `workload`, what one that names no person claims.

#[cfg(test)]
mod workload;

use std::collections::{BTreeMap, BTreeSet};

use firstorder_access_domain::Email;
use firstorder_access_domain::sign_in::{
    ClaimedAddress, Claims, Client, Expected, Identity, Issuer, Nonce, NotAClient, NotASubject,
    NotAnIssuer, NotProven, Proven, Required, Subject, Use, judge,
};
use wire::policy;

use crate::sign_in_requests::{NINES, after, asked, own};

/// Returns the claims of an identity token that answers the tests' request: from the issuer `https://issuer.example` for its subject `Person-1`, for the client `program` alone, issued 30 seconds after noon and ending 5 minutes later, with the request's nonce, a verified address, and the group `makers` among two.
pub(crate) fn right() -> Claims {
    Claims {
        issuer: Issuer::read("https://issuer.example").unwrap(),
        subject: Subject::read("Person-1").unwrap(),
        audiences: clients(&["program"]),
        authorised_party: None,
        issued: after(30),
        ends: after(330),
        nonce: Some(asked().nonce),
        address: ClaimedAddress::Verified(address("someone@example.com")),
        stated: BTreeMap::from([
            ("groups".to_owned(), texts(&["makers", "readers"])),
            ("region".to_owned(), texts(&["north"])),
        ]),
    }
}

/// Returns the clients whose ids are `ids`.
fn clients(ids: &[&str]) -> BTreeSet<Client> {
    ids.iter().map(|id| Client::read(id).unwrap()).collect()
}

/// Returns `texts`, as a claim holds them.
fn texts(texts: &[&str]) -> BTreeSet<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

/// Returns the address `text`, as access keeps it.
pub(crate) fn address(text: &str) -> Email {
    let written: policy::Email = text.parse().unwrap();
    Email::read(&written)
}

/// Returns the claim `name`, required to hold `value`.
fn required(name: &str, value: &str) -> Required {
    Required {
        name: name.to_owned(),
        value: value.to_owned(),
    }
}

/// Returns what the tests' cell expects: its issuer, its client, and the region `north` and then the group `makers` of everyone, which is not the order of the two names.
fn expected() -> Expected {
    Expected {
        issuer: Issuer::read("https://issuer.example").unwrap(),
        client: Client::read("program").unwrap(),
        required: vec![required("region", "north"), required("groups", "makers")],
    }
}

/// Judges `claims` as `expected` has it, `seconds` after noon, for the tests' request, returned by its own browser.
fn judged_as(claims: Claims, expected: &Expected, seconds: u32) -> Result<Proven, NotProven> {
    let asked = asked();
    let returned = asked
        .request
        .returned(Use::Unused, &own(&asked), after(60))
        .unwrap();
    judge(claims, expected, &returned, after(seconds))
}

/// Judges `claims` as the tests' cell expects them, a minute after noon.
pub(crate) fn judged(claims: Claims) -> Result<Proven, NotProven> {
    judged_as(claims, &expected(), 60)
}

/// Claims that answer the request to sign in prove who the issuer says the person is, and their address.
///
/// Scenario: claims with everything right are judged, first with no authorised party, then with this program as the one.
///
/// Expected behavior:
/// - each proves the identity of the issuer and its subject `Person-1`, its case kept, and the address `someone@example.com`.
#[test]
fn claims_that_answer_the_request_prove_an_identity() {
    let identity = Identity {
        issuer: Issuer::read("https://issuer.example").unwrap(),
        subject: Subject::read("Person-1").unwrap(),
    };
    let party = Claims {
        authorised_party: Some(Client::read("program").unwrap()),
        ..right()
    };

    for claims in [right(), party] {
        let proven = judged(claims).unwrap();
        assert_eq!(proven.identity(), &identity);
        assert_eq!(proven.identity().subject.as_str(), "Person-1");
        assert_eq!(proven.verified(), Some(&address("someone@example.com")));
    }
}

/// Claims that differ from the right ones in one thing are refused for it.
///
/// Scenario: the right claims are judged with one thing changed: another issuer, the same with a last slash, and the same with a capital; another client, this one with a second, and none; this client alone, but issued to another; ended at the minute that it is judged; issued 61 seconds ahead; no nonce, and another request's; no group, a group that only opens as the required one does, and it with a capital; and another region.
///
/// Expected behavior:
/// - the three issuers are refused as `Issuer`, and the four of clients as `Audience`;
/// - then `Ended`, `Ahead`, and `Nonce` twice;
/// - the three of the group are refused as `Required` with the name `groups`, and the last with the name `region`.
#[test]
fn claims_that_differ_in_one_thing_are_refused_for_it() {
    let issuer = |name: &str| Claims {
        issuer: Issuer::read(name).unwrap(),
        ..right()
    };
    let audiences = |ids: &[&str]| Claims {
        audiences: clients(ids),
        ..right()
    };
    let stated = |name: &str, values: &[&str]| {
        let mut claims = right();
        claims.stated.insert(name.to_owned(), texts(values));
        claims
    };
    let mut no_group = right();
    no_group.stated.remove("groups");
    let groups = || NotProven::Required("groups".to_owned());
    let cases = [
        (issuer("https://other.example"), NotProven::Issuer),
        (issuer("https://issuer.example/"), NotProven::Issuer),
        (issuer("https://Issuer.example"), NotProven::Issuer),
        (audiences(&["other"]), NotProven::Audience),
        (audiences(&["program", "other"]), NotProven::Audience),
        (audiences(&[]), NotProven::Audience),
        (
            Claims {
                authorised_party: Some(Client::read("other").unwrap()),
                ..right()
            },
            NotProven::Audience,
        ),
        (
            Claims {
                ends: after(60),
                ..right()
            },
            NotProven::Ended,
        ),
        (
            Claims {
                issued: after(121),
                ..right()
            },
            NotProven::Ahead,
        ),
        (
            Claims {
                nonce: None,
                ..right()
            },
            NotProven::Nonce,
        ),
        (
            Claims {
                nonce: Some(Nonce::read(NINES).unwrap()),
                ..right()
            },
            NotProven::Nonce,
        ),
        (no_group, groups()),
        (stated("groups", &["makers-in-training"]), groups()),
        (stated("groups", &["Makers"]), groups()),
        (
            stated("region", &["south"]),
            NotProven::Required("region".to_owned()),
        ),
    ];

    // The number tells apart the cases of which no `Debug` writes what differs.
    for (row, (claims, refused)) in (1..).zip(cases) {
        let case = format!("case {row}: {claims:?}");
        assert_eq!(judged(claims), Err(refused), "{case}");
    }
}

/// Claims that are wrong in several things are refused for the first, in one order, in which the required claims stand as the configuration lists them.
///
/// Scenario: claims are judged with everything wrong: another issuer, another client, ended, issued 61 seconds ahead, no nonce, and neither of the required claims, which the configuration lists as `region` and then `groups`, against the order of their names; then each thing is put right in turn, the first refused first.
///
/// Expected behavior:
/// - the refusals are `Issuer`, `Audience`, `Ended`, `Ahead`, `Nonce`, `Required` of `region` and `Required` of `groups`, and the last claims are proven.
#[test]
fn claims_are_refused_for_the_first_thing_that_is_wrong() {
    let mut claims = Claims {
        issuer: Issuer::read("https://other.example").unwrap(),
        audiences: clients(&["other"]),
        issued: after(121),
        ends: after(60),
        nonce: None,
        stated: BTreeMap::new(),
        ..right()
    };
    let mends: [fn(&mut Claims); 7] = [
        |claims| claims.issuer = right().issuer,
        |claims| claims.audiences = right().audiences,
        |claims| claims.ends = right().ends,
        |claims| claims.issued = right().issued,
        |claims| claims.nonce = right().nonce,
        |claims| {
            claims.stated.insert("region".to_owned(), texts(&["north"]));
        },
        |claims| claims.stated = right().stated,
    ];
    let mut refused = vec![judged(claims.clone()).err()];
    for mend in mends {
        mend(&mut claims);
        refused.push(judged(claims.clone()).err());
    }

    assert_eq!(
        refused,
        [
            Some(NotProven::Issuer),
            Some(NotProven::Audience),
            Some(NotProven::Ended),
            Some(NotProven::Ahead),
            Some(NotProven::Nonce),
            Some(NotProven::Required("region".to_owned())),
            Some(NotProven::Required("groups".to_owned())),
            None,
        ]
    );
}

/// An identity token is taken until the second that it ends, and where it was issued at most 60 seconds ahead of the program's time.
///
/// Scenario: a token that ends 330 seconds after noon is judged at 329 and at 330; then tokens issued 60 and 61 seconds after the minute at which each is judged.
///
/// Expected behavior:
/// - at 329 seconds it is proven, and at 330 it is refused as `Ended`;
/// - 60 seconds ahead is proven, and 61 is refused as `Ahead`.
#[test]
fn a_tokens_times_are_held_on_both_sides_of_each_bound() {
    let ended = [329, 330].map(|seconds| judged_as(right(), &expected(), seconds).err());
    let ahead = [60, 61].map(|seconds| {
        judged(Claims {
            issued: after(60 + seconds),
            ..right()
        })
        .err()
    });

    assert_eq!(ended, [None, Some(NotProven::Ended)]);
    assert_eq!(ahead, [None, Some(NotProven::Ahead)]);
}

/// An address is proven only where the issuer says that it verified it, and one that it did not verify refuses nobody by itself.
///
/// Scenario: the right claims are judged with the address verified, not verified, and with nothing said of whether it is.
///
/// Expected behavior:
/// - each proves the identity;
/// - the first holds the address, and the other two hold none.
#[test]
fn an_address_is_proven_only_where_the_issuer_verified_it() {
    let hers = address("someone@example.com");
    let verified = [
        ClaimedAddress::Verified(hers.clone()),
        ClaimedAddress::Unverified,
        ClaimedAddress::Unsaid,
    ]
    .map(|address| {
        let proven = judged(Claims { address, ..right() }).unwrap();
        proven.verified().cloned()
    });

    assert_eq!(verified, [Some(hers), None, None]);
}

/// A cell that requires no claim takes a token that states none.
///
/// Scenario: claims that state nothing further are judged for a cell that requires nothing.
///
/// Expected behavior:
/// - they are proven.
#[test]
fn a_cell_that_requires_no_claim_takes_a_token_that_states_none() {
    let claims = Claims {
        stated: BTreeMap::new(),
        ..right()
    };
    let nothing = Expected {
        required: Vec::new(),
        ..expected()
    };

    assert!(judged_as(claims, &nothing, 60).is_ok());
}

/// An empty text names no issuer and no client, so that a configuration that leaves one empty never matches a token that leaves it empty too.
///
/// Scenario: an empty text and one of 1 character are each read as an issuer and as a client.
///
/// Expected behavior:
/// - the empty text is `NotAnIssuer` and `NotAClient`;
/// - the text of 1 character is read as either, and is what each hands up.
#[test]
fn an_issuer_and_a_client_with_no_name_are_none() {
    let issuer = |name: &str| Issuer::read(name).map(|issuer| issuer.as_str().to_owned());
    let client = |id: &str| Client::read(id).map(|client| client.as_str().to_owned());

    assert_eq!(issuer(""), Err(NotAnIssuer));
    assert_eq!(issuer("a"), Ok("a".to_owned()));
    assert_eq!(client(""), Err(NotAClient));
    assert_eq!(client("a"), Ok("a".to_owned()));
}

/// No `Debug` of what an identity token says of a person writes it, so that no line of a log and no error tells it.
///
/// Scenario: the right claims, which name the subject `Person-1`, the address `someone@example.com`, two groups and a region, are written by `Debug`; and so are their subject and what they claim of the address alone, what they prove, the identity and the verified address of it, and that address by itself.
///
/// Expected behavior:
/// - each is written with `…` in place of the subject, of the address and of what is stated further, and with the rest as it is;
/// - an address that is not verified, and one of which that is not said, are written as which of the two each is.
#[test]
fn no_debug_writes_what_an_issuer_says_of_a_person() {
    let proven = judged(right()).unwrap();
    let audiences = r#"audiences: {Client("program")}, authorised_party: None"#;
    let times = format!("issued: {:?}, ends: {:?}", after(30), after(330));
    let identity = r#"issuer: Issuer("https://issuer.example"), subject: Subject(…)"#;

    assert_eq!(format!("{:?}", right().subject), "Subject(…)");
    assert_eq!(format!("{:?}", right().address), "Verified(…)");
    assert_eq!(format!("{:?}", address("someone@example.com")), "Email(…)");
    assert_eq!(format!("{:?}", proven.verified()), "Some(Email(…))");
    assert_eq!(
        format!("{:?}", proven.identity()),
        format!("Identity {{ {identity} }}")
    );
    assert_eq!(
        format!("{proven:?}"),
        format!("Proven {{ identity: Identity {{ {identity} }}, verified: Some(…) }}")
    );
    assert_eq!(
        format!("{:?}", right()),
        format!(
            "Claims {{ {identity}, {audiences}, {times}, nonce: Some(Nonce(…)), address: Verified(…), stated: … }}"
        )
    );
    for (address, written) in [
        (ClaimedAddress::Unverified, "Unverified"),
        (ClaimedAddress::Unsaid, "Unsaid"),
    ] {
        assert_eq!(format!("{address:?}"), written);
    }
}

/// A subject is 1 to 255 characters of ASCII, as the standard bounds it, and keeps its case.
///
/// Scenario: texts of 0, 1, 255 and 256 characters are read as subjects, then one of 3 characters whose last is not ASCII, and `Person-1` and `person-1`.
///
/// Expected behavior:
/// - those of 1 and of 255 are read, and those of 0 and of 256 and the one that is not ASCII are `NotASubject`;
/// - the two that differ in case are two subjects.
#[test]
fn a_subject_is_at_most_255_characters_of_ascii() {
    let read = |text: &str| Subject::read(text).map(|subject| subject.as_str().to_owned());
    let longest = "a".repeat(255);

    assert_eq!(read(""), Err(NotASubject));
    assert_eq!(read("a"), Ok("a".to_owned()));
    assert_eq!(read(&longest), Ok(longest.clone()));
    assert_eq!(read(&format!("{longest}a")), Err(NotASubject));
    assert_eq!(read("abé"), Err(NotASubject));
    assert_ne!(Subject::read("Person-1"), Subject::read("person-1"));
}
