// SPDX-License-Identifier: Apache-2.0
//! Why a cluster did not do what it was asked, in the runner's own values.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::iter::successors;
use std::time::Duration;

use client::Unbelieved;

/// The cluster's own word for a name that nothing has.
const NOT_FOUND: &str = "NotFound";

/// What a person is to look at where what answers is not believed to be the cluster: each place that a cluster gives a pod its own address and authority by, and what else a certificate is judged by.
const LOOK_AT: &str = "See that `KUBERNETES_SERVICE_HOST` and `KUBERNETES_SERVICE_PORT` in the runner's pod are the address of the cluster's own API, with nothing before it that shows a certificate of its own; that `/var/run/secrets/kubernetes.io/serviceaccount/ca.crt` there holds the authority that signed that API's certificate; that this certificate has not ended, and have it renewed if it has; and that the clock of the pod's machine is right. Then start the runner again.";

/// What a person is to do about a process that has no cluster to ask, or whose token its cluster does not take.
const IN_A_POD: &str = "Run it in a pod of the cluster that mounts the token of its service account, as the chart of a pool does.";

/// Why a cluster did not do what it was asked, or did not say what it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClusterFailure {
    /// The cluster refused the call, and nothing of it took effect.
    Refused {
        /// The status of its answer: one of the 4xx but 408 and 429, and 404 only where the cluster itself says that nothing has the name.
        code: u16,
        /// Why, in one word of the cluster's, as `Forbidden`. Where the answer is a page, and no refusal as a cluster writes one, it is the library's own `Failed to parse error data`.
        reason: String,
        /// Why, in a sentence of the cluster's, or the whole of such a page. None for a call that makes a Secret, since the sentence may repeat what the call held.
        sentence: Option<String>,
    },
    /// The cluster is away: no whole answer came; or one that says that the cluster could not answer now, at 408, 429 or a 5xx; or one that no cluster gives, as a page at 404, or a yes that names nothing. It is not known whether the call took effect. It holds why, as a person would say it after a colon.
    Away(String),
    /// What answered over TLS is not believed to be the cluster, so nothing was sent to it. It holds why. Most of what causes it lasts until a person mends it. An authority that was replaced passes by itself within minutes, since the library keeps the one that it read for up to a minute, and so does a clock that is set right; and it ends the runner all the same, since whatever keeps the runner running starts it again, and a start reads both anew.
    Unbelieved(Unbelieved),
    /// The cluster listed a part of what the pool has there, since it is more than one list asks for.
    NotWhole,
    /// This process has no cluster to ask. It holds why, as [`Away`](Self::Away) does.
    Outside(String),
}

impl ClusterFailure {
    /// Returns the failure of a call to which no whole answer came within `wait`.
    pub(super) fn late(wait: Duration) -> Self {
        Self::Away(format!(
            "no whole answer came within {} seconds",
            wait.as_secs()
        ))
    }

    /// Returns the failure of a process that `error` keeps from asking a cluster.
    pub(super) fn outside(error: &(dyn Error + 'static)) -> Self {
        Self::Outside(root(error))
    }

    /// Returns the failure of an answer that reads, and lacks `what`.
    pub(super) fn lacks(what: &str) -> Self {
        Self::Away(format!("its answer has no {what}"))
    }

    /// Whether it is not known that the call did nothing: every failure but a refusal, and a call that was sent to nobody.
    pub(super) const fn is_unknown(&self) -> bool {
        match self {
            Self::Refused {
                code: _,
                reason: _,
                sentence: _,
            }
            | Self::Unbelieved(_) => false,
            Self::Away(_) | Self::NotWhole | Self::Outside(_) => true,
        }
    }

    /// Returns what a person is to do, where the failure ends a runner since it may last until one mends it.
    #[must_use]
    pub const fn fix(&self) -> Option<&'static str> {
        match self {
            Self::Unbelieved(_) => Some(LOOK_AT),
            Self::Outside(_) => Some(IN_A_POD),
            Self::Refused {
                code: _,
                reason: _,
                sentence: _,
            }
            | Self::Away(_)
            | Self::NotWhole => None,
        }
    }

    /// Returns the failure in one word, for a log line: the status of a refusal, and no word of the cluster's.
    pub(super) fn code(&self) -> String {
        match self {
            Self::Refused {
                code,
                reason: _,
                sentence: _,
            } => code.to_string(),
            Self::Away(_) => "away".to_owned(),
            Self::Unbelieved(_) => "unbelieved".to_owned(),
            Self::NotWhole => "not_whole".to_owned(),
            Self::Outside(_) => "outside".to_owned(),
        }
    }

