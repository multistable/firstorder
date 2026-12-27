// SPDX-License-Identifier: Apache-2.0
//! The host that stands in for the maker's when a test fetches an archive, and for a proxy on the way to it: on the loopback address, over plain HTTP, or, as a proxy, over SOCKS too.

use std::io::{self, BufRead, BufReader, Read, Write as _};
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
    /// The archive and one byte more, under a header that gives a size of one more still: a client that reads on past that byte finds the answer cut off.
    GoesOn,
    /// These bytes in the archive's place, with no word of their size.
    Instead(Vec<u8>),
    /// No such archive: the status 404.
    Missing,
    /// A word that is neither HTTP nor HTTPS.
    Noise,
    /// No way to the archive's host, as a proxy says it: by the status 407, or in SOCKS by the word that its rules do not allow it.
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
        let by = proxy(ProxyProtocol::Http, self.listens.port(), name, password)?;
        Ok(self.elsewhere("http", Over::PlainHttpBy(by)))
    }

    /// Returns the same as [`TestHost::archive_by_proxy`], by a proxy of SOCKS, which is asked for the archive's host by its name.
    ///
    /// # Errors
    ///
    /// The library's error where the two make no address.
    pub fn archive_by_socks_proxy(&self, name: &str, password: &str) -> io::Result<Archive> {
        let by = proxy(ProxyProtocol::Socks5h, self.listens.port(), name, password)?;
        Ok(self.elsewhere("http", Over::PlainHttpBy(by)))
    }

    /// Returns the same as [`TestHost::archive_by_proxy`], asked for over HTTPS alone, as the maker's is.
    ///
    /// # Errors
    ///
    /// The library's error where the two make no address.
    pub fn archive_over_https_by_proxy(&self, name: &str, password: &str) -> io::Result<Archive> {
        let by = proxy(ProxyProtocol::Http, self.listens.port(), name, password)?;
        Ok(self.elsewhere("https", Over::HttpsBy(by)))
    }

    /// Returns the same as [`TestHost::archive_by_proxy`], by a proxy that does not answer: at [`NOBODYS`] of the loopback address.
    ///
    /// # Errors
    ///
    /// The library's error where the two make no address.
    pub fn archive_by_absent_proxy(&self, name: &str, password: &str) -> io::Result<Archive> {
        let by = proxy(ProxyProtocol::Http, NOBODYS, name, password)?;
        Ok(self.elsewhere("http", Over::PlainHttpBy(by)))
    }

    /// Returns the archive at this host's own address, asked for as the maker's is, over HTTPS alone, and by a proxy of SOCKS that does not answer, at [`NOBODYS`]: so this host is asked only by a client that goes round the proxy.
    ///
    /// # Errors
    ///
    /// The library's error where the two make no address.
    pub fn archive_behind_absent_socks_proxy(
        &self,
        name: &str,
        password: &str,
    ) -> io::Result<Archive> {
        let by = proxy(ProxyProtocol::Socks5h, NOBODYS, name, password)?;
        Ok(Archive {
            address: format!("https://{}/{}.tar.gz", self.listens, self.archive.name),
            over: Over::HttpsBy(by),
            ..self.archive.clone()
        })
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

/// A port that a machine gives to nobody who asks for any port.
const NOBODYS: u16 = 1;

/// Returns the proxy at `port` of the loopback address, which is asked in `protocol`, and whose address holds `name` and `password`.
fn proxy(protocol: ProxyProtocol, port: u16, name: &str, password: &str) -> io::Result<Proxy> {
    Proxy::builder(protocol)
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
    // A client of SOCKS opens with its version, and one of HTTP or HTTPS with another byte.
    let by_socks = asks.fill_buf()?.first() == Some(&5);
    if by_socks {
        sign_in(&mut asks)?;
    }
    if by_socks || head(&mut asks)?.starts_with("CONNECT ") {
        // In SOCKS the second byte is the answer: 0 for a way that is open, and 2 for one that the proxy's rules do not allow.
        let opened: &[u8] = if by_socks {
            &[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]
        } else {
            b"HTTP/1.1 200 OK\r\n\r\n"
        };
        match answer {
            Answer::NoWay if by_socks => {
                return stream.write_all(&[5, 2, 0, 1, 0, 0, 0, 0, 0, 0]);
            }
            Answer::NoWay => {}
            // Not read first, since what a client of HTTPS says has no end of a line to read to.
            Answer::Noise => stream.write_all(opened)?,
            Answer::After(_)
            | Answer::CutOff
            | Answer::CutOffUnsaid
            | Answer::Elsewhere
            | Answer::GoesOn
            | Answer::Instead(_)
            | Answer::Missing
            | Answer::Whole => {
                stream.write_all(opened)?;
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
        Answer::GoesOn => (
            format!("200 OK\r\ncontent-length: {}", bytes.len() + 2),
            [bytes, b"+"].concat(),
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

/// Reads what a client says to a proxy of SOCKS, version 5, from `asks`, up to the way that it asks for: it offers to sign in, is asked for its name and its password, whatever they are, and then names the host that it wants.
fn sign_in(asks: &mut BufReader<&TcpStream>) -> io::Result<()> {
    let mut stream = *asks.get_ref();
    let [_, offers] = taken(asks)?;
    pass(asks, offers)?;
    stream.write_all(&[5, 2])?;
    let [_, name] = taken(asks)?;
    pass(asks, name)?;
    let [password] = taken(asks)?;
    pass(asks, password)?;
    stream.write_all(&[1, 0])?;
    let [_, _, _, _, host] = taken(asks)?;
    pass(asks, host)?;
    let [_, _] = taken(asks)?;
    Ok(())
}

/// Returns the next `N` bytes of `asks`.
fn taken<const N: usize>(asks: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    asks.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// Reads the next `length` bytes of `asks`, and drops them.
fn pass(asks: &mut impl Read, length: u8) -> io::Result<()> {
    io::copy(&mut asks.take(length.into()), &mut io::sink()).map(drop)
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
