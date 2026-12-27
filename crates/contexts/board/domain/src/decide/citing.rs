// SPDX-License-Identifier: Apache-2.0
//! Citations as commands make them: a turn's, judged in a citation's own order before the act that it allows; and a person's, which only has to stand on the card, since a person acts by their own right.

use wire::Code;
use wire::board::{CommentId, Role};

use super::who::{Refused, refuse};
use crate::card::{Card, Comment, Standing};
use crate::citation::{Cited, judge_citation};
use crate::given::{Author, Given};
use crate::moves::{Citing, said};

/// Judges a turn's citation of `comment` for a move into `to`, in a citation's own order, and returns it as the agent's table reads it.
pub(super) fn cite(
    card: &Card,
    comment: CommentId,
    to: Role,
    given: &Given,
) -> Result<Citing, Refused> {
    let cited = standing(card, comment).map(|words| Cited {
        author: words.author,
        by: given.cited.unwrap_or(Author::Agent),
        at: words.at,
    });
    judge_citation(
        to,
        cited.as_ref(),
        &card.withdrawers(),
        card.brief.map(|brief| brief.at),
    )
    .map_err(|code| citation_refusal(code, to))?;
    let by = cited.map_or(Author::Agent, |cited| cited.by);
    Ok(Citing {
        comment,
        author: cited.map_or(card.reporter, |cited| cited.author),
        by,
    })
}

/// Refuses a person's citation of a comment that is not on the card, or was withdrawn. A person acts by their own right, so their words need no other judgement, but nothing that a command names is written unchecked.
///
/// # Errors
///
/// Returns `not_on_card` where `cites` names no comment that stands on the card.
pub(super) fn on_card(card: &Card, cites: Option<CommentId>) -> Result<(), Refused> {
    match cites {
        Some(comment) if standing(card, comment).is_none() => {
            Err(refuse(Code::NotOnCard, sentence(Code::NotOnCard)))
        }
        Some(_) | None => Ok(()),
    }
}

/// Returns the comment `comment` of the card, while it stands.
fn standing(card: &Card, comment: CommentId) -> Option<&Comment> {
    card.comments
        .get(&comment)
        .filter(|words| words.standing == Standing::Stands)
}

/// The sentence of each refusal that a citation gives, with `{to}` for the role that the move enters.
const CITATION_SENTENCES: &[(Code, &str)] = &[
    (
        Code::NotCitable,
        "A move into {to} takes no citation: only a move into waiting to start or dropped does.",
    ),
    (
        Code::NotOnCard,
        "The cited comment is not on the card, or was withdrawn.",
    ),
    (
        Code::NotAPerson,
        "The cited words are no person's, and only a person's words allow the move.",
    ),
    (
        Code::BeforeBrief,
        "The cited words came before the card's brief, which they would answer: cite words written after it.",
    ),
    (
        Code::NotAnEngineer,
        "The cited words are not an engineer's, and only an engineer's accept a card.",
    ),
    (
        Code::NotTheReporter,
        "The cited words are neither the reporter's nor the owner's of the card, and only theirs drop it.",
    ),
];

/// Returns the refusal of a citation for a move into `to`, with its sentence.
pub(super) fn citation_refusal(code: Code, to: Role) -> Refused {
    refuse(code, &sentence(code).replace("{to}", said(to)))
}

/// Returns the refusal of a waiver's citation, with its sentence: a waiver cites an engineer's words, or an owner's, wherever they stand on the card.
pub(super) fn waiver_refusal(code: Code) -> Refused {
    if code == Code::NotAnEngineer {
        return refuse(
            code,
            "The cited words are not an engineer's, and only an engineer's words waive a check.",
        );
    }
    refuse(code, sentence(code))
}

/// Returns the sentence of a citation's refusal of `code`, with `{to}` for the role that the move enters.
fn sentence(code: Code) -> &'static str {
    CITATION_SENTENCES
        .iter()
        .find(|(known, _)| *known == code)
        .map_or("The citation is refused.", |(_, sentence)| sentence)
}
