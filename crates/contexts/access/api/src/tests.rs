// SPDX-License-Identifier: Apache-2.0
//! What a person is told of each case of why they were not signed in. No caller could show it for each: a case's word is in the program's log alone, and some cases come only of an issuer that breaks its own protocol, or of a system that gives no random bytes. What a caller sees of the others is held by the built program's tests, in `crates/hosts/firstorder/`.

use std::collections::BTreeSet;

use access_application::{
    Away, Failure, IssuerRefused, NotAdmitted, NotExchanged, NotOpened, NotProven, NotReturned,
    NotSignedIn, Untrusted,
};
use serde_json::json;

use crate::ALL;
use crate::opened::Unopened;
use crate::told::{Case, Told};
use crate::why::{NotBack, NotBegun};

/// Returns the cases of the judgements that refused whoever came back for `why`, each one of `N`.
fn judged<T: Into<NotSignedIn>, const N: usize>(why: [T; N]) -> Vec<Case> {
    why.map(|why| NotBack::NotSignedIn(why.into()).case())
        .to_vec()
}

/// Returns the cases of `why`, those of a request that did not begin.
fn begun<const N: usize>(why: [NotBegun; N]) -> Vec<Case> {
    why.map(|why| why.case()).to_vec()
}

/// Returns the cases of `why`, those of whoever showed a code at `up`.
fn shown<const N: usize>(why: [Unopened; N]) -> Vec<Case> {
    why.map(|why| why.case()).to_vec()
}

/// Returns the cases of `why`, those of a browser that came back.
fn back<const N: usize>(why: [NotBack; N]) -> Vec<Case> {
    why.map(|why| why.case()).to_vec()
}

/// A person is told one thing for every case of one kind, so that nobody learns from it which judgement refused them, who is a member or which organisations there are; and the program's log has a word of its own for each case.
///
/// Scenario: what a person is told, and the word of the log, are asked for of each case: the id and the code that read as none; each way in which a return is not a request's own, in which its address does not read, in which the issuer refuses the code, gives a token that is not believed or signs nobody in, and in which a token is not for the request; each way in which nobody is admitted; each way in which what is shown at `up` opens nothing; an issuer that is away, as a request begins and as a code is exchanged, and one that refuses the program; a store that did not answer; and a store, or a system, that failed.
///
/// Expected behavior:
/// - whoever has to start again, and whoever is no member who may sign in, are told `NotSignedIn`, whichever case it was;
/// - an issuer that cannot be reached is told as `Away`, one that answers as no issuer does, or refuses the program, as `AwayUntilMended`, a store that did not answer as `Busy`, and any other failure as `Bug`;
/// - no two cases have one word, but for the store's, the issuer's and the system's, which may each stop a request as it begins and as it comes back, and the first and the last whoever shows a code at `up`.
#[test]
fn a_person_is_told_one_thing_for_every_case_of_one_kind() {
    let nobody = [
        begun([NotBegun::NoId, NotBegun::NoCode]),
        back([NotBack::Unread, NotBack::Issuer]),
        judged([
            NotReturned::Organisation,
            NotReturned::State,
            NotReturned::Browser,
            NotReturned::Used,
            NotReturned::Ended,
        ]),
        judged([
            NotExchanged::Refused(IssuerRefused::Code),
            NotExchanged::Untrusted(Untrusted::Unread),
            NotExchanged::Untrusted(Untrusted::Unsigned),
            NotExchanged::Untrusted(Untrusted::Method),
            NotExchanged::Untrusted(Untrusted::UnknownKey),
            NotExchanged::Untrusted(Untrusted::SeveralKeys),
            NotExchanged::Untrusted(Untrusted::Signature),
            NotExchanged::Untrusted(Untrusted::NotIdentity),
        ]),
        judged([
            NotProven::Issuer,
            NotProven::Audience,
            NotProven::Ended,
            NotProven::Ahead,
            NotProven::Nonce,
            NotProven::Required("hd".to_owned()),
        ]),
        judged([
            NotAdmitted::Unverified,
            NotAdmitted::NoMember,
            NotAdmitted::BoundToAnother,
            NotAdmitted::NotInvited,
            NotAdmitted::Code,
            NotAdmitted::CodeEnded,
        ]),
        shown([Unopened::NoneMade, Unopened::Unread]),
        shown([NotOpened::Code, NotOpened::Used, NotOpened::Ended].map(Unopened::NotTaken)),
    ]
    .concat();
    let away = begun([NotBegun::Away(Away::Unreachable)]);
    let mended = [
        begun([NotBegun::Away(Away::Unreadable)]),
        judged([NotExchanged::Refused(IssuerRefused::Program)]),
    ]
    .concat();
    let busy = begun([Failure::Busy, Failure::Lost].map(NotBegun::Store));
    let failed = [
        begun([NotBegun::NotDrawn]),
        begun([Failure::Misused("one"), Failure::Corrupt("two".to_owned())].map(NotBegun::Store)),
    ]
    .concat();

    let exchanged = [Away::Unreachable, Away::Unreadable].map(NotExchanged::Away);
    assert_eq!(judged(exchanged), [away[0], mended[0]]);
    assert_eq!(
        back([Failure::Busy, Failure::Lost].map(NotBack::Store)),
        busy
    );
    assert_eq!(back([NotBack::NotDrawn]), failed[..1]);
    assert_eq!(
        shown([Failure::Busy, Failure::Lost].map(Unopened::Store)),
        busy
    );
    assert_eq!(shown([Unopened::NotDrawn]), failed[..1]);
    let mut words = BTreeSet::new();
    for (cases, told) in [
        (nobody, Told::NotSignedIn),
        (away, Told::Away),
        (mended, Told::AwayUntilMended),
        (busy, Told::Busy),
        (failed, Told::Bug),
    ] {
        for case in cases {
            assert_eq!(case.told, told, "{}", case.word);
            assert!(words.insert(case.word), "{} is two cases'", case.word);
        }
    }
}

/// What the page of signing in reads in its address is what a page that called reads in its answer: the code of the refusal, as an envelope writes it.
///
/// Scenario: what a person is told is asked for, in both forms, for each of the things that they may be told.
///
/// Expected behavior:
/// - the query holds the code as `refused`, and nothing else.
#[test]
fn a_page_reads_the_same_in_its_address_and_in_its_answer() {
    for told in [
        Told::NotSignedIn,
        Told::Away,
        Told::AwayUntilMended,
        Told::Busy,
        Told::Bug,
    ] {
        let code = json!(told.code());
        assert_eq!(told.query(), format!("refused={}", code.as_str().unwrap()));
    }
}

/// An answer names what was asked by the method and the path that it was asked by.
///
/// Scenario: the words of each of the four addresses are read beside the address.
///
/// Expected behavior:
/// - each are the method and the path, as an address is written.
#[test]
fn each_address_is_named_by_its_method_and_its_path() {
    for at in ALL {
        assert_eq!(at.words, at.address.to_string());
    }
}
