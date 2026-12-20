// SPDX-License-Identifier: Apache-2.0
//! The rows of the table of yes and no, as the page writes them: from intake, and from waiting for a yes.

/// What each way out of intake meets from each sort of caller of [`super::columns`], in their order: the kinds of what it writes, joined by `+`, and after `=` the decision that the card holds after it; else its refusal's code; `-` where the caller cannot send it. A row whose name ends in a state is sent after the act that [`super::state`] gives it.
pub(super) const FROM_INTAKE: &[(&str, &str)] = &[
    (
        "accept",
        "card.accepted=accepted not_yours card.accepted=accepted person_only person_only person_only person_only card.accepted=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "accept, after a yes",
        "duplicate not_yours duplicate person_only person_only person_only person_only duplicate not_an_engineer not_yours not_yours",
    ),
    (
        "accept, after a no",
        "card.accepted=accepted not_yours card.accepted=accepted person_only person_only person_only person_only person_only not_an_engineer not_yours not_yours",
    ),
    (
        "decline",
        "card.declined=declined not_yours card.declined=declined person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "decline, after a yes",
        "card.declined=declined not_yours card.declined=declined person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "decline, after a no",
        "duplicate not_yours duplicate person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "move into waiting to start",
        "card.moved+card.assigned=accepted not_yours card.moved+card.assigned=accepted person_only person_only person_only person_acceptance card.moved+card.assigned=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "move into waiting to start, after a yes",
        "card.moved+card.assigned=accepted not_yours card.moved+card.assigned=accepted person_only person_only person_only person_acceptance card.moved+card.assigned=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "move into waiting to start, after a no",
        "card.moved+card.assigned=accepted not_yours card.moved+card.assigned=accepted person_only person_only person_only person_acceptance person_acceptance not_an_engineer not_yours not_yours",
    ),
    (
        "move into waiting for a yes",
        "card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited no_brief not_citable not_citable not_yours not_yours",
    ),
    (
        "move into working or landing",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited before_acceptance not_citable not_citable not_yours not_yours",
    ),
    (
        "move into needs a person",
        "card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited before_acceptance not_citable not_citable not_yours not_yours",
    ),
    (
        "move into awaiting sign-off",
        "card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited card.moved+card.assigned=awaited not_yours card.moved+card.assigned=awaited platform_column not_citable not_citable not_yours not_yours",
    ),
    (
        "move into done",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited platform_column not_citable not_citable not_yours not_yours",
    ),
    (
        "move into dropped",
        "card.moved=declined card.moved=awaited card.moved=awaited person_only person_only person_only person_column not_the_reporter card.moved=awaited not_yours not_yours",
    ),
    (
        "move into dropped, after a yes",
        "card.moved=declined card.moved=accepted card.moved=accepted person_only person_only person_only person_column not_the_reporter card.moved=accepted not_yours not_yours",
    ),
    (
        "move into dropped, after a no",
        "card.moved=declined card.moved=declined card.moved=declined person_only person_only person_only person_column not_the_reporter card.moved=declined not_yours not_yours",
    ),
    (
        "close as merged",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as data",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as answer",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as duplicate",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as not planned",
        "before_acceptance not_yours before_acceptance before_acceptance not_yours before_acceptance not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "the platform's accepted",
        "- - - - - - - - - - before_acceptance",
    ),
    (
        "the platform's accepted, after a yes",
        "- - - - - - - - - - card.moved+card.assigned=accepted",
    ),
    (
        "the platform's accepted, after a no",
        "- - - - - - - - - - before_acceptance",
    ),
    (
        "the platform's declined",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's declined, after a yes",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's declined, after a no",
        "- - - - - - - - - - card.moved=declined",
    ),
    (
        "the platform's duplicate",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's withdrawn",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's pull_opened",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's pull_opened, a person holding the card",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's last_merged",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's last_merged, a person holding the card",
        "- - - - - - - - - - card.moved=awaited",
    ),
];

