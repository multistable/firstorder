// SPDX-License-Identifier: Apache-2.0
//! Calls outward to a stand-in in memory: the two bounds that a question gives, why a question has no answer, where a redirect is followed, and what the span of a call records.

#[cfg(test)]
mod bounds;
#[cfg(test)]
mod failures;
#[cfg(test)]
mod questions;
#[cfg(test)]
mod redirects;
#[cfg(test)]
mod spans;

#[cfg(test)]
pub(crate) mod given {
    //! The question that the tests ask, and what a stand-in answers it.

    use std::time::Duration;

    use bytes::Bytes;
    use firstorder_outward::{Does, Proof, Question, Redirects, TestServer, called};
    use http::HeaderMap;
    use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, DnType, IsCa, KeyPair};

    /// The address that the tests ask, in the clear, as a loopback address may be.
    pub(crate) const PLAIN: &str = "http://127.0.0.1/things/7";

    /// The address that the tests ask over TLS.
    pub(crate) const SECRET: &str = "https://forge.example/things/7";

    /// Returns a question by `GET` to `address`, which waits ten seconds for sixteen bytes and follows no redirect.
    pub(crate) fn question(address: &str) -> Question {
        Question {
            called: called!(GET, "/things/{thing}"),
            address: address.parse().unwrap(),
            headers: HeaderMap::new(),
            body: Bytes::new(),
            longest: Duration::from_secs(10),
            greatest: 16,
            redirects: Redirects::None,
        }
    }

    /// Returns the answer whose first line and headers are `head`, one to a line, and whose body is `body`, as a server writes it.
    pub(crate) fn written(head: &str, body: &str) -> Vec<u8> {
        let head = head.replace('\n', "\r\n");
        format!("HTTP/1.1 {head}\r\n\r\n{body}").into_bytes()
    }

    /// Returns a server that answers one connection with `head` and `body`, and what asks it.
    pub(crate) fn answering(head: &str, body: &str) -> (TestServer, firstorder_outward::Outward) {
        TestServer::start(vec![Does::Answers(written(head, body))], None).unwrap()
    }

    /// Returns a new authority, with its key.
    pub(crate) fn authority() -> CertifiedIssuer<'static, KeyPair> {
        let mut params = CertificateParams::new(Vec::new()).unwrap();
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params
            .distinguished_name
            .push(DnType::CommonName, "an authority of a test's");
        CertifiedIssuer::self_signed(params, KeyPair::generate().unwrap()).unwrap()
    }

    /// Returns what a server shows that has a certificate for `host`, which `signer` signed, to a caller that believes `believed`.
    pub(crate) fn proof(
        host: &str,
        signer: &CertifiedIssuer<'static, KeyPair>,
        believed: &CertifiedIssuer<'static, KeyPair>,
    ) -> Proof {
        let key = KeyPair::generate().unwrap();
        let certificate = CertificateParams::new(vec![host.to_owned()])
            .unwrap()
            .signed_by(&key, signer)
            .unwrap();
        Proof {
            certificate: certificate.der().to_vec(),
            key: key.serialize_der(),
            believed: believed.der().to_vec(),
        }
    }
}
