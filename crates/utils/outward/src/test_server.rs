// SPDX-License-Identifier: Apache-2.0
//! A stand-in for every outside system, over a pipe in memory: it hears each question, and answers as a test wrote.
//!
//! No test of a call outward may reach the network, and one that waits out a longest wait would take as long. This one opens no socket, so that nothing but the runtime's own clock is waited for, and a test's clock moves by itself.

use std::future::{Ready, ready};
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use http::Uri;
use hyper_rustls::HttpsConnectorBuilder;
use hyper_util::client::legacy::connect::{Connected, Connection};
use hyper_util::rt::TokioIo;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig};
use tokio::io::{
    AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, DuplexStream, ReadBuf, duplex,
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::interval;
use tokio_rustls::TlsAcceptor;
use tower_service::Service;

use crate::client::{Outward, crypto};

/// How many bytes a pipe holds that nobody has read yet.
const PIPE: usize = 64 * 1024;

/// What a [`TestServer`] does with one connection, once it has heard the question that comes by it.
#[derive(Clone, Debug)]
pub enum Does {
    /// It answers with these bytes, as they are, and ends the connection.
    Answers(Vec<u8>),
    /// It answers with these bytes, as they are, and leaves the connection open until its caller goes; it answers each question more that comes by it in the same way.
    AnswersAndStays(Vec<u8>),
    /// It answers with the first bytes at once and with one of the second each second, and ends the connection.
    Trickles(Vec<u8>, Vec<u8>),
    /// It answers nothing, and holds the connection until its caller goes.
    KeepsSilent,
}

/// What a [`TestServer`] that speaks TLS shows, and whom its caller believes, each as DER.
#[derive(Clone)]
pub struct Proof {
    /// The server's certificate.
    pub certificate: Vec<u8>,
    /// The key of that certificate, as PKCS #8.
    pub key: Vec<u8>,
    /// The certificate of the one authority that the caller believes.
    pub believed: Vec<u8>,
}

/// A stand-in for every outside system: whatever address is asked, it is what answers.
#[derive(Debug)]
pub struct TestServer {
    /// Each question heard, in their order.
    heard: UnboundedReceiver<String>,
}

impl TestServer {
    /// Starts a server that takes one connection for each of `does`, in their order, and after them is not there, as one that is given none never is; and returns it, with what makes calls outward to it alone. It speaks TLS where it is given `proof`, and plain HTTP where it is not.
    ///
    /// # Errors
    ///
    /// The error of the library of TLS where `proof` holds no certificate, or no key of one.
    pub fn start(does: Vec<Does>, proof: Option<&Proof>) -> io::Result<(Self, Outward)> {
        let provider = Arc::new(crypto());
        let mut believed = RootCertStore::empty();
        let mut acceptor = None;
        if let Some(proof) = proof {
            believed
                .add(CertificateDer::from(proof.believed.clone()))
                .map_err(io::Error::other)?;
            let shown = vec![CertificateDer::from(proof.certificate.clone())];
            let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(proof.key.clone()));
            let settings = ServerConfig::builder_with_provider(Arc::clone(&provider))
                .with_safe_default_protocol_versions()
                .map_err(io::Error::other)?
                .with_no_client_auth()
                .with_single_cert(shown, key)
                .map_err(io::Error::other)?;
            acceptor = Some(TlsAcceptor::from(Arc::new(settings)));
        }
        let settings = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?
            .with_root_certificates(believed)
            .with_no_client_auth();
        let (opened, connections) = unbounded_channel();
        let connector = HttpsConnectorBuilder::new()
            .with_tls_config(settings)
            .https_or_http()
            .enable_http1()
            .wrap_connector(Pipes(opened));
        let (tell, heard) = unbounded_channel();
        // One that is not there drops its end at once, and not when a task of it first runs, by when it would have taken a connection.
        if !does.is_empty() {
            tokio::spawn(serve(connections, does, acceptor, tell));
        }
        Ok((Self { heard }, Outward::in_memory(connector)))
    }

    /// Returns each question heard since this was last asked, in their order: its head as it was written, and its body after it.
    pub fn heard(&mut self) -> Vec<String> {
        std::iter::from_fn(|| self.heard.try_recv().ok()).collect()
    }
}

