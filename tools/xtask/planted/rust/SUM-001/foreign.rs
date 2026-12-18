// SPDX-License-Identifier: Apache-2.0
//! No fault: a foreign set's case may ask for the `..`, and `std`'s are not ours.

fn foreign(error: &kube::Error) -> bool {
    match error {
        kube::Error::Api { status, .. } => status.is_empty(),
        _ => false,
    }
}

fn ordered(order: std::cmp::Ordering) -> bool {
    matches!(order, Ordering::Less)
}
