// SPDX-License-Identifier: Apache-2.0
//! What the tests are given: bytes written in hexadecimal; the published values of a key of P-256 and of its signatures; the key service, answered in its place by the SDK's replay client; and a logger like the program's.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use aws_smithy_http_client::test_util::{ReplayEvent, StaticReplayClient};
use aws_smithy_types::body::SdkBody;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use firstorder_aws::{Chain, Credentials, Https, Key, Keys, Region};
use serde_json::Value;
use tracing::Level;
use tracing::subscriber::{DefaultGuard, set_default};
use tracing_subscriber::fmt::format::FmtSpan;

/// What a logger wrote.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A logger like the program's, of the thread that starts it until its lines are taken: it writes each line of every crate, at every level, and one for each span as it closes, without their times.
pub(crate) struct Logger {
    /// What it wrote.
    kept: Kept,
    /// What ends it.
    guard: DefaultGuard,
}

impl Logger {
    /// Starts one.
    pub(crate) fn start() -> Self {
        let kept = Kept::default();
        let writer = kept.clone();
        let logger = tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .without_time()
            .with_target(false)
            .with_max_level(Level::TRACE)
            .with_span_events(FmtSpan::CLOSE)
            .with_span_list(false)
            .with_writer(move || writer.clone())
            .finish();
        Self {
            kept,
            guard: set_default(logger),
        }
    }

    /// Ends it, and returns each line that it wrote.
    pub(crate) fn lines(self) -> Vec<Value> {
        drop(self.guard);
        let written = String::from_utf8(self.kept.0.lock().unwrap().clone()).unwrap();
        let lines = written.lines().map(serde_json::from_str);
        lines.collect::<Result<_, _>>().unwrap()
    }
}

/// Returns made-up credentials, which say that they are.
pub(crate) fn made_up_credentials() -> Credentials {
    Credentials::new("MADE-UP-KEY-ID".to_owned(), "made-up-secret".to_owned())
}

/// Returns a made-up key's name, an alias.
pub(crate) fn made_up_key() -> Key {
    Key::read("alias/made-up-key").unwrap()
}

/// Returns the key service of the region `eu-west-2`, asked with what `chain` finds, which `replay` answers in its place.
pub(crate) fn keys_answered_by(replay: &StaticReplayClient, chain: &Chain) -> Keys {
    Keys::new(
        &Region::read("eu-west-2").unwrap(),
        chain,
        &Https::answered_by(replay.clone()),
    )
}

/// Returns an answer of the key service with `status` and the JSON `body`, to any request.
pub(crate) fn answer(status: u16, body: &str) -> ReplayEvent {
    ReplayEvent::new(
        http::Request::builder()
            .uri("https://kms.eu-west-2.amazonaws.com/")
            .body(SdkBody::empty())
            .unwrap(),
        http::Response::builder()
            .status(status)
            .header("content-type", "application/x-amz-json-1.1")
            .body(SdkBody::from(body))
            .unwrap(),
    )
}

/// Returns `bytes` in base64, as the key service writes bytes in JSON.
pub(crate) fn base64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

/// Returns the bytes that `hex`, two hexadecimal digits a byte, writes.
pub(crate) fn bytes(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "{hex:?}");
    hex.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// The point of the key of P-256 that RFC 6979 publishes in its appendix A.2.5, its x and its y.
pub(crate) const RFC_6979_X: &str =
    "60fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6";
/// The point's y.
pub(crate) const RFC_6979_Y: &str =
    "7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299";

/// The SHA-256 of the message `sample`, which RFC 6979 signs in its appendix A.2.5.
pub(crate) const SAMPLE_DIGEST: &str =
    "af2bdbe1aa9b6ec1e2ade1d694f41fc71a831d0268e9891562113d8a62add1bf";

/// The signature with SHA-256 of `sample` that RFC 6979 publishes in its appendix A.2.5, its r and its s, each with its first bit set.
pub(crate) const SAMPLE_R: &str =
    "efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716";
/// Its s.
pub(crate) const SAMPLE_S: &str =
    "f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8";

/// The signature with SHA-256 of `test` that RFC 6979 publishes in its appendix A.2.5, its r and its s, the first with its first bit set and the second without.
pub(crate) const TEST_R: &str = "f1abb023518351cd71d881567b1ea663ed3efcf6c5132b354f28d3b0b7d38367";
/// Its s.
pub(crate) const TEST_S: &str = "019f4113742a2b14bd25926b49c649155f267e60d3814b4c0cc84250e46f0083";

/// Returns the signature of `sample`, in DER as X.690 writes it: a sequence of 70 bytes, of r and s each as an integer of 33 bytes, whose first is the zero that keeps it positive.
pub(crate) fn sample_in_der() -> Vec<u8> {
    bytes(&format!("3046022100{SAMPLE_R}022100{SAMPLE_S}"))
}

/// The point of a made-up key of the curve secp256k1, its x and its y: the key whose secret is the SHA-256 of `a made-up key of secp256k1`, taken below the curve's order.
pub(crate) const SECP256K1_X: &str =
    "b3ef032882b12c201070144868b367dfa575f00a6d07bec0826d11c703773470";
/// The point's y.
pub(crate) const SECP256K1_Y: &str =
    "b75fb0d32da04b38ce89e89ee35fa9884acd4a2b93f72907820d452b193cb322";

/// The signature with ECDSA of the SHA-256 of `sample` by that made-up key of secp256k1, its k chosen as RFC 6979 chooses one, its r and its s: the first with its first bit set and the second without.
pub(crate) const SECP256K1_R: &str =
    "a0b3e731bf6caa315bf3c8335b826984b7acaea909d729b98d040e7ce4ff67f7";
/// Its s.
pub(crate) const SECP256K1_S: &str =
    "11f9b667097f80d7d8e6ba0dfa355d620cd7b747c3ac45318af7b8913b3804f6";

/// Returns the public key of RFC 6979's key in the form that the key service gives it, an X.509 `SubjectPublicKeyInfo` in DER as RFC 5480 writes one for P-256: its algorithm and curve, then the point, uncompressed.
pub(crate) fn rfc_6979_public_key() -> Vec<u8> {
    bytes(&format!(
        "3059301306072a8648ce3d020106082a8648ce3d03010703420004{RFC_6979_X}{RFC_6979_Y}"
    ))
}
