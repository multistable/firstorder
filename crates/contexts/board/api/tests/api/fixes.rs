// SPDX-License-Identifier: Apache-2.0
//! Each refusal's own fix, at each endpoint, for the codes that no request meets over HTTP today and for what every code's fix may not say.

use firstorder_board_api::fix;
use firstorder_http::testing::of_http_alone;
use serde_json::json;
use wire::endpoints::{
    ASKS_AT, Address, BOARD_AT, BOARDS_AT, CARD_AT, CARDS_AT, COMMAND_AT, CREATE_AT, FEED_AT,
    POLICY_AT, SETTINGS_AT, TAG_AT, TAGS_AT,
};
use wire::{Code, Open};

/// The codes that no request to the board's endpoints meets today: those of the command line alone; those of the board's that neither a laptop's session nor an automation meets, or that each meets only past a refusal that it meets first, `person_only` or `not_permitted`; an object's write's, `already_exists`, `managed_elsewhere` and `invalid`, since none of them takes a write of the settings yet; those of a plan, which no endpoint takes yet; those that flow's endpoints alone refuse with, `no_pool`, `no_turn` and `holds_nul`, whose fixes are flow's; and `away`, which `serve` refuses with as it starts, and the command line where its server does not answer, and no endpoint. Of the codes of a pause, `already_paused` and `not_paused` are met by a person alone, whom no endpoint takes a command from yet, and each says already what that person does.
const UNMET: &[Code] = &[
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
    Code::NoPool,
    Code::NoTurn,
    Code::HoldsNul,
    Code::TagConflict,
    Code::OverCap,
    Code::Away,
    Code::Held,
    Code::NotLive,
    Code::PersonAcceptance,
    Code::TooLong,
    Code::AddressTaken,
    Code::DatabaseDown,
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
    Code::CriterionNumberReused,
    Code::TypeUnknown,
    Code::DecisionUnknown,
    Code::BudgetOverCeiling,
    Code::PieceAlreadyCut,
    Code::AlreadyExists,
    Code::AnswerLost,
    Code::ManagedElsewhere,
    Code::Invalid,
    Code::Usage,
];

/// The codes that a read can meet, of a card, of a page of the open cards, of the asks that wait or of the feed, of an organisation's settings, of its boards, of its tags or of its policy: a token's, an organisation's, what the caller may not read, a card or an object named, a query, and a store's.
const READ: &[Code] = &[
    Code::NotSignedIn,
    Code::TokenEnded,
    Code::NoOrganisation,
    Code::NotPermitted,
    Code::BadRef,
    Code::NoCard,
    Code::NoObject,
    Code::NewerCard,
    Code::BadRequest,
    Code::Busy,
    Code::Bug,
];

/// The addresses at which the board's endpoints are mounted.
const ENDPOINTS: [Address; 12] = [
    CARDS_AT,
    ASKS_AT,
    CREATE_AT,
    COMMAND_AT,
    CARD_AT,
    FEED_AT,
    SETTINGS_AT,
    BOARDS_AT,
    BOARD_AT,
    TAGS_AT,
    TAG_AT,
    POLICY_AT,
];

/// A code that none of the board's endpoints refuses with today says so, at each endpoint, and no other code's fix does: each has its own.
///
/// Scenario: the fix of each code that this program knows is read at each endpoint.
///
/// Expected behavior:
/// - the codes of [`UNMET`] say that no endpoint of the board's refuses with them today, and to report the refusal;
/// - no other code's fix says so.
#[test]
fn a_code_that_no_endpoint_meets_says_so_and_no_other_does() {
    let unmet = "No endpoint of the board's refuses with this code today: report the refusal, with the request that met it.";

    for &code in Code::ALL {
        for endpoint in ENDPOINTS {
            let said = fix(&Open::Known(code), endpoint.method);

            assert_eq!(said == unmet, UNMET.contains(&code), "{code:?} {endpoint}");
        }
    }
}

/// A read's fix asks for no command's key, since a read takes none, though the same code's fix at a command asks for one.
///
/// Scenario: the fix of each code that a read can meet is read at `GET /v1/orgs/{org}/cards/{card}` and at `POST /v1/orgs/{org}/cards/{card}/{command}`.
///
/// Expected behavior:
/// - no fix of the read says `under a new key`, `under the same key` or `Idempotency-Key`;
/// - the fixes of `no_card`, `not_permitted`, `bad_ref`, `bad_request` and `busy` at the command each say one of them.
#[test]
fn a_reads_fix_asks_for_no_key() {
    let keyed = |said: &str| {
        ["under a new key", "under the same key", "Idempotency-Key"]
            .iter()
            .any(|key| said.contains(key))
    };

    for &code in READ {
        let read = fix(&Open::Known(code), CARD_AT.method);
        let sent = fix(&Open::Known(code), COMMAND_AT.method);

        assert!(!keyed(read), "{code:?}: {read}");
        assert_eq!(
            keyed(sent),
            [
                Code::NoCard,
                Code::NotPermitted,
                Code::BadRef,
                Code::BadRequest,
                Code::Busy
            ]
            .contains(&code),
            "{code:?}: {sent}"
        );
    }
}

/// A fix is true at both doors, the command line's and HTTP's, so the fix of no code names what one door alone has: a header, a method or a path.
///
/// Scenario: the fix of each code that this program knows is read at each endpoint, and is held to the rule that every endpoint's fix is, under a code of which the rule excepts nothing, `busy`.
///
/// Expected behavior:
/// - no fix names any of what the rule lists.
#[test]
fn no_fix_names_a_header_a_method_or_a_path() {
    for &code in Code::ALL {
        for endpoint in ENDPOINTS {
            let said = fix(&Open::Known(code), endpoint.method);
            let answer = json!({ "error": { "code": Code::Busy }, "fix": said });

            assert_eq!(of_http_alone(&answer), None, "{code:?} {endpoint}: {said}");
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
            fix(&newer, endpoint.method),
            "Report the refusal, with the request that met it."
        );
    }
}