/// Takes each of `connections` in its turn, by TLS where there is an `acceptor`, and does with it what `does` says, until that is done.
async fn serve(
    mut connections: UnboundedReceiver<DuplexStream>,
    does: Vec<Does>,
    acceptor: Option<TlsAcceptor>,
    tell: UnboundedSender<String>,
) {
    for does in does {
        let Some(connection) = connections.recv().await else {
            return;
        };
        // A caller that goes before its answer is whole ends the connection, and the server takes the next.
        let _ = match &acceptor {
            Some(acceptor) => match acceptor.accept(connection).await {
                Ok(connection) => attend(connection, does, &tell).await,
                Err(refused) => Err(refused),
            },
            None => attend(connection, does, &tell).await,
        };
    }
}

/// Hears the question that comes by `connection`, tells it, and does what `does` says, until the connection ends.
async fn attend(
    mut connection: impl AsyncRead + AsyncWrite + Unpin,
    does: Does,
    tell: &UnboundedSender<String>,
) -> io::Result<()> {
    loop {
        let question = heard(&mut connection).await?;
        // A test that asks for no more has dropped its end, and is told nothing.
        let _ = tell.send(question);
        match &does {
            Does::Answers(bytes) => {
                connection.write_all(bytes).await?;
                return connection.shutdown().await;
            }
            Does::AnswersAndStays(bytes) => {
                connection.write_all(bytes).await?;
                connection.flush().await?;
            }
            Does::Trickles(at_once, slowly) => {
                connection.write_all(at_once).await?;
                let mut second = interval(Duration::from_secs(1));
                for byte in slowly {
                    connection.flush().await?;
                    second.tick().await;
                    connection.write_u8(*byte).await?;
                }
                return connection.shutdown().await;
            }
            Does::KeepsSilent => {
                tokio::io::copy(&mut connection, &mut tokio::io::sink()).await?;
                return Ok(());
            }
        }
    }
}

/// Reads the question that comes by `connection`: its head, and the body whose length the head says.
async fn heard(connection: &mut (impl AsyncRead + Unpin)) -> io::Result<String> {
    let mut question = Vec::new();
    while !question.ends_with(b"\r\n\r\n") {
        question.push(connection.read_u8().await?);
    }
    let head = String::from_utf8_lossy(&question).into_owned();
    let length = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length: ")?.parse().ok())
        .unwrap_or(0);
    connection.take(length).read_to_end(&mut question).await?;
    Ok(String::from_utf8_lossy(&question).into_owned())
}

/// What opens a caller's connections: a pipe for each, whose other end the server takes.
#[derive(Clone, Debug)]
pub(crate) struct Pipes(UnboundedSender<DuplexStream>);

impl Service<Uri> for Pipes {
    type Response = TokioIo<Pipe>;
    type Error = io::Error;
    type Future = Ready<io::Result<TokioIo<Pipe>>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: Uri) -> Self::Future {
        let (callers, servers) = duplex(PIPE);
        let taken = self.0.send(servers);
        ready(match taken {
            Ok(()) => Ok(TokioIo::new(Pipe(callers))),
            Err(_) => Err(io::ErrorKind::ConnectionRefused.into()),
        })
    }
}

/// A caller's end of a pipe, as a connection of the client's.
#[derive(Debug)]
pub(crate) struct Pipe(DuplexStream);

impl Connection for Pipe {
    fn connected(&self) -> Connected {
        Connected::new()
    }
}

impl AsyncRead for Pipe {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        into: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_read(context, into)
    }
}

impl AsyncWrite for Pipe {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(context, bytes)
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(context)
    }
}
