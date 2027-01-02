// SPDX-License-Identifier: Apache-2.0
//! `serve`: one of the program's two parts, the front, which serves the API, or the engine, run on a database until a signal stops it. A line names one address, which logs in as one database role, and each part runs as its own, so a line names one part; `up` runs both.
//!
//! This crate reads which part to run, the address to listen on, that of the front's metrics, the files of each part's keys and of the two secrets of the forge's app, that app's client id, the issuer that people sign in at, the issuers of pools, the database's address and the login there, from what the command's form read, and refuses what they get wrong before anything connects, an argument that holds a password among them. It opens none of those files, so it says none of their names back: the host that opens one says it where the file is refused. It reads nothing of an issuer either, nor of a client id, since what one is belongs to who asks it: it hands the host the three texts of the one, the text of each of the others, and the id, and says none of them back. And it knows no server and no database: the [`Addresses`] that it is handed reads the database's address, the one reader that decides what an address is, and the [`Serve`] serves.

use std::net::SocketAddr;
use std::path::PathBuf;

use serde_json::Value;
use wire::{Envelope, Saying, Served};

use crate::answers::misread;
use crate::commands::SERVE;
use crate::database::{Addresses, DatabaseGiven, database};
use crate::refused::Refused;
use crate::words::{Choice, Flag, Given, Unread, Written};

/// Where `serve` listens where `--listen` does not say: the loopback address, so that no other machine reaches it.
pub(crate) const LISTEN: &str = "127.0.0.1:7171";

/// An address to listen on, `--listen`'s, as a word of a line. A value that does not read as one is never said back, since it may be a database's address with its password, given to the wrong flag.
pub(crate) const ADDRESS: Written = Written {
    how: "<IP address>:<port>",
    reads: |word| word.parse::<SocketAddr>().is_ok(),
    found: None,
};

/// The address of the front's metrics, `--metrics`'s, as a word of a line: an [`ADDRESS`] whose port is not 0, since the system would choose one in its place, and nothing that the program says would tell which.
pub(crate) const METRICS: Written = Written {
    how: "<IP address>:<port from 1>",
    reads: |word| {
        word.parse::<SocketAddr>()
            .is_ok_and(|address| address.port() != 0)
    },
    found: None,
};

/// A flag of `serve` that gives an address to listen on, and how that address is written, so that the host, which listens there, names the flag and says its form as the line's own reader does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListenFlag {
    /// The flag, as a caller writes it.
    pub name: &'static str,
    /// How its value is written.
    pub written: &'static str,
}

impl ListenFlag {
    /// The flag of where the front answers requests.
    pub const REQUESTS: Self = Self {
        name: "--listen",
        written: ADDRESS.how,
    };

    /// The flag of where the front answers its metrics.
    pub const METRICS: Self = Self {
        name: "--metrics",
        written: METRICS.how,
    };
}

/// The front, as `--part` names it.
const FRONT: &str = "front";

/// The engine as a part, as `--part` names it.
pub(crate) const ENGINE: &str = "engine";

/// The one part that `serve` runs, as `--part` gives it.
const PARTS: Choice = Choice {
    valid: || [FRONT, ENGINE].map(str::to_owned).to_vec(),
};

/// The flag that names the part, which every line of `serve` gives: both parts on one machine are `up`'s.
pub(crate) const PART: Flag =
    Flag::one_of("--part", PARTS).required_or("run `up`, which runs both parts on one machine");

/// The flag that names the file of the key that the front signs its tokens with, which every line that runs the front gives. This crate never says its value back, since it may be the key's own text, given in its file's place; the host, which opens the file, says the path of one that is there and that it refuses.
pub(crate) const SIGNING_KEY: Flag = Flag::valued(Part::SIGNING_KEY)
    .withheld()
    .not_with("--part", ENGINE);

/// The flag that names the file of the public half of one more key, whose signatures the front takes and which signs nothing. Its value is said back as [`SIGNING_KEY`]'s is, since the private half may be given to it.
pub(crate) const CHECKING_KEY: Flag = Flag::valued(Part::CHECKING_KEY)
    .withheld()
    .not_with("--part", ENGINE);

