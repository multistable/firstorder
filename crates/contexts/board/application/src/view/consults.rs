// SPDX-License-Identifier: Apache-2.0
//! What a card's view tells of a question that a build asked an investigation: the question, who asked it and when, and how it was settled, with the comment that answered it where one did.

use board_domain::{Consult, ConsultSettling};
use hidden_text::hides;
use wire::board::{self as published, ConsultId};

/// Returns the view of `consult`, whose id is `id`: whole, to every reader, since no turn whose words are held may ask one. An answer may be held, so it is named by its comment alone, whose own view shows its words or leaves them out.
pub(super) fn consult_view((id, consult): (ConsultId, Consult)) -> published::ConsultView {
    let view = published::ConsultView {
        consult: id,
        asker: consult.asker,
        at: consult.at,
        question_hides: hides(&consult.question),
        question: consult.question,
        settled: None,
        settled_at: consult.settled.as_ref().map(|settled| settled.at),
        why: None,
        comment: None,
    };
    match consult.settled.map(|settled| settled.how) {
        None => view,
        Some(ConsultSettling::Unanswered { why }) => published::ConsultView {
            settled: Some(published::ConsultSettling::Unanswered.into()),
            why: Some(why),
            ..view
        },
        Some(ConsultSettling::CardClosed) => published::ConsultView {
            settled: Some(published::ConsultSettling::CardClosed.into()),
            ..view
        },
        Some(ConsultSettling::Answered { comment }) => published::ConsultView {
            settled: Some(published::ConsultSettling::Answered.into()),
            comment: Some(comment),
            ..view
        },
    }
}
