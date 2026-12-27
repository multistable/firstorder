// SPDX-License-Identifier: Apache-2.0
//! An amount of money as a policy file writes it: a count of US dollars, more than nothing, in the one form that it has. A whole number of dollars is a bare whole number, as `2`. An amount with cents stands between quotes, its dollars with no leading zero but the one of `"0.05"`, and exactly two digits after its point, as `"1.50"`.
//!
//! A form that is read once is read for good, since a policy that was kept with it must still read. So each amount has one form, and a refusal says which.
//!
//! A bare fraction of TOML is a binary one, which holds few amounts exactly, so it is refused, and no amount passes through one on its way.

use std::fmt::{self, Formatter};

use serde::Deserializer;
use serde::de::{Error, Visitor};

use crate::board::GREATEST_EXACT;
use crate::flow::UsdMicros;

/// How many millionths of a US dollar a cent is.
const MICROS_A_CENT: u64 = 10_000;

/// How many cents a US dollar is.
const CENTS_A_DOLLAR: u64 = 100;

/// The two forms of an amount, as a refusal tells a person to write one.
const FORMS: &str = "a whole number of US dollars with no point and no quotes, as `2`, or an amount with cents between quotes, with exactly two digits after its point, as `\"1.50\"`";

/// Reads an amount of money that a policy file writes, which is more than nothing.
///
/// # Errors
///
/// Refuses each value that is not an amount in its one form, saying what to write: nothing and less, a bare fraction, a text that is no amount or is one in another form, an amount past the greatest that [`UsdMicros`] holds, and any other value.
pub(super) fn dollars<'de, D: Deserializer<'de>>(written: D) -> Result<UsdMicros, D::Error> {
    match written.deserialize_any(Amount) {
        Ok(read) => read.map_err(D::Error::custom),
        // The value is of another kind, or a number too long for the reader of TOML to hand over, whose own words say nothing of what to write.
        Err(_) => Err(D::Error::custom(format!(
            "This is no amount of money that a policy can hold: write {FORMS}."
        ))),
    }
}

/// Reads an amount from a whole number or from a text, or says what is wrong with it.
struct Amount;

impl Visitor<'_> for Amount {
    type Value = Result<UsdMicros, String>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(FORMS)
    }

    fn visit_i64<E: Error>(self, dollars: i64) -> Result<Self::Value, E> {
        Ok(whole(dollars.into()))
    }

    fn visit_u64<E: Error>(self, dollars: u64) -> Result<Self::Value, E> {
        Ok(whole(dollars.into()))
    }

    fn visit_i128<E: Error>(self, dollars: i128) -> Result<Self::Value, E> {
        Ok(whole(dollars))
    }

    fn visit_f64<E: Error>(self, _: f64) -> Result<Self::Value, E> {
        Ok(Err(format!("A bare fraction is not exact: write {FORMS}.")))
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<Self::Value, E> {
        Ok(quoted(text))
    }
}

/// Returns the amount of `dollars` US dollars, or what is wrong with it.
fn whole(dollars: i128) -> Result<UsdMicros, String> {
    if dollars <= 0 {
        return Err(nothing(&dollars.to_string()));
    }
    u64::try_from(dollars)
        .ok()
        .and_then(|dollars| amount(dollars, 0))
        .ok_or_else(|| too_great(&dollars.to_string()))
}

/// Returns the amount that `text`, which stands between quotes, writes in its one form, or what is wrong with it.
fn quoted(text: &str) -> Result<UsdMicros, String> {
    let written = format!("\"{text}\"");
    let (digits, cents) =
        digits(text).ok_or_else(|| format!("`{written}` is no amount of money: write {FORMS}."))?;
    let (dollars, read) = digits
        .parse()
        .ok()
        .and_then(|dollars| Some((dollars, amount(dollars, cents)?)))
        .ok_or_else(|| too_great(&written))?;
    if read == UsdMicros::default() {
        return Err(nothing(&written));
    }
    let form = form(dollars, cents);
    if form != written {
        return Err(format!(
            "`{written}` is not how this amount is written: write `{form}`."
        ));
    }
    Ok(read)
}

/// Returns the digits before the point of `text` and the cents after it, in whichever form the amount is written, or none where `text` is no digits, alone or with a point and one digit or two behind them.
fn digits(text: &str) -> Option<(&str, u64)> {
    let (whole, after) = text.split_once('.').unwrap_or((text, "00"));
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || !digits(after) {
        return None;
    }
    let written = after.parse().ok()?;
    match after.len() {
        1 => Some((whole, written * 10)),
        2 => Some((whole, written)),
        _ => None,
    }
}

/// Returns the amount of `dollars` US dollars and `cents` cents, or none past the greatest that is held.
fn amount(dollars: u64, cents: u64) -> Option<UsdMicros> {
    dollars
        .checked_mul(CENTS_A_DOLLAR)?
        .checked_add(cents)?
        .checked_mul(MICROS_A_CENT)
        .and_then(UsdMicros::new)
}

/// Returns the one form of the amount of `dollars` US dollars and `cents` cents, its quotes with it where it has cents.
fn form(dollars: u64, cents: u64) -> String {
    if cents == 0 {
        return dollars.to_string();
    }
    format!("\"{dollars}.{cents:02}\"")
}

/// Returns the sentence of `written`, an amount of nothing or less, which names the least that a file can write.
fn nothing(written: &str) -> String {
    let least = form(0, 1);
    format!(
        "`{written}` is no amount of money, which is more than nothing: write at least one cent, `{least}`."
    )
}

/// Returns the sentence of `written`, an amount past the greatest that is held, which names the greatest that a file can write.
fn too_great(written: &str) -> String {
    let greatest = GREATEST_EXACT / MICROS_A_CENT;
    let greatest = form(greatest / CENTS_A_DOLLAR, greatest % CENTS_A_DOLLAR);
    format!("`{written}` is too great an amount: write at most `{greatest}`.")
}
