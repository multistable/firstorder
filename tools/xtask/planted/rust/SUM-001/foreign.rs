// SPDX-License-Identifier: Apache-2.0
//! No fault: a foreign set's case may ask for the `..`, and another crate's set is named by its full path.

fn foreign(error: &kube::Error) -> bool {
    match error {
        kube::Error::Api { status, .. } => status.is_empty(),
        _ => false,
    }
}

fn ordered(order: std::cmp::Ordering) -> bool {
    matches!(order, Ordering::Less)
}

fn missing(error: &std::io::Error) -> bool {
    matches!(error.kind(), std::io::ErrorKind::NotFound)
}

fn items(value: serde_json::Value) -> usize {
    if let serde_json::Value::Array(items) = value { items.len() } else { 0 }
}