/// The flag that names the file of the secret by which the forge's app signs its deliveries, which the front takes where a line gives it. Its value is said back as [`SIGNING_KEY`]'s is, since the secret itself may be given to it.
pub(crate) const DELIVERY_SECRET: Flag = Flag::valued(Part::DELIVERY_SECRET)
    .withheld()
    .not_with("--part", ENGINE);

/// The flag that names the file of the key that the engine signs its work orders with, which every line that runs the engine gives: a key of its own, and never the front's, so that whoever holds the front cannot write an order that a runner (of a pool) takes for the engine's. Its value is never said back, as the front's key's is not.
pub(crate) const ORDER_SIGNING_KEY: Flag = Flag::valued(Part::ORDER_SIGNING_KEY)
    .withheld()
    .not_with("--part", FRONT);

/// The flag that names the file of the client secret of the forge's app, which the engine takes where a line gives it, beside the app's client id: a line gives the two or neither. So the bar beside the front stands on this one alone, and holds the other. Its value is never said back, since the secret itself may be given to it.
pub(crate) const APP_SECRET: Flag = Flag::valued(AppGiven::SECRET)
    .withheld()
    .together_with(AppGiven::CLIENT)
    .not_with("--part", FRONT);

/// The flag that gives the client id of the forge's app. The id is no secret, and is not said back all the same, since the client secret may be given to it.
pub(crate) const APP_CLIENT: Flag = Flag::valued(AppGiven::CLIENT)
    .withheld()
    .together_with(AppGiven::SECRET);

/// The flag that names the issuer that people sign in at. A line gives the three flags of an issuer or none: each names the next as the one that it stands together with, and the last the first. So the bar beside the engine stands on this one alone, and holds the other two.
pub(crate) const ISSUER: Flag = Flag::valued(IssuerGiven::NAME)
    .withheld()
    .together_with(IssuerGiven::CLIENT)
    .not_with("--part", ENGINE);

/// The flag that gives the id by which that issuer knows the program, as a client with no secret.
pub(crate) const CLIENT: Flag = Flag::valued(IssuerGiven::CLIENT)
    .withheld()
    .together_with(IssuerGiven::PUBLIC_ADDRESS);

/// The flag that gives the address at which people reach the program from a browser, which is no address that it listens on: it speaks plain HTTP, behind what ends TLS for it.
pub(crate) const PUBLIC_ADDRESS: Flag = Flag::valued(IssuerGiven::PUBLIC_ADDRESS)
    .withheld()
    .together_with(IssuerGiven::NAME);

/// The flag that names an issuer of pools, given once for each: whose word the front takes for which program calls it as a pool's runner (of a pool), where the pool is kept with that issuer. It stands beside the issuer that people sign in at and needs none, since nobody signs in by it.
pub(crate) const POOL_ISSUER: Flag = Flag::valued(POOL_ISSUER_NAME)
    .repeated()
    .not_with("--part", ENGINE);

/// The flag that names an issuer of pools, as a caller writes it, so that the host, which reads its values, names it as the line's own reader does.
pub const POOL_ISSUER_NAME: &str = "--pool-issuer";

/// Writes the command that makes a private key in the new file `$file`: the one text of [`MAKES_SIGNING_KEY`] and [`MAKES_ORDER_SIGNING_KEY`], which each name a file of their own.
macro_rules! makes {
    ($file:literal) => {
        concat!(
            "(umask 077; set -C; openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve > ",
            $file,
            ")"
        )
    };
}

/// The command that makes a key for the front to sign with, whole, as each fix that asks for a key gives it: it writes the key to a new file that its maker alone may read, and prints nothing of it. The shell opens that file, and where one of its name stands already it refuses and runs nothing, so that no key is lost; what it sets for that is set in a shell of its own, and not in its reader's. It asks for the curve by its name, since the `openssl` of macOS writes the curve's numbers where it is not asked, and a key written so is not read.
pub const MAKES_SIGNING_KEY: &str = makes!("signing-key.pem");

