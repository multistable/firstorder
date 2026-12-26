// SPDX-License-Identifier: Apache-2.0
//! An amount of money as a policy file writes it: a count of US dollars, a whole number, or, where it has cents, a decimal between quotes.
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

/// Reads an amount of money that a policy file writes.
///
/// # Errors
///
/// Refuses a number under nothing, a bare fraction, a text that is no decimal with one or two digits after its point, an amount past the greatest that [`UsdMicros`] holds, and any other value.
pub(super) fn dollars<'de, D: Deserializer<'de>>(written: D) -> Result<UsdMicros, D::Error> {
    written.deserialize_any(Amount)
}

/// Reads an amount from a whole number or from a decimal's text.
struct Amount;

impl Visitor<'_> for Amount {
    type Value = UsdMicros;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "US dollars: a whole number, as `2`, or a decimal between quotes, as `\"1.50\"`",
        )
    }

    fn visit_i64<E: Error>(self, dollars: i64) -> Result<UsdMicros, E> {
        let whole = u64::try_from(dollars).map_err(|_| {
            E::custom(format!(
                "`{dollars}` is no amount of money: an amount is never under nothing."
            ))
        })?;
        self.visit_u64(whole)
    }

    fn visit_u64<E: Error>(self, dollars: u64) -> Result<UsdMicros, E> {
        amount(dollars, 0).ok_or_else(|| E::custom(too_great(&dollars.to_string())))
    }

    fn visit_f64<E: Error>(self, _: f64) -> Result<UsdMicros, E> {
        Err(E::custom(
            "A bare fraction is not exact: write an amount with cents between quotes, as `\"1.50\"`.",
        ))
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<UsdMicros, E> {
        let (whole, cents) = decimal(text).ok_or_else(|| {
            E::custom(format!(
                "`\"{text}\"` is no amount of money: write a whole number of US dollars without quotes, as `2`, or a decimal with one or two digits after its point between quotes, as `\"1.50\"`."
            ))
        })?;
        whole
            .parse()
            .ok()
            .and_then(|whole| amount(whole, cents))
            .ok_or_else(|| E::custom(too_great(text)))
    }
}

/// Returns the digits before the point of `text` and the cents after it, or none where `text` is no digits, a point, and one digit or two.
fn decimal(text: &str) -> Option<(&str, u64)> {
    let (whole, after) = text.split_once('.')?;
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

/// Returns the sentence of `written`, an amount past the greatest that is held, which names the greatest that a file can write.
fn too_great(written: &str) -> String {
    let greatest = GREATEST_EXACT / MICROS_A_CENT;
    let (dollars, cents) = (greatest / CENTS_A_DOLLAR, greatest % CENTS_A_DOLLAR);
    format!("`{written}` is too great an amount: the greatest is `\"{dollars}.{cents:02}\"`.")
}
