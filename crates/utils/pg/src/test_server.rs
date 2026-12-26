// SPDX-License-Identifier: Apache-2.0
//! A stand-in for a database's server, with a certificate that a test made: it speaks TLS and Postgres's opening of a connection, and nothing after it.
//!
//! A test cannot give a certificate to the server that `cargo xtask verify` starts, which every test shares. This one listens on the loopback address for its test alone, and tells it how each connection went.

use std::io;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio::task::{JoinHandle, JoinSet};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::crypto::ring;
use uuid::Uuid;

/// The body of the message by which a client asks for TLS, in place of its opening of a connection: Postgres's code for it.
const ASKS_FOR_TLS: [u8; 4] = 80_877_103_u32.to_be_bytes();

/// What answers a client that opens a connection: that it is let in, with no password, and that the server is ready for its first statement.
const OPEN: &[u8] = b"R\0\0\0\x08\0\0\0\0Z\0\0\0\x05I";

/// How a connection went that a client made to a [`TestServer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Met {
    /// It asked for no TLS, or went on without it, and was opened plain.
    Plain,
    /// It was opened over TLS: the client took the server's certificate.
    Tls,
    /// It asked for TLS and went before it was opened: the client refused the server.
    Refused,
}

/// A stand-in for a database's server, on a port of the loopback address, which ends with the value.
#[derive(Debug)]
pub struct TestServer {
    /// Its port.
    port: u16,
    /// How each connection went, in the order in which they were opened or refused.
    met: UnboundedReceiver<Met>,
    /// What takes the connections.
    task: JoinHandle<()>,
}

impl TestServer {
    /// Starts a server that shows `proof`, its certificate and that certificate's key in one text of PEM, to a client that asks for TLS; or, where it is given none, one that says that it speaks no TLS.
    ///
    /// # Errors
    ///
    /// The machine's error where no port is free, and one that says that the data is not valid where `proof` is no certificate with its key.
    pub async fn start(proof: Option<&str>) -> io::Result<Self> {
        let acceptor = proof.map(acceptor).transpose()?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let port = listener.local_addr()?.port();
        let (tell, met) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            let mut connections = JoinSet::new();
            while let Ok((stream, _)) = listener.accept().await {
                connections.spawn(serve(stream, acceptor.clone(), tell.clone()));
            }
        });
        Ok(Self { port, met, task })
    }

    /// Returns the port that it listens on.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// Waits until the next connection is opened or refused, and returns how it went; or none where the server has ended.
    pub async fn met(&mut self) -> Option<Met> {
        self.met.recv().await
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Returns what speaks TLS for a server whose certificate and key `proof` holds.
fn acceptor(proof: &str) -> io::Result<TlsAcceptor> {
    let wrong = |error: String| io::Error::new(io::ErrorKind::InvalidData, error);
    let certificates: Result<Vec<_>, _> =
        CertificateDer::pem_slice_iter(proof.as_bytes()).collect();
    let certificates = certificates.map_err(|error| wrong(error.to_string()))?;
    let key = PrivateKeyDer::from_pem_slice(proof.as_bytes())
        .map_err(|error| wrong(error.to_string()))?;
    #[expect(
        deprecated,
        reason = "the library deprecates `ring` as one with no exchange of keys that outlasts a quantum computer, and the driver speaks TLS over it, the build's one crypto library"
    )]
    let provider = ring::default_provider();
    let settings = ServerConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .map_err(|error| wrong(error.to_string()))?
        .with_no_client_auth()
        .with_single_cert(certificates, key)
        .map_err(|error| wrong(error.to_string()))?;
    Ok(TlsAcceptor::from(Arc::new(settings)))
}

/// Takes one connection as a database's server does, tells how it went, and holds it until the client closes it.
async fn serve(
    mut stream: TcpStream,
    acceptor: Option<TlsAcceptor>,
    tell: UnboundedSender<Met>,
) -> io::Result<()> {
    if message(&mut stream).await? != ASKS_FOR_TLS {
        return open(stream, Met::Plain, &tell).await;
    }
    let ended = match acceptor {
        None => {
            stream.write_all(b"N").await?;
            match message(&mut stream).await {
                Ok(_) => return open(stream, Met::Plain, &tell).await,
                Err(ended) => ended,
            }
        }
        Some(acceptor) => {
            stream.write_all(b"S").await?;
            match greeted(&acceptor, stream).await {
                Ok(stream) => return open(stream, Met::Tls, &tell).await,
                Err(ended) => ended,
            }
        }
    };
    // A test that waits for no more has dropped its end, and is told nothing.
    let _ = tell.send(Met::Refused);
    Err(ended)
}

/// Returns `stream` over TLS, once its client has taken the server's certificate and asked for its connection.
async fn greeted(
    acceptor: &TlsAcceptor,
    stream: TcpStream,
) -> io::Result<impl AsyncRead + AsyncWrite + Unpin> {
    let mut stream = acceptor.accept(stream).await?;
    message(&mut stream).await?;
    Ok(stream)
}

/// Lets the client of `stream` in, tells that it was as `met`, and reads what it says, unanswered, until it goes.
async fn open(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    met: Met,
    tell: &UnboundedSender<Met>,
) -> io::Result<()> {
    stream.write_all(OPEN).await?;
    stream.flush().await?;
    let _ = tell.send(met);
    tokio::io::copy(&mut stream, &mut tokio::io::sink()).await?;
    Ok(())
}

/// Reads one message of a client that has not opened its connection yet, its length first, and returns its body.
async fn message(stream: &mut (impl AsyncRead + Unpin)) -> io::Result<Vec<u8>> {
    let length = stream.read_u32().await?;
    let mut body = Vec::new();
    stream
        .take(u64::from(length.saturating_sub(4)))
        .read_to_end(&mut body)
        .await?;
    Ok(body)
}

/// An authority's certificate, as a file of its own for one test, under the machine's folder for temporary files, removed when the value drops.
#[derive(Debug)]
pub struct TestAuthority {
    /// The file's path.
    path: PathBuf,
}

impl TestAuthority {
    /// Writes `text` to a new file, whether it is a certificate in PEM or not.
    ///
    /// # Errors
    ///
    /// The machine's error where the file cannot be written.
    pub fn write(text: &str) -> io::Result<Self> {
        let path =
            std::env::temp_dir().join(format!("firstorder-authority-{}", Uuid::new_v4().simple()));
        std::fs::write(&path, text)?;
        Ok(Self { path })
    }

    /// Returns the file's path, which an address names as its `sslrootcert`.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestAuthority {
    fn drop(&mut self) {
        // A file left behind is the machine's to clear, and no failure of the test's.
        let _ = std::fs::remove_file(&self.path);
    }
}