/// The command that makes a key for the engine to sign work orders with, as [`MAKES_SIGNING_KEY`] makes the front's, in a file of another name, so that one folder holds the two and neither is given for the other.
pub const MAKES_ORDER_SIGNING_KEY: &str = makes!("order-signing-key.pem");

/// The issuer that people sign in at from a browser, as the three flags of a line give it: three texts, which nothing here read. They are never printed, and no refusal says one back, since each may be a database's address with its password, given to the wrong flag.
#[derive(Clone)]
pub struct IssuerGiven {
    /// What names the issuer.
    pub name: String,
    /// The id by which the issuer knows the program.
    pub client: String,
    /// The address at which people reach the program from a browser.
    pub public_address: String,
}

impl IssuerGiven {
    /// The flag that gives [`name`](Self::name), as a caller writes it.
    pub const NAME: &str = "--issuer";

    /// The flag that gives [`client`](Self::client).
    pub const CLIENT: &str = "--client";

    /// The flag that gives [`public_address`](Self::public_address).
    pub const PUBLIC_ADDRESS: &str = "--public-address";
}

/// The forge's app, as the two flags of a line give it to the engine: two texts, which nothing here read. They are never printed, and no refusal of this crate says one back, since each may be the client secret's own text, given to the wrong flag or in its file's place.
#[derive(Clone)]
pub struct AppGiven {
    /// The client id by which the forge knows the app.
    pub client: String,
    /// The file of the client secret that the forge gave the app, which is not opened here.
    pub secret: PathBuf,
}

impl AppGiven {
    /// The flag that gives [`client`](Self::client), as a caller writes it.
    pub const CLIENT: &str = "--app-client";

    /// The flag that gives [`secret`](Self::secret).
    pub const SECRET: &str = "--app-secret";
}

/// Which of the program's two parts `serve` runs, each with what it alone needs: only a part that listens holds an address, or two, each signs by a key of its own, and only the front signs people in. It is never printed, since what names the file of a key, or of a secret, may be its own text.
#[derive(Clone)]
pub enum Part {
    /// The front, which answers requests.
    Front {
        /// The address to listen on.
        listen: SocketAddr,
        /// The address at which its metrics are answered, apart from the API, or none where the line gives none: it has no default, so a front that is not told serves no metrics.
        metrics: Option<SocketAddr>,
        /// The file of the private key that it signs its tokens with, which is not opened here.
        signing_key: PathBuf,
        /// The file of the public half of one more key, whose signatures it takes, where the line names one.
        checking_key: Option<PathBuf>,
        /// The file of the secret by which the forge's app signs its deliveries, which is not opened here, where the line names one: a front that is given none takes no delivery.
        delivery_secret: Option<PathBuf>,
        /// The issuer that people sign in at from a browser, where the line names one: a front that is told none signs nobody in. It stands in a box, so that the two parts differ less in size.
        issuer: Option<Box<IssuerGiven>>,
        /// Each issuer of pools that the line names, in their order, as texts that nothing here read and that no refusal says back: a front that is told none takes a pool's own token alone.
        pool_issuers: Vec<String>,
    },
    /// The engine, which listens nowhere.
    Engine {
        /// The file of the private key that it signs its work orders with, which is not opened here.
        order_signing_key: PathBuf,
        /// The forge's app, where the line names it: an engine that is told of none binds no installation (of the forge's app).
        app: Option<AppGiven>,
    },
}

impl Part {
    /// The flag that gives the front's `signing_key`, as a caller writes it, so that the host, which opens the file, names it as the line's own reader does.
    pub const SIGNING_KEY: &str = "--signing-key";

    /// The flag that gives the front's `checking_key`.
    pub const CHECKING_KEY: &str = "--checking-key";

    /// The flag that gives the front's `delivery_secret`.
    pub const DELIVERY_SECRET: &str = "--delivery-secret";

    /// The flag that gives the engine's `order_signing_key`.
    pub const ORDER_SIGNING_KEY: &str = "--order-signing-key";
}

