// SPDX-License-Identifier: Apache-2.0
//! A stand-in for a database's server, with a certificate that a test made: it speaks TLS and Postgres's opening of a connection, and after it, where it asked for a password, no more than a transaction that reads and writes nothing.
//!
//! A test cannot give a certificate to the server that `cargo xtask verify` starts, which every test shares. This one listens on the loopback address for its test alone, and tells it how each connection went.

use std::io;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio::task::{JoinHandle, JoinSet};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::crypto::ring;
use tokio_rustls::server::TlsStream;
use uuid::Uuid;

/// The body of the message by which a client asks for TLS, in place of its opening of a connection: Postgres's code for it.
const ASKS_FOR_TLS: [u8; 4] = 80_877_103_u32.to_be_bytes();

/// What answers a client that opens a connection: that it is let in, with no password, and that the server is ready for its first statement.
const OPEN: &[u8] = b"R\0\0\0\x08\0\0\0\0Z\0\0\0\x05I";

/// A record of TLS that does not decrypt, as one that was spoiled on its way: the head of a record of data that holds 32 bytes, and 32 bytes that no key wrote.
const SPOILED: &[u8] = b"\x17\x03\x03\0\x20no key of the connection made it";

/// A record of TLS that ends the handshake: the alert `handshake_failure`, which is fatal.
const DECLINED: &[u8] = b"\x15\x03\x03\0\x02\x02\x28";

/// What asks a client for its password in clear.
const ASKS_IN_CLEAR: &[u8] = b"R\0\0\0\x08\0\0\0\x03";

/// What answers a statement that is done and gives no row.
const DONE: &[u8] = b"C\0\0\0\x07OK\0";

/// What a [`TestServer`] answers a client that asks for TLS.
#[derive(Clone)]
enum Answer {
    /// That it speaks none.
    Plain,
    /// That it speaks it, and then [`DECLINED`] to the first that the client says.
    Declines,
    /// TLS, by this acceptor, and then what it does with what the client says over it.
    Speaks(TlsAcceptor, Then),
}

/// What a [`TestServer`] does with what a client says over TLS.
#[derive(Clone, Copy)]
enum Then {
    /// It lets the client in, reads what it says, and answers nothing.
    Silent,
    /// It lets the client in, and answers the first that it says with [`SPOILED`].
    Spoils,
    /// It asks the client for its password, lets it in, and answers its statements as [`answered`] says.
    Asks,
}

/// How a connection went that a client made to a [`TestServer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Met {
    /// It asked for no TLS, or went on without it, and was opened plain.
    Plain,
    /// It was opened over TLS: the client took the server's certificate.
    Tls,
    /// It was opened over TLS once the client had sent this password, which it was asked for in clear.
    LoggedIn(String),
    /// It asked for TLS and went before it was opened: the client refused the server, or was refused by it.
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
        let answer = match proof {
            Some(proof) => Answer::Speaks(acceptor(proof)?, Then::Silent),
            None => Answer::Plain,
        };
        Self::listen(answer).await
    }

    /// Starts a server that shows `proof`, as [`TestServer::start`] does, and answers what a client says once its connection is opened over TLS with a record that does not decrypt, so that the connection breaks after its client believed the server.
    ///
    /// # Errors
    ///
    /// Those of [`TestServer::start`].
    pub async fn spoiling(proof: &str) -> io::Result<Self> {
        Self::listen(Answer::Speaks(acceptor(proof)?, Then::Spoils)).await
    }

    /// Starts a server that shows `proof`, as [`TestServer::start`] does, asks each client for its password in clear once TLS stands, takes whatever it sends, and tells it to the test; then each statement of the client's is done, with no row, so that a transaction that a test begins there is begun and finished.
    ///
    /// # Errors
    ///
    /// Those of [`TestServer::start`].
    pub async fn asking(proof: &str) -> io::Result<Self> {
        Self::listen(Answer::Speaks(acceptor(proof)?, Then::Asks)).await
    }

    /// Starts a server that says that it speaks TLS, and ends each handshake with an alert, as one that has no terms in common with its client.
    ///
    /// # Errors
    ///
    /// The machine's error where no port is free.
    pub async fn declining() -> io::Result<Self> {
        Self::listen(Answer::Declines).await
    }

    /// Starts a server that gives `answer` to each client that asks for TLS.
    async fn listen(answer: Answer) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let port = listener.local_addr()?.port();
        let (tell, met) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            let mut connections = JoinSet::new();
            while let Ok((stream, _)) = listener.accept().await {
                connections.spawn(serve(stream, answer.clone(), tell.clone()));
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
    answer: Answer,
    tell: UnboundedSender<Met>,
) -> io::Result<()> {
    if message(&mut stream).await? != ASKS_FOR_TLS {
        return open(stream, Met::Plain, &tell).await;
    }
    let ended = match answer {
        Answer::Plain => {
            stream.write_all(b"N").await?;
            match message(&mut stream).await {
                Ok(_) => return open(stream, Met::Plain, &tell).await,
                Err(ended) => Err(ended),
            }
        }
        Answer::Declines => {
            stream.write_all(b"S").await?;
            stream.read_u8().await?;
            stream.write_all(DECLINED).await?;
            // Read to its end: a socket closed on bytes that it did not read may take the alert with it.
            unanswered(stream).await
        }
        Answer::Speaks(acceptor, then) => {
            stream.write_all(b"S").await?;
            match greeted(&acceptor, stream).await {
                Ok(stream) => return over_tls(stream, then, &tell).await,
                Err(ended) => Err(ended),
            }
        }
    };
    // A test that waits for no more has dropped its end, and is told nothing.
    let _ = tell.send(Met::Refused);
    ended
}

