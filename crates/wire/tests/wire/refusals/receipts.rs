// SPDX-License-Identifier: Apache-2.0
//! A receipt, which keeps what a command was answered, against `contracts/receipt.json`: what it was committed as, or a refusal that it meets again.

use firstorder_wire::board::Receipt;
use firstorder_wire::{Code, Open, Refusal, Sample};
use serde_json::json;

use crate::contracts::{RECEIPT, admits, schema};

/// A receipt reads back as it was written, its contract admits it, and it answers what it holds.
///
/// Scenario: a committed command's receipt and a refused one's, the samples, are each written, checked against the contract, read again, and asked their answer.
///
/// Expected behavior:
/// - each is admitted by the contract and reads as the one that was written;
/// - the first answers its card, revision and lines, and the second its refusal, `stale`.
#[test]
fn a_receipt_reads_back_and_answers_what_it_holds() {
    let contract = schema(RECEIPT);
    let samples = Receipt::samples();
    let written: Vec<_> = samples
        .iter()
        .map(|receipt| serde_json::to_value(receipt).unwrap())
        .collect();

    for (value, receipt) in written.iter().zip(&samples) {
        assert!(admits(&contract, value), "{value}");
        assert_eq!(
            &serde_json::from_value::<Receipt>(value.clone()).unwrap(),
            receipt
        );
    }
    assert_eq!(
        written[0],
        json!({"committed": {"card": "00000000-0000-0000-0000-000000000001", "revision": 3, "seqs": [7, 8]}})
    );
    assert_eq!(
        samples[1]
            .clone()
            .answer()
            .map_err(|refusal| refusal.code()),
        Err(Open::Known(Code::Stale))
    );
}

/// A refusal that is worth trying again is never a receipt, neither made nor read.
///
/// Scenario: a receipt is asked for of a `busy` refusal and of a `key_reused` one; then a receipt that holds a `busy` refusal is read from JSON that its contract admits.
///
/// Expected behavior:
/// - none is made of `busy`, and one of `key_reused`;
/// - the written one does not read.
#[test]
fn a_refusal_worth_trying_again_is_never_a_receipt() {
    let busy = Refusal::new(Code::Busy, "The store did not answer in time.");
    let written = json!({"refused": serde_json::to_value(&busy).unwrap()});

    assert_eq!(Receipt::refused(busy), None);
    assert!(Receipt::refused(Refusal::new(Code::KeyReused, "Refused.")).is_some());
    assert!(admits(&schema(RECEIPT), &written));
    assert!(serde_json::from_value::<Receipt>(written).is_err());
}