/// What `serve` is asked to serve, as one value.
pub struct Serving {
    /// The database that it serves on, and how the part logs in there.
    pub database: DatabaseGiven,
    /// Which part it runs.
    pub part: Part,
}

/// The part that the program hands `serve`, which the host fills: how the program serves. The host hands it to [`run`](crate::run), as it hands its judgements.
pub trait Serve {
    /// Serves as `serving` says until a signal stops it, and answers the address that it listened on, or none where it ran the engine. Before it answers, it hands each line that it says to `saying`, which writes it on a line of its own and answers whether it went out. The first, once it can serve, says that it listens, and where, or, of the engine, that it beats; where that line did not go out, it ends at once, before it serves, with a refusal that nobody reads, since the one that handed it `saying` knows why. After it, each time its engine begins to stand by, a line says so; where that line did not go out, it goes on serving.
    ///
    /// # Errors
    ///
    /// Why it did not start, or why it stopped before a signal, with what to do about it.
    fn serve(
        &self,
        serving: Serving,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Refused>>;
}

/// Answers `serve` with what its form read of the words after its own: once a signal stops it, the address that it listened on, or none of the engine; or the refusal that says why it did not serve, or, where it served and then ended by a fault of its own, as where its engine's loop ended before its stop, the refusal that says so. Each line that the server says before, it hands to `saying`. A line is refused before anything connects, by the first of these that is so: an address to listen on, the front's own or that of its metrics, does not read; it gives some of an issuer's three flags and not all, or one of the app's two and not the other; the two are one address, as [`apart`] says; it names no key for its part to sign with; or the database's address, or the login there, is wrong. It prints the address to listen on where the line gives none too, since that is where it listens, and that of the metrics only where the line gives one; and none of the engine.
pub(crate) fn answer(
    named: &dyn Addresses,
    serve: &dyn Serve,
    given: &Given<'_>,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Envelope<Served> {
    let listening = given.value(ListenFlag::REQUESTS.name).unwrap_or(LISTEN);
    let Ok(listen) = listening.parse() else {
        return misread(&SERVE, &ADDRESS.unread(ListenFlag::REQUESTS.name));
    };
    let Ok(metrics) = given
        .value(ListenFlag::METRICS.name)
        .map(str::parse)
        .transpose()
    else {
        return misread(&SERVE, &METRICS.unread(ListenFlag::METRICS.name));
    };
    let issuer = match issuer(given) {
        Ok(issuer) => issuer,
        Err(unread) => return misread(&SERVE, &unread),
    };
    let app = match app(given) {
        Ok(app) => app,
        Err(unread) => return misread(&SERVE, &unread),
    };
    let mut args = SERVE.args(given);
    let part = match given.value(PART.name) {
        None => return misread(&SERVE, &PART.left_out()),
        Some(FRONT) => {
            args.insert("listen".to_owned(), Value::from(listening));
            let signing = apart(listen, metrics).and_then(|()| {
                let signing = given.value(SIGNING_KEY.name);
                signing.ok_or_else(|| keyless(FRONT, &SIGNING_KEY, MAKES_SIGNING_KEY))
            });
            let signing_key = match signing {
                Ok(signing) => signing.into(),
                Err(refused) => return refused.envelope(&SERVE, args, None),
            };
            Part::Front {
                listen,
                metrics,
                signing_key,
                checking_key: given.value(CHECKING_KEY.name).map(PathBuf::from),
                delivery_secret: given.value(DELIVERY_SECRET.name).map(PathBuf::from),
                issuer: issuer.map(Box::new),
                pool_issuers: given
                    .values(POOL_ISSUER.name)
                    .iter()
                    .map(|name| (*name).to_owned())
                    .collect(),
            }
        }
        Some(ENGINE) => {
            let Some(signing) = given.value(ORDER_SIGNING_KEY.name) else {
                let refused = keyless(ENGINE, &ORDER_SIGNING_KEY, MAKES_ORDER_SIGNING_KEY);
                return refused.envelope(&SERVE, args, None);
            };
            Part::Engine {
                order_signing_key: signing.into(),
                app,
            }
        }
        Some(_) => return misread(&SERVE, &PARTS.unread(PART.name)),
    };
    let database = match database(given, named) {
        Ok(database) => database,
        Err(refused) => return refused.envelope(&SERVE, args, None),
    };
    match serve.serve(Serving { database, part }, saying) {
        Ok(served) => Envelope::answered(&SERVE.line(), served, Vec::new()).with_args(args),
        Err(refused) => refused.envelope(&SERVE, args, Some(SERVE.again(given))),
    }
}

/// Returns the issuer that `given` names, by its three flags; none where the line gives none of them.
///
/// # Errors
///
/// A line that gives one or two of the three, which the reader of words refused already.
fn issuer(given: &Given<'_>) -> Result<Option<IssuerGiven>, Unread> {
    let flags = [ISSUER, CLIENT, PUBLIC_ADDRESS].map(|flag| given.value(flag.name));
    match flags {
        [Some(name), Some(client), Some(public_address)] => Ok(Some(IssuerGiven {
            name: name.to_owned(),
            client: client.to_owned(),
            public_address: public_address.to_owned(),
        })),
        [None, None, None] => Ok(None),
        [Some(_), None, _] => Err(Unread::Apart(ISSUER.name, CLIENT.name)),
        [_, Some(_), None] => Err(Unread::Apart(CLIENT.name, PUBLIC_ADDRESS.name)),
        [None, _, Some(_)] => Err(Unread::Apart(PUBLIC_ADDRESS.name, ISSUER.name)),
    }
}

/// Returns the forge's app that `given` names, by its two flags; none where the line gives neither of them.
///
/// # Errors
///
/// A line that gives one of the two, which the reader of words refused already.
fn app(given: &Given<'_>) -> Result<Option<AppGiven>, Unread> {
    let flags = [APP_SECRET, APP_CLIENT].map(|flag| given.value(flag.name));
    match flags {
        [Some(secret), Some(client)] => Ok(Some(AppGiven {
            client: client.to_owned(),
            secret: secret.into(),
        })),
        [None, None] => Ok(None),
        [Some(_), None] => Err(Unread::Apart(APP_SECRET.name, APP_CLIENT.name)),
        [None, Some(_)] => Err(Unread::Apart(APP_CLIENT.name, APP_SECRET.name)),
    }
}

/// Holds the front's two addresses, `listen`, where it answers requests, and `metrics`, where it answers its metrics if the line gives one, to a port of its own each. Two spellings that the system may take for one, as `0.0.0.0` and `127.0.0.1` at one port, are not judged: where the system refuses the second of them, the front answers that it is held.
///
/// # Errors
///
/// `usage` where the two are one address and port.
fn apart(listen: SocketAddr, metrics: Option<SocketAddr>) -> Result<(), Box<Refused>> {
    if metrics != Some(listen) {
        return Ok(());
    }
    let refused = Refused::usage(
        &format!(
            "The front would answer requests and its metrics at one address, `{listen}`, and each needs a port of its own."
        ),
        &format!(
            "Give `--metrics` another port than that of `--listen`, which is `{LISTEN}` where the line leaves it out."
        ),
    );
    Err(refused.told([("argument", Value::from("--metrics"))]))
}

/// Refuses a line that runs the part `part` and gives no `flag`, which names the key that it signs with, and which `makes` makes. No part draws a key of its own: what one front signed, no other would take, nor would the same one once it started again; and a runner (of a pool) checks an engine's work orders by a key that it was given before.
fn keyless(part: &str, flag: &Flag, makes: &str) -> Box<Refused> {
    let flag = flag.name;
    let fix = format!(
        "Give `serve` `{flag}` and the file of a private key of P-256 in PEM, as `{makes}` makes one, or run `up`, which draws one and runs both parts on one machine."
    );
    let message = format!(
        "This line gives `serve` `--part {part}` and no `{flag}`, which the {part} always takes."
    );
    Refused::usage(&message, &fix).told([("argument", Value::from(flag))])
}
