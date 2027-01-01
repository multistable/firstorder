// SPDX-License-Identifier: Apache-2.0
//! What a person is told of each case of why they were not signed in. No caller could show it for each: a case's word is in the program's log alone, and some cases come only of an issuer that breaks its own protocol, or of a system that gives no random bytes. What a caller sees of the others is held by the built program's tests, in `crates/hosts/firstorder/`.

use std::collections::BTreeSet;

use access_application::{
    Away, Failure, IssuerRefused, NotAdmitted, NotExchanged, NotOpened, NotProven, NotReturned,
    NotSignedIn, Untrusted,
};
use firstorder_http::Stop;
use serde_json::json;
use wire::{Code, Refusal};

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

/// The program's log says whose store failed a sign-in, by the failure's own code, since access's store and the board's are both written in as a person signs in, and whoever runs the program looks at the rows of the one that it names. One that was busy or lost is the one database's, and has access's word whichever store met it.
///
/// Scenario: the word of the log, and what the person is told, are asked for of each failure of access's store and of one of the board's that does not read, as a request begins, as it comes back and as a code is shown at `up`.
///
/// Expected behavior:
/// - each has one word at all three, its own code: `access_busy`, `access_lost`, `access_misused`, `access_corrupt`, and `board_corrupt` of the board's;
/// - the first two are told as `Busy`, and the others as `Bug`.
#[test]
fn a_store_that_failed_a_sign_in_is_named_by_its_own_code() {
    let failures = || {
        [
            Failure::Busy,
            Failure::Lost,
            Failure::Misused("one"),
            Failure::Corrupt("two".to_owned()),
            Failure::AnotherStore {
                code: "board_corrupt",
                sentence: "three".to_owned(),
            },
        ]
    };
    let owed = [
        ("access_busy", Told::Busy),
        ("access_lost", Told::Busy),
        ("access_misused", Told::Bug),
        ("access_corrupt", Told::Bug),
        ("board_corrupt", Told::Bug),
    ];
    for cases in [
        begun(failures().map(NotBegun::Store)),
        back(failures().map(NotBack::Store)),
        shown(failures().map(Unopened::Store)),
    ] {
        let said: Vec<_> = cases.iter().map(|case| (case.word, case.told)).collect();
        assert_eq!(said, owed);
    }
}

/// Whoever shows a code at `up` and is not signed in is told what became of it, as far as they may know, and what to do next; and where the store did not answer, so that the code may be spent, what to do if it was.
///
/// Scenario: what a person is answered is asked for, of an `up` that said no address, of a code that was used, of what reads as no code, of another code and of one that has ended, and of a store that did not answer in time and one whose connection went.
///
/// Expected behavior:
/// - each is answered with the code, the sentence and the fix that this test writes out;
/// - what reads as no code, another code and one that has ended are answered alike, and so are the two of the store.
#[test]
fn whoever_shows_a_code_at_up_is_told_what_became_of_it_and_what_to_do() {
    let none = Stop::new(
        Code::NotSignedIn,
        "This `up` printed no address to open, since no terminal reads what it prints.",
        "Stop it, run `firstorder up` in your own terminal, and open the address that it prints.",
    );
    let used = Stop::new(
        Code::NotSignedIn,
        "This address was used already. If that was not you, somebody is signed in as you.",
        "Stop `up`, run it again in your own terminal, open the address that it prints and sign in there: that signs them out.",
    );
    let nothing = Stop::new(
        Code::NotSignedIn,
        "This address opens nothing. It works once, for a minute.",
        "Stop `up`, run it again and open the address that it prints.",
    );
    let busy = Stop::new(
        Code::Busy,
        "The store did not answer in time, or the connection to it went, so you may not be signed in.",
        "Try again. Where that says that the address was used already, stop `up`, run it again and open the address that it prints.",
    );

    for (why, told) in [
        (Unopened::NoneMade, &none),
        (Unopened::NotTaken(NotOpened::Used), &used),
        (Unopened::Unread, &nothing),
        (Unopened::NotTaken(NotOpened::Code), &nothing),
        (Unopened::NotTaken(NotOpened::Ended), &nothing),
        (Unopened::Store(Failure::Busy), &busy),
        (Unopened::Store(Failure::Lost), &busy),
    ] {
        assert_eq!(why.stop(None), *told, "{why:?}");
    }
}

/// An issuer that is away is told by one answer, whether it passes or stays so until somebody mends it: the log alone says which, since nobody who signs in can mend either.
///
/// Scenario: what a page is answered is asked for, of an issuer that cannot be reached as a request begins, and of one that answers as no issuer does.
///
/// Expected behavior:
/// - each is `away`, for the reason `no_issuer`, with the sentence and the fix that this test writes out.
#[test]
fn an_issuer_that_is_away_has_one_reason_whoever_can_mend_it() {
    let refusal = Refusal::new(
        Code::Away,
        "The issuer that people sign in at cannot be asked now, so nothing began.",
    );
    let told = Stop::of(
        refusal.with_reason("no_issuer"),
        "Ask to sign in again later; while it stays so, whoever runs the program finds in its log which case it is.",
    );

    for why in [Away::Unreachable, Away::Unreadable] {
        assert_eq!(NotBegun::Away(why).stop(None), told, "{why:?}");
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
