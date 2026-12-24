// SPDX-License-Identifier: Apache-2.0
//! Each refusal's own fix, at each endpoint, for the codes that no request meets over HTTP today and for what every code's fix may not say.

use firstorder_board_api::{Endpoint, fix};
use wire::{Code, Open};

/// Every code that this program knows.
const CODES: [Code; 67] = [
    Code::NoCard,
    Code::NoComment,
    Code::NoAsk,
    Code::NoLink,
    Code::NoCheck,
    Code::NoTag,
    Code::TagConflict,
    Code::Held,
    Code::AlreadySettled,
    Code::Duplicate,
    Code::OverCap,
    Code::NotLive,
    Code::Taken,
    Code::NoBrief,
    Code::PersonSignoff,
    Code::ReopenWindow,
    Code::PersonColumn,
    Code::PersonAcceptance,
    Code::PlatformColumn,
    Code::BeforeAcceptance,
    Code::NoSuchMove,
    Code::Stale,
    Code::KeyReused,
    Code::AddressTaken,
    Code::NotYours,
    Code::PersonOnly,
    Code::NeverWaivable,
    Code::NotAnEngineer,
    Code::NotTheReporter,
    Code::NotCitable,
    Code::NotOnCard,
    Code::NotAPerson,
    Code::BeforeBrief,
    Code::EmptyWords,
    Code::TooLong,
    Code::BadRef,
    Code::BadRequest,
    Code::BadKey,
    Code::NewerCard,
    Code::NotSignedIn,
    Code::TokenEnded,
    Code::NotACase,
    Code::UnknownRule,
    Code::BadPolicy,
    Code::Drifted,
    Code::PlanShape,
    Code::PlanWithoutAim,
    Code::PlanWithoutProof,
    Code::PlanWithoutBehind,
    Code::CriterionUnknown,
    Code::PieceWithoutProof,
    Code::PieceNeedsUnknown,
    Code::PieceCycle,
    Code::MilestoneFollowsUnknown,
    Code::SignerUnknown,
    Code::PieceIdReused,
    Code::TypeUnknown,
    Code::DecisionUnknown,
    Code::BudgetOverCeiling,
    Code::PieceAlreadyCut,
    Code::AlreadyExists,
    Code::ManagedElsewhere,
    Code::Invalid,
    Code::Busy,
    Code::Away,
    Code::Bug,
    Code::Usage,
];

/// The codes that no request over HTTP meets today: those of the command line alone; those of the board's that no laptop's session meets, or meets only past a refusal that it meets first, `person_only`; an object's write's, `already_exists`, `managed_elsewhere` and `invalid`, since no endpoint writes an object yet; those of a plan, which no endpoint takes yet; and `away`, which `serve` refuses with as it starts, and the command line where its server does not answer, and no endpoint.
const UNMET: [Code; 42] = [
    Code::Taken,
    Code::NoBrief,
    Code::PersonSignoff,
    Code::ReopenWindow,
    Code::PersonColumn,
    Code::PlatformColumn,
    Code::NotCitable,
    Code::NotAPerson,
    Code::BeforeBrief,
    Code::NotTheReporter,
    Code::NoCheck,
    Code::TagConflict,
    Code::OverCap,
    Code::Away,
    Code::Held,
    Code::NotLive,
    Code::PersonAcceptance,
    Code::TooLong,
    Code::AddressTaken,
    Code::NotACase,
    Code::UnknownRule,
    Code::BadPolicy,
    Code::Drifted,
    Code::PlanShape,
    Code::PlanWithoutAim,
    Code::PlanWithoutProof,
    Code::PlanWithoutBehind,
    Code::CriterionUnknown,
    Code::PieceWithoutProof,
    Code::PieceNeedsUnknown,
    Code::PieceCycle,
    Code::MilestoneFollowsUnknown,
    Code::SignerUnknown,
    Code::PieceIdReused,
    Code::TypeUnknown,
    Code::DecisionUnknown,
    Code::BudgetOverCeiling,
    Code::PieceAlreadyCut,
    Code::AlreadyExists,
    Code::ManagedElsewhere,
    Code::Invalid,
    Code::Usage,
];

