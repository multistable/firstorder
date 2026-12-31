// SPDX-License-Identifier: Apache-2.0
//! Why a person was not signed in: as their browser began, and as it came back. Each case has a word of its own, which the program's log says and nobody is told, and one of the few things that a person is told.

use access_application::{
    Away, Failure, IssuerRefused, NotAdmitted, NotExchanged, NotProven, NotReturned, NotSignedIn,
    Untrusted,
};

use crate::told::{Case, Told};

/// Why a request to sign in did not begin.
#[derive(Debug)]
pub(crate) enum NotBegun {
    /// What was given as the organisation is no organisation's id, whichever there are.
    NoId,
    /// What was given as the code of an invitation is no such code, whoever was invited.
    NoCode,
    /// The system gave no random bytes.
    NotDrawn,
    /// The request was not kept.
    Store(Failure),
    /// The issuer does not say where to send the browser.
    Away(Away),
}

impl NotBegun {
    /// Returns its word, and what the person is told.
    pub(crate) fn case(&self) -> Case {
        match self {
            Self::NoId => Case::new("organisation_no_id", Told::NotSignedIn),
            Self::NoCode => Case::new("invitation_no_code", Told::NotSignedIn),
            Self::NotDrawn => Case::new("nothing_drawn", Told::Bug),
            Self::Store(failure) => store(failure),
            Self::Away(away) => issuer_away(*away),
        }
    }
}

/// Why a person whose browser came back is not signed in.
#[derive(Debug)]
pub(crate) enum NotBack {
    /// The address holds no state or no code that reads, or holds one twice.
    Unread,
    /// The issuer says that it signed nobody in.
    Issuer,
    /// The system gave no random bytes.
    NotDrawn,
    /// One of the judgements of signing in refused them.
    NotSignedIn(NotSignedIn),
    /// The return was not read, or the sign-in not kept.
    Store(Failure),
}

impl NotBack {
    /// Returns its word, and what the person is told.
    pub(crate) fn case(&self) -> Case {
        match self {
            Self::Unread => Case::new("return_unread", Told::NotSignedIn),
            Self::Issuer => Case::new("issuer_error", Told::NotSignedIn),
            Self::NotDrawn => Case::new("nothing_drawn", Told::Bug),
            Self::NotSignedIn(NotSignedIn::NotReturned(why)) => not_returned(*why),
            Self::NotSignedIn(NotSignedIn::NotExchanged(why)) => not_exchanged(*why),
            Self::NotSignedIn(NotSignedIn::NotProven(why)) => not_proven(why),
            Self::NotSignedIn(NotSignedIn::NotAdmitted(why)) => not_admitted(*why),
            Self::Store(failure) => store(failure),
        }
    }
}

/// Returns the case of a return that is of no request of this browser's.
fn not_returned(why: NotReturned) -> Case {
    let word = match why {
        NotReturned::Organisation => "return_organisation",
        NotReturned::State => "return_state",
        NotReturned::Browser => "return_browser",
        NotReturned::Used => "return_used",
        NotReturned::Ended => "return_ended",
    };
    Case::new(word, Told::NotSignedIn)
}

/// Returns the case of a code for which the issuer gave nothing that is believed. Where the issuer refuses the program itself, a person is told that it is away, since nobody who signs in can mend it.
fn not_exchanged(why: NotExchanged) -> Case {
    let word = match why {
        NotExchanged::Refused(IssuerRefused::Code) => "code_refused",
        NotExchanged::Refused(IssuerRefused::Program) => {
            return Case::new("program_refused", Told::AwayUntilMended);
        }
        NotExchanged::Away(away) => return issuer_away(away),
        NotExchanged::Untrusted(why) => match why {
            Untrusted::Unread => "token_unread",
            Untrusted::Unsigned => "token_unsigned",
            Untrusted::Method => "token_method",
            Untrusted::UnknownKey => "token_unknown_key",
            Untrusted::SeveralKeys => "token_several_keys",
            Untrusted::Signature => "token_signature",
            Untrusted::NotIdentity => "token_not_identity",
        },
    };
    Case::new(word, Told::NotSignedIn)
}

/// Returns the case of a token whose claims are not for this request, or not enough.
fn not_proven(why: &NotProven) -> Case {
    let word = match why {
        NotProven::Issuer => "token_issuer",
        NotProven::Audience => "token_audience",
        NotProven::Ended => "token_ended",
        NotProven::Ahead => "token_ahead",
        NotProven::Nonce => "token_nonce",
        NotProven::Required(_) => "token_required",
    };
    Case::new(word, Told::NotSignedIn)
}

/// Returns the case of a person whom the issuer knows, and who is signed in as no member.
fn not_admitted(why: NotAdmitted) -> Case {
    let word = match why {
        NotAdmitted::Unverified => "member_unverified",
        NotAdmitted::NoMember => "member_none",
        NotAdmitted::BoundToAnother => "member_bound_to_another",
        NotAdmitted::NotInvited => "member_not_invited",
        NotAdmitted::Code => "invitation_code",
        NotAdmitted::CodeEnded => "invitation_ended",
    };
    Case::new(word, Told::NotSignedIn)
}

/// Returns the case of an issuer that is away: one that may answer the next time, or one whose answer no person who signs in, and no waiting, can mend.
fn issuer_away(away: Away) -> Case {
    match away {
        Away::Unreachable => Case::new("issuer_unreachable", Told::Away),
        Away::Unreadable => Case::new("issuer_unreadable", Told::AwayUntilMended),
    }
}

/// Returns the case of a store that failed: one that may pass, or a failure of the program's own, whose sentence is told to nobody, since it may hold what a person wrote.
pub(crate) fn store(failure: &Failure) -> Case {
    match failure {
        Failure::Busy => Case::new("store_busy", Told::Busy),
        Failure::Lost => Case::new("store_lost", Told::Busy),
        Failure::Misused(_) => Case::new("store_misused", Told::Bug),
        Failure::Corrupt(_) => Case::new("store_corrupt", Told::Bug),
    }
}