/// Returns `stream` over TLS, once its client has taken the server's certificate and asked for its connection.
async fn greeted(acceptor: &TlsAcceptor, stream: TcpStream) -> io::Result<TlsStream<TcpStream>> {
    let mut stream = acceptor.accept(stream).await?;
    message(&mut stream).await?;
    Ok(stream)
}

/// Opens the connection of `stream` over TLS, and does `then` with what its client says, until it goes.
async fn over_tls(
    mut stream: TlsStream<TcpStream>,
    then: Then,
    tell: &UnboundedSender<Met>,
) -> io::Result<()> {
    match then {
        Then::Silent => open(stream, Met::Tls, tell).await,
        Then::Spoils => {
            let_in(&mut stream, Met::Tls, tell).await?;
            stream.read_u8().await?;
            // Under the TLS, whose own writer would encrypt it.
            stream.get_mut().0.write_all(SPOILED).await?;
            unanswered(stream).await
        }
        Then::Asks => {
            stream.write_all(ASKS_IN_CLEAR).await?;
            stream.flush().await?;
            // The kind of the message, which can be no other than a password.
            stream.read_u8().await?;
            let said = message(&mut stream).await?;
            let password = String::from_utf8_lossy(&said);
            let met = Met::LoggedIn(password.trim_end_matches('\0').to_owned());
            let_in(&mut stream, met, tell).await?;
            answered(stream).await
        }
    }
}

/// Answers what the client of `stream` says once it is let in, until it goes: each statement is done, with no row, and each message is answered that the server is ready, in a transaction from a `BEGIN` to the `COMMIT` or the `ROLLBACK` after it, and in none else.
async fn answered(mut stream: impl AsyncRead + AsyncWrite + Unpin) -> io::Result<()> {
    let mut within = b'I';
    loop {
        let kind = stream.read_u8().await?;
        let said = message(&mut stream).await?;
        match said.as_slice() {
            b"BEGIN\0" => within = b'T',
            b"COMMIT\0" | b"ROLLBACK\0" => within = b'I',
            _ => {}
        }
        if kind == b'Q' {
            stream.write_all(DONE).await?;
        }
        stream.write_all(&[b'Z', 0, 0, 0, 5, within]).await?;
        stream.flush().await?;
    }
}

/// Opens the connection of `stream`, which is as `met`, and reads what its client says, unanswered, until it goes.
async fn open(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    met: Met,
    tell: &UnboundedSender<Met>,
) -> io::Result<()> {
    let_in(&mut stream, met, tell).await?;
    unanswered(stream).await
}

/// Lets the client of `stream` in, and tells that it was as `met`.
async fn let_in(
    stream: &mut (impl AsyncWrite + Unpin),
    met: Met,
    tell: &UnboundedSender<Met>,
) -> io::Result<()> {
    stream.write_all(OPEN).await?;
    stream.flush().await?;
    let _ = tell.send(met);
    Ok(())
}

/// Reads what the client of `stream` says, and answers nothing, until it goes.
async fn unanswered(mut stream: impl AsyncRead + Unpin) -> io::Result<()> {
    tokio::io::copy(&mut stream, &mut tokio::io::sink()).await?;
    Ok(())
}

/// Reads one message of a client, its length first, and returns its body: whole, one of a client that has not opened its connection yet; any other, what comes after the byte of its kind.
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