/// What each way out of waiting for a yes meets, as [`FROM_INTAKE`] writes it: the card came there by ada's move, and so has its engineer.
pub(super) const FROM_WAITING: &[(&str, &str)] = &[
    (
        "accept",
        "card.accepted=accepted not_yours card.accepted=accepted person_only person_only person_only person_only card.accepted=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "accept, after a yes",
        "duplicate not_yours duplicate person_only person_only person_only person_only duplicate not_an_engineer not_yours not_yours",
    ),
    (
        "accept, after a no",
        "card.accepted=accepted not_yours card.accepted=accepted person_only person_only person_only person_only person_only not_an_engineer not_yours not_yours",
    ),
    (
        "decline",
        "card.declined=declined not_yours card.declined=declined person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "decline, after a yes",
        "card.declined=declined not_yours card.declined=declined person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "decline, after a no",
        "duplicate not_yours duplicate person_only person_only person_only person_only person_only person_only not_yours not_yours",
    ),
    (
        "move into waiting to start",
        "card.moved=accepted not_yours card.moved=accepted person_only person_only person_only person_acceptance card.moved=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "move into waiting to start, after a yes",
        "card.moved=accepted not_yours card.moved=accepted person_only person_only person_only person_acceptance card.moved=accepted not_an_engineer not_yours not_yours",
    ),
    (
        "move into waiting to start, after a no",
        "card.moved=accepted not_yours card.moved=accepted person_only person_only person_only person_acceptance person_acceptance not_an_engineer not_yours not_yours",
    ),
    (
        "move into intake",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited person_column not_citable not_citable not_yours not_yours",
    ),
    (
        "move into working or landing",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited before_acceptance not_citable not_citable not_yours not_yours",
    ),
    (
        "move into needs a person",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited before_acceptance not_citable not_citable not_yours not_yours",
    ),
    (
        "move into awaiting sign-off",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited platform_column not_citable not_citable not_yours not_yours",
    ),
    (
        "move into done",
        "card.moved=awaited not_yours card.moved=awaited card.moved=awaited not_yours card.moved=awaited platform_column not_citable not_citable not_yours not_yours",
    ),
    (
        "move into dropped",
        "card.moved=declined card.moved=awaited card.moved=awaited person_only person_only person_only person_column not_the_reporter card.moved=awaited not_yours not_yours",
    ),
    (
        "move into dropped, after a yes",
        "card.moved=declined card.moved=accepted card.moved=accepted person_only person_only person_only person_column not_the_reporter card.moved=accepted not_yours not_yours",
    ),
    (
        "move into dropped, after a no",
        "card.moved=declined card.moved=declined card.moved=declined person_only person_only person_only person_column not_the_reporter card.moved=declined not_yours not_yours",
    ),
    (
        "close as merged",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as data",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as answer",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as duplicate",
        "card.closed=awaited not_yours card.closed=awaited card.closed=awaited not_yours card.closed=awaited not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "close as not planned",
        "before_acceptance not_yours before_acceptance before_acceptance not_yours before_acceptance not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "the platform's accepted",
        "- - - - - - - - - - before_acceptance",
    ),
    (
        "the platform's accepted, after a yes",
        "- - - - - - - - - - card.moved=accepted",
    ),
    (
        "the platform's accepted, after a no",
        "- - - - - - - - - - before_acceptance",
    ),
    (
        "the platform's declined",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's declined, after a yes",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's declined, after a no",
        "- - - - - - - - - - card.moved=declined",
    ),
    (
        "the platform's duplicate",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's withdrawn",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's pull_opened",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's pull_opened, a person holding the card",
        "- - - - - - - - - - card.moved=awaited",
    ),
    (
        "the platform's last_merged",
        "- - - - - - - - - - no_such_move",
    ),
    (
        "the platform's last_merged, a person holding the card",
        "- - - - - - - - - - card.moved=awaited",
    ),
];
