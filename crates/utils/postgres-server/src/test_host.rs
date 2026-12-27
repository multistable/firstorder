// SPDX-License-Identifier: Apache-2.0
//! The host that stands in for the maker's when a test fetches an archive, and for a proxy on the way to it: on the loopback address, over plain HTTP.

use std::io::{self, BufRead, BufReader, Write as _};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

use ureq::{Proxy, ProxyProtocol};

use crate::Archive;
use crate::archive::digest;
use crate::fetch::Over;

/// What a [`TestHost`] answers one request with. Asked as a proxy, it opens the way to the archive's host and answers there, in that host's place.
pub enum Answer {
    /// The archive, whole, once the given work is done, as where another call is quicker than this one.
    After(Box<dyn FnOnce() + Send>),
    /// The archive's first half, under a header that gives the size of the whole.
    CutOff,
    /// The archive's first half, with no word of a size, so that only its size tells.
    CutOffUnsaid,
    /// Another address of the same host, as the maker's answers.
    Elsewhere,
    /// These bytes in the archive's place, with no word of their size.
    Instead(Vec<u8>),
    /// No such archive: the status 404.
    Missing,
    /// A word that is neither HTTP nor HTTPS.
    Noise,
    /// No way to the archive's host, as a proxy that refuses the name and the password: the status 407.
    NoWay,
    /// The archive, whole.
    Whole,
}

/// A host that serves one archive, and answers each request with the next of its answers, in their order. Asked once more than it has answers, it ends the connection with none, as a machine with no network finds it. It stops when the value drops.
pub struct TestHost {
    /// The archive that it serves, pinned as it is.
    archive: Archive,
    /// Where it listens.
    listens: SocketAddr,
    /// How many times it was asked.
    asked: Arc<AtomicUsize>,
    /// Whether its thread stops at the next connection.
    stops: Arc<AtomicBool>,
    /// The thread that answers, until the value drops.
    answering: Option<JoinHandle<()>>,
}

impl TestHost {
    /// Starts a host that serves `bytes` as the archive of the name `name`, given without its ending, and answers `answers`.
    ///
    /// # Errors
    ///
    /// The machine's error where it gives no port.
    pub fn new(name: &str, bytes: Vec<u8>, answers: Vec<Answer>) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let listens = listener.local_addr()?;
        let archive = Archive {
            name: name.to_owned(),
            size: u64::try_from(bytes.len()).map_err(io::Error::other)?,
            digest: digest(&bytes),
            address: format!("http://{listens}/{name}.tar.gz"),
            over: Over::PlainHttp,
        };
        let asked = Arc::new(AtomicUsize::new(0));
        let stops = Arc::new(AtomicBool::new(false));
        let (counts, stopped) = (Arc::clone(&asked), Arc::clone(&stops));
        let answering = std::thread::spawn(move || {
            let mut answers = answers.into_iter();
            for stream in listener.incoming() {
                if stopped.load(Ordering::SeqCst) {
                    break;
                }
                counts.fetch_add(1, Ordering::SeqCst);
                if let (Ok(stream), Some(answer)) = (stream, answers.next()) {
                    // A client that went away has its own failure to say.
                    let _ = respond(&stream, answer, &bytes);
                }
            }
        });
        Ok(Self {
            archive,
            listens,
            asked,
            stops,
            answering: Some(answering),
        })
    }

    /// Returns the archive that it serves, pinned by its size and its digest as it is, whatever the host answers with.
    #[must_use]
    pub fn archive(&self) -> Archive {
        self.archive.clone()
    }

    /// Returns the same archive at the same address, asked for as the maker's is, over HTTPS alone, which this host does not speak.
    #[must_use]
    pub fn archive_over_https_alone(&self) -> Archive {
        Archive {
            over: Over::Https,
            ..self.archive.clone()
        }
    }

    /// Returns the same archive at a host that nobody has, asked for by a proxy that this host is, whose address holds `name` and `password`.
    ///
    /// # Errors
    ///
    /// The library's error where the two make no address.
    pub fn archive_by_proxy(&self, name: &str, password: &str) -> io::Result<Archive> {
        let by = Over::PlainHttpBy(proxy(self.listens.port(), name, password)?);
        Ok(self.elsewhere("http", by))
    }

    /// Returns the same as [`TestHost::archive_by_proxy`], asked for over HTTPS alone, as the maker's is.
    ///
    /// # Errors
    ///
    /// The library's error where the two make no address.
    pub fn archive_over_https_by_proxy(&self, name: &str, password: &str) -> io::Result<Archive> {
        let by = Over::HttpsBy(proxy(self.listens.port(), name, password)?);
        Ok(self.elsewhere("https", by))
    }

    /// Returns the same as [`TestHost::archive_by_proxy`], by a proxy that does not answer: at port 1 of the loopback address, which a machine gives to nobody who asks for any port.
    ///
    /// # Errors
    ///
    /// The library's error where the two make no address.
    pub fn archive_by_absent_proxy(&self, name: &str, password: &str) -> io::Result<Archive> {
        Ok(self.elsewhere("http", Over::PlainHttpBy(proxy(1, name, password)?)))
    }

    /// Returns the archive at `archive.invalid`, a name that the internet's own rules give to nobody, so that only a proxy answers for it.
    fn elsewhere(&self, scheme: &str, over: Over) -> Archive {
        Archive {
            address: format!("{scheme}://archive.invalid/{}.tar.gz", self.archive.name),
            over,
            ..self.archive.clone()
        }
    }

    /// Returns how many times it was asked.
    #[must_use]
    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

