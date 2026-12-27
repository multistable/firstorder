// SPDX-License-Identifier: Apache-2.0
//! The host that stands in for the maker's when a test fetches an archive: on the loopback address, over plain HTTP.

use std::io::{self, BufRead as _, BufReader, Write as _};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

use crate::Archive;
use crate::archive::digest;
use crate::fetch::Over;

/// What a [`TestHost`] answers one request with.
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

/// Reads one request from `stream`, and answers it with `answer`, of the archive `bytes`.
fn respond(mut stream: &TcpStream, answer: Answer, bytes: &[u8]) -> io::Result<()> {
    for line in BufReader::new(stream).lines() {
        if line?.is_empty() {
            break;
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
        Answer::Whole => (sized, bytes.to_vec()),
    };
    write!(stream, "HTTP/1.1 {head}\r\nconnection: close\r\n\r\n")?;
    stream.write_all(&body)
}
