// SPDX-License-Identifier: Apache-2.0
//! The table of links: what a unit keeps of a card's links as it writes their lines, the cards that hold a link to an address, and the rows that a replay compares with each card's fold.

use std::collections::BTreeSet;

use board_ports::{Failure, Line};
use pg::{Bound, Transaction};
use serde_json::Value;
use uuid::Uuid;
use wire::Open;
use wire::board::{CardId, LinkAdded, Target};
use wire::log::Event;

use crate::failures::{of, read};

/// A link as the table keeps it: its id, its target's form and its target's locator.
pub(crate) type KeptLink = (Uuid, String, String);

/// Returns whether `event` changes a card's links, and so is a card's alone.
pub(crate) const fn changes(event: &Event) -> bool {
    if let Event::LinkAdded(_) | Event::LinkRemoved(_) = event {
        return true;
    }
    false
}

/// Keeps what `line` changes of its card's links, in the unit that writes it, in the organisation `org`: the row of the link that a `link.added` adds, written over a row of the same id as the fold writes over it, and no row of the link that a `link.removed` removes. A line that names no card changes none.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the link's target would be written with no form or no locator; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep(unit: &mut Transaction, org: &str, line: &Line) -> Result<(), Failure> {
    let Some(card) = line.card.map(CardId::as_uuid) else {
        return Ok(());
    };
    if let Event::LinkAdded(added) = &line.event {
        let (id, form, locator) = row(added)?;
        sqlx::query!(
            "INSERT INTO links (org, card, link, form, locator) VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (org, card, link)
            DO UPDATE SET form = EXCLUDED.form, locator = EXCLUDED.locator",
            org,
            card,
            id,
            form,
            locator
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
    }
    if let Event::LinkRemoved(removed) = &line.event {
        sqlx::query!(
            "DELETE FROM links WHERE org = $1 AND card = $2 AND link = $3",
            org,
            card,
            removed.link.as_uuid()
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
    }
    Ok(())
}

/// Returns the cards of the organisation that `database` is bound to that hold a link to the address `address`, each once, in the order of their ids, as the port's `linked` says: the statement reads the organisation's rows of the links, and the cards are ordered here, where no plan of the server's can change it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a card's id does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn linked(database: &Bound, address: &str) -> Result<Vec<CardId>, Failure> {
    let (form, locator) = target(&Open::Known(Target::Address(address.to_owned())))?;
    let mut reading = database.begin().await.map_err(read)?;
    let rows = sqlx::query_scalar!(
        "SELECT card FROM links WHERE org = $1 AND form = $2 AND locator = $3",
        database.key().as_str(),
        form,
        locator
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    let cards: BTreeSet<Uuid> = rows.into_iter().collect();
    Ok(cards.into_iter().map(CardId::from_uuid).collect())
}

/// Returns the rows that the links of a card's fold, `links`, would be kept as.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a link's target would be written with no form or no locator.
pub(crate) fn rows<'a>(
    links: impl Iterator<Item = &'a LinkAdded>,
) -> Result<BTreeSet<KeptLink>, Failure> {
    links.map(row).collect()
}

/// Returns the row that `added` is kept as.
fn row(added: &LinkAdded) -> Result<KeptLink, Failure> {
    let (form, locator) = target(&added.target)?;
    Ok((added.link.as_uuid(), form, locator))
}

/// Returns `target`'s form and its locator as a line writes them: the locator as the text of its JSON, whatever its form, so that every address is kept, a null character as its escape, and no locator reads as another form's.
fn target(target: &Open<Target>) -> Result<(String, String), Failure> {
    let unwritten = || {
        Failure::Corrupt("A link's target would be written with no form or no locator.".to_owned())
    };
    let written = serde_json::to_value(target).map_err(|_| unwritten())?;
    let form = written
        .get("form")
        .and_then(Value::as_str)
        .ok_or_else(unwritten)?;
    let locator = written.get("locator").ok_or_else(unwritten)?;
    Ok((form.to_owned(), locator.to_string()))
}