impl Drop for TestHost {
    fn drop(&mut self) {
        self.stops.store(true, Ordering::SeqCst);
        // The thread waits for a connection, so one wakes it. Where none can be made it has ended, or ends with the test.
        if TcpStream::connect(self.listens).is_ok()
            && let Some(answering) = self.answering.take()
        {
            let _ = answering.join();
        }
    }
}

/// Returns the proxy at `port` of the loopback address, over plain HTTP, whose address holds `name` and `password`.
fn proxy(port: u16, name: &str, password: &str) -> io::Result<Proxy> {
    Proxy::builder(ProxyProtocol::Http)
        .host(&Ipv4Addr::LOCALHOST.to_string())
        .port(port)
        .username(name)
        .password(password)
        .build()
        .map_err(ureq::Error::into_io)
}

/// Reads one request from `stream`, and answers it with `answer`, of the archive `bytes`.
fn respond(mut stream: &TcpStream, answer: Answer, bytes: &[u8]) -> io::Result<()> {
    let mut asks = BufReader::new(stream);
    let opened = "HTTP/1.1 200 OK\r\n\r\n";
    if head(&mut asks)?.starts_with("CONNECT ") {
        match answer {
            Answer::NoWay => {}
            // Not read first, since what a client of HTTPS says has no end of a line to read to.
            Answer::Noise => write!(stream, "{opened}")?,
            Answer::After(_)
            | Answer::CutOff
            | Answer::CutOffUnsaid
            | Answer::Elsewhere
            | Answer::Instead(_)
            | Answer::Missing
            | Answer::Whole => {
                write!(stream, "{opened}")?;
                head(&mut asks)?;
            }
        }
    }
    let (half, _) = bytes.split_at(bytes.len() / 2);
    let sized = format!("200 OK\r\ncontent-length: {}", bytes.len());
    let (head, body) = match answer {
        Answer::After(work) => {
            work();
            (sized, bytes.to_vec())
        }
        Answer::CutOff => (sized, half.to_vec()),
        Answer::CutOffUnsaid => ("200 OK".to_owned(), half.to_vec()),
        Answer::Elsewhere => (
            "302 Found\r\nlocation: /elsewhere\r\ncontent-length: 0".to_owned(),
            Vec::new(),
        ),
        Answer::Instead(other) => ("200 OK".to_owned(), other),
        Answer::Missing => ("404 Not Found\r\ncontent-length: 0".to_owned(), Vec::new()),
        Answer::Noise => {
            stream.write_all(b"noise\r\n\r\n")?;
            stream.shutdown(Shutdown::Write)?;
            // Read to its end, since a machine that closes over unread bytes may cut the connection before the noise is heard.
            return io::copy(&mut asks, &mut io::sink()).map(drop);
        }
        Answer::NoWay => (
            "407 Proxy Authentication Required\r\ncontent-length: 0".to_owned(),
            Vec::new(),
        ),
        Answer::Whole => (sized, bytes.to_vec()),
    };
    write!(stream, "HTTP/1.1 {head}\r\nconnection: close\r\n\r\n")?;
    stream.write_all(&body)
}

/// Reads the head of one request from `asks`, to the empty line that ends it, and returns its first line.
fn head(asks: &mut BufReader<&TcpStream>) -> io::Result<String> {
    let mut lines = asks.lines();
    let first = lines.next().transpose()?.unwrap_or_default();
    for line in lines {
        if line?.is_empty() {
            break;
        }
    }
    Ok(first)
}
