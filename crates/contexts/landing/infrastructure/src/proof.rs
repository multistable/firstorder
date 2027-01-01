// SPDX-License-Identifier: Apache-2.0
//! The proof (of the app): a JSON web token that says which app asks, from when until when it holds, signed with RS256 by the key (of the app), as GitHub's documentation of an app's own token states it. Law 29 says how long it holds, and why.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::Timestamp;
use serde_json::json;
use wire::Time;
use wire::access::Unsigned;

/// How long before the time that it is made at a proof begins to hold, which GitHub recommends against a clock that runs ahead of its own.
const BACK_SECONDS: u32 = 60;

/// How long after the time that it is made at a proof holds. GitHub takes none that would hold for more than ten minutes from its own time.
const ON_SECONDS: u32 = 5 * 60;

/// The key (of the app), as what signs with it: whoever puts the adapter together says where it is kept, and the key itself never comes here. It stands here and not among the ports, since no use case asks it anything.
///
/// It is no [`Signatures`](wire::access::Signatures), by whose keys the program knows again what it said itself: those sign by one method alone, ECDSA over P-256, and the forge takes a proof by RSA alone.
pub trait AppKey: Send + Sync {
    /// Signs `message` with RSASSA-PKCS1-v1_5 and SHA-256, and returns the signature's bytes, as many as the key's modulus has.
    ///
    /// # Errors
    ///
    /// [`Unsigned`] where no signature was made; the same message may be signed again.
    fn sign(&self, message: &[u8]) -> impl Future<Output = Result<Vec<u8>, Unsigned>> + Send;
}

/// The client id that the forge gave the program's app, by which a proof names it. It is no secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppClient(String);

impl AppClient {
    /// Returns the client id that `text` is, or none where it is empty or holds anything but the visible characters of ASCII, a space and a line's end among it, as a file that it was read from may end with: the forge would refuse every proof that holds one.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let visible = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_graphic());
        visible.then(|| Self(text.to_owned()))
    }

    /// Returns the client id as it is written.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// The program's app at the forge: the client id that the forge gave it, and its key.
pub struct App<K> {
    /// The client id.
    client: AppClient,
    /// The key.
    key: K,
}

impl<K: AppKey> App<K> {
    /// Returns the app whose client id is `client`, and which `key` signs for.
    #[must_use]
    pub const fn new(client: AppClient, key: K) -> Self {
        Self { client, key }
    }

    /// Returns a new proof, made at `at`. It is a secret while it holds, so its caller asks with it at once and keeps it nowhere.
    pub(crate) async fn proof(&self, at: Time) -> Result<String, Unsigned> {
        let second = |at: Time| Timestamp::from(at).as_second();
        let heading = json!({"alg": "RS256", "typ": "JWT"});
        let claims = json!({
            "iat": second(at.minus_seconds(BACK_SECONDS)),
            "exp": second(at.plus_seconds(ON_SECONDS)),
            "iss": self.client.0,
        });
        let message = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(heading.to_string()),
            URL_SAFE_NO_PAD.encode(claims.to_string())
        );
        let signature = self.key.sign(message.as_bytes()).await?;
        Ok(format!("{message}.{}", URL_SAFE_NO_PAD.encode(signature)))
    }
}
