// SPDX-License-Identifier: Apache-2.0
//! How a card's consults fold: each stands from the line that asks it until the line that settles it, which says that a comment answers it, or that it went unanswered, or closes the card.

use wire::board::{ConsultAsked, ConsultUnanswered, HandoverGiven};
use wire::log::Entry;

use crate::card::{Card, Consult, ConsultSettled, ConsultSettling};

/// Folds the consult that `asked`, the payload of `entry`, puts on the card.
pub(super) fn asked(card: &mut Card, asked: &ConsultAsked, entry: &Entry) {
    let consult = Consult {
        asker: entry.actor,
        at: entry.at,
        question: asked.question.clone(),
        settled: None,
    };
    card.consults.insert(asked.consult, consult);
}

/// Folds that a consult of the card went unanswered, as `unanswered`, the payload of `entry`, says. One that is settled already stays as it is.
pub(super) fn unanswered(card: &mut Card, unanswered: &ConsultUnanswered, entry: &Entry) {
    if let Some(consult) = card.consults.get_mut(&unanswered.consult) {
        let why = unanswered.why.clone();
        settle(consult, entry, ConsultSettling::Unanswered { why });
    }
}

/// Folds that a comment answers a consult of the card, as `given`, the payload of `entry`, says. One that is settled already stays as it is.
pub(super) fn answered(card: &mut Card, given: &HandoverGiven, entry: &Entry) {
    if let Some(consult) = card.consults.get_mut(&given.consult) {
        let comment = given.comment;
        settle(consult, entry, ConsultSettling::Answered { comment });
    }
}

/// Folds that `entry` closes the card, which settles the consult that stands on it: nothing asks it again, though the card is opened again.
pub(super) fn card_closed(card: &mut Card, entry: &Entry) {
    for consult in card.consults.values_mut() {
        settle(consult, entry, ConsultSettling::CardClosed);
    }
}

/// Settles `consult` as `how` says, at the time of `entry`, where it stands.
fn settle(consult: &mut Consult, entry: &Entry, how: ConsultSettling) {
    consult
        .settled
        .get_or_insert(ConsultSettled { at: entry.at, how });
}