/// The codes that a read can meet: a token's, a card named, and a store's.
const READ: [Code; 8] = [
    Code::NotSignedIn,
    Code::TokenEnded,
    Code::BadRef,
    Code::NoCard,
    Code::NewerCard,
    Code::BadRequest,
    Code::Busy,
    Code::Bug,
];

/// The endpoints.
const ENDPOINTS: [Endpoint; 3] = [Endpoint::Create, Endpoint::Command, Endpoint::Read];

/// A code that no endpoint refuses with today says so, at each endpoint, and no other code's fix does: each has its own.
///
/// Scenario: the fix of each code that this program knows is read at each endpoint.
///
/// Expected behavior:
/// - the codes of [`UNMET`] say that no endpoint refuses with them today, and to report the refusal;
/// - no other code's fix says so.
#[test]
fn a_code_that_no_endpoint_meets_says_so_and_no_other_does() {
    let unmet = "No endpoint refuses with this code today: report the refusal, with the request that met it.";

    for code in CODES {
        for endpoint in ENDPOINTS {
            let said = fix(&Open::Known(code), endpoint);

            assert_eq!(
                said == unmet,
                UNMET.contains(&code),
                "{code:?} {endpoint:?}"
            );
        }
    }
}

/// A read's fix asks for no command's key, since a read takes none, though the same code's fix at a command asks for one.
///
/// Scenario: the fix of each code that a read can meet is read at `GET /v1/cards/{card}` and at `POST /v1/cards/{card}/{command}`.
///
/// Expected behavior:
/// - no fix of the read says `under a new key`, `under the same key` or `Idempotency-Key`;
/// - the fixes of `no_card`, `bad_ref`, `bad_request` and `busy` at the command each say one of them.
#[test]
fn a_reads_fix_asks_for_no_key() {
    let keyed = |said: &str| {
        ["under a new key", "under the same key", "Idempotency-Key"]
            .iter()
            .any(|key| said.contains(key))
    };

    for code in READ {
        let read = fix(&Open::Known(code), Endpoint::Read);
        let sent = fix(&Open::Known(code), Endpoint::Command);

        assert!(!keyed(read), "{code:?}: {read}");
        assert_eq!(
            keyed(sent),
            [Code::NoCard, Code::BadRef, Code::BadRequest, Code::Busy].contains(&code),
            "{code:?}: {sent}"
        );
    }
}

/// A fix is true at both doors, the command line's and HTTP's, so no fix names what one door alone has: a header, a method or a path.
///
/// Scenario: the fix of each code that this program knows is read at each endpoint.
///
/// Expected behavior:
/// - no fix names `Idempotency-Key`, `Authorization`, `Bearer`, a header, `GET`, `POST` or a path of `/v1/`.
#[test]
fn no_fix_names_a_header_a_method_or_a_path() {
    let doors = [
        "Idempotency-Key",
        "Authorization",
        "Bearer",
        "header",
        "GET ",
        "POST ",
        "/v1/",
    ];

    for code in CODES {
        for endpoint in ENDPOINTS {
            let said = fix(&Open::Known(code), endpoint);

            for door in doors {
                assert!(!said.contains(door), "{code:?} {endpoint:?}: {said}");
            }
        }
    }
}

/// A code that a newer program wrote, which this program does not know, is reported.
///
/// Scenario: the fix of a code that no program of this version knows is read at each endpoint.
///
/// Expected behavior:
/// - each says to report the refusal, with the request that met it.
#[test]
fn a_code_that_this_program_does_not_know_is_reported() {
    let newer: Open<Code> = serde_json::from_str("\"not_thought_of_yet\"").unwrap();

    for endpoint in ENDPOINTS {
        assert_eq!(
            fix(&newer, endpoint),
            "Report the refusal, with the request that met it."
        );
    }
}