    /// Whether the cluster refused to make something since its name is taken. Another conflict says something else, as where two calls count against one quota at once.
    pub(super) fn is_a_name_taken(&self) -> bool {
        self.is_refused_as(409, "AlreadyExists")
    }

    /// Whether the cluster itself says that nothing has the name that the call gave.
    pub(super) fn is_nothing_there(&self) -> bool {
        self.is_refused_as(404, NOT_FOUND)
    }

    /// Whether the cluster refused the call with `code` and its own word `reason`: a page of what stands before it has the first alone.
    fn is_refused_as(&self, code: u16, reason: &str) -> bool {
        match self {
            Self::Refused {
                code: refused,
                reason: word,
                sentence: _,
            } => *refused == code && word == reason,
            Self::Away(_) | Self::Unbelieved(_) | Self::NotWhole | Self::Outside(_) => false,
        }
    }

    /// Returns this failure without the cluster's own sentence.
    pub(super) fn untold(self) -> Self {
        match self {
            Self::Refused {
                code,
                reason,
                sentence: _,
            } => Self::Refused {
                code,
                reason,
                sentence: None,
            },
            other @ (Self::Away(_) | Self::Unbelieved(_) | Self::NotWhole | Self::Outside(_)) => {
                other
            }
        }
    }
}

impl From<kube::Error> for ClusterFailure {
    /// Reads the library's failure: a refusal is one only by a status that says that nothing was done, a handshake that failed is unbelieved where it says so, and all else is away, since a call that broke may have taken effect.
    fn from(error: kube::Error) -> Self {
        let kube::Error::Api(status) = error else {
            return unbelieved(&error).map_or_else(|| Self::Away(root(&error)), Self::Unbelieved);
        };
        match status.code {
            code @ (408 | 429) => Self::Away(format!("it answered {code}")),
            // A page of what stands before the cluster, which says itself what it does not have.
            404 if status.reason != NOT_FOUND => Self::Away("it answered 404".to_owned()),
            code @ 400..=499 => Self::Refused {
                code,
                reason: status.reason,
                sentence: Some(status.message),
            },
            // A page of JSON that is no refusal of a cluster's reads as one with no status.
            0 => Self::Away("what answered is no cluster".to_owned()),
            code => Self::Away(format!("it answered {code}")),
        }
    }
}

/// Returns why what answered is not believed to be the cluster, where `error` ended the handshake and says so. None where it ended a connection that stood, which breaks by some of the same failures once the cluster may have heard the call.
fn unbelieved(error: &(dyn Error + 'static)) -> Option<Unbelieved> {
    // The library of HTTP is handed a connection once its handshake is done, and its failures are of one that stood.
    let stood = causes(error).any(<dyn Error>::is::<hyper::Error>);
    Unbelieved::within(error).filter(|_| !stood)
}

/// Returns what is at the root of `error`, in its own words: the library's wrap them.
fn root(error: &(dyn Error + 'static)) -> String {
    causes(error).last().unwrap_or(error).to_string()
}

/// Returns `error`, and then the source of each, down to the root.
fn causes<'a>(error: &'a (dyn Error + 'static)) -> impl Iterator<Item = &'a (dyn Error + 'static)> {
    successors(Some(error), |&error| error.source())
}

impl Display for ClusterFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused {
                code,
                reason,
                sentence,
            } => {
                write!(
                    formatter,
                    "The cluster refused the call with {code}, `{reason}`"
                )?;
                match sentence {
                    Some(sentence) => write!(formatter, ": {sentence}"),
                    None => formatter.write_str("."),
                }
            }
            Self::Away(why) => write!(
                formatter,
                "The cluster gave no answer to go by, and the call may have taken effect: {why}."
            ),
            Self::Unbelieved(why) => {
                formatter.write_str(
                    "What answered is not believed to be the cluster, and nothing was sent to it: ",
                )?;
                match why {
                    Unbelieved::Authority => formatter.write_str(
                        "no authority that the cluster gives its pods vouches for its certificate.",
                    ),
                    Unbelieved::Date => formatter.write_str(
                        "its certificate has ended, or has not begun, by this machine's clock.",
                    ),
                    Unbelieved::Name(words)
                    | Unbelieved::Certificate(words)
                    | Unbelieved::Unspoken(words) => write!(formatter, "{words}."),
                }
            }
            Self::NotWhole => formatter.write_str(
                "The cluster holds more of the pool than one list asks for, and listed a part.",
            ),
            Self::Outside(why) => write!(
                formatter,
                "This process has no cluster to ask, by what a cluster gives a pod: {why}."
            ),
        }
    }
}
