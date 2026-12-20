// SPDX-License-Identifier: Apache-2.0
//! Which requests for changes stand on a pull, as law 3 of landing's page states: each reviewer's last review stands, and a dismissal takes a request for changes back only where a person who may write to the repository made it.

use wire::landing::{Account, Dismissal, Review, Rights, Was};

/// Returns the people whose request for changes stands on a pull whose reviews, oldest first, are `reviews`, in the order of each one's first review.
pub(crate) fn changes_asked(reviews: &[Review]) -> Vec<Account> {
    let mut reviewers: Vec<&Account> = Vec::new();
    for review in reviews {
        if !reviewers.contains(&review.by()) {
            reviewers.push(review.by());
        }
    }
    reviewers
        .into_iter()
        .filter(|reviewer| match reviewer {
            Account::Person(_) => reviews
                .iter()
                .rev()
                .find(|review| review.by() == *reviewer)
                .is_some_and(asks_changes),
            Account::Bot(_) => false,
        })
        .cloned()
        .collect()
}

/// Whether `review`, a reviewer's last, leaves a request for changes standing: one that asks for changes, and a dismissal that did not take one back.
fn asks_changes(review: &Review) -> bool {
    match review {
        Review::Approved { by: _ } => false,
        Review::ChangesAsked { by: _ } => true,
        Review::Dismissed { by: _, dismissal } => !taken_back(dismissal.as_ref()),
    }
}

/// Whether a dismissal took back what it dismissed: an approval, by anyone; a request for changes, by a person with the right to write. One whose maker or matter the forge did not say takes nothing back, so it counts as a request for changes that stands.
fn taken_back(dismissal: Option<&Dismissal>) -> bool {
    let Some(dismissal) = dismissal else {
        return false;
    };
    match dismissal.was {
        Was::Approved => true,
        Was::ChangesAsked => match &dismissal.by {
            Account::Person(_) => match dismissal.rights {
                Rights::Write => true,
                Rights::Read | Rights::Outside => false,
            },
            Account::Bot(_) => false,
        },
    }
}
